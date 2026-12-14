//! Explicitly activated Wi-Fi SD-card transfer web portal.
//!
//! The portal is intentionally dormant after boot.  The user must enter
//! Settings > Network and select Start Wi-Fi Transfer.  The target-specific
//! HTTP server owns its own ESP-IDF task while the main loop retains display,
//! routing and sleep ownership.

use std::path::{Component, Path, PathBuf};

/// Portal root.  Browser requests may never escape this subtree.
pub const WIFI_TRANSFER_ROOT: &str = "/sdcard/RUSTMIX";
/// The ESP-IDF HTTP server task exists only while transfer mode is enabled.
pub const WIFI_TRANSFER_SERVER_STACK_BYTES: usize = 24 * 1024;
/// Upload and download bodies stream through one bounded scratch buffer.
pub const WIFI_TRANSFER_STREAM_CHUNK_BYTES: usize = 4 * 1024;
/// Keep accidental huge uploads bounded for the first portal slice.
pub const WIFI_TRANSFER_MAX_UPLOAD_BYTES: usize = 64 * 1024 * 1024;
/// Bound decoded browser paths before touching removable storage.
pub const WIFI_TRANSFER_MAX_PATH_BYTES: usize = 128;
/// Stop a forgotten transfer portal after ten minutes without HTTP traffic.
pub const WIFI_TRANSFER_INACTIVITY_SECONDS: u64 = 10 * 60;
/// The first slice uses the conventional LAN HTTP port.
pub const WIFI_TRANSFER_HTTP_PORT: u16 = 80;

/// Last rendered frame, published by the main loop for the debug view.
///
/// The panel buffer is the only place the real screen exists; copying it here
/// lets the phone show exactly what the device is displaying, without a camera.
static LAST_FRAME: std::sync::Mutex<Vec<u8>> = std::sync::Mutex::new(Vec::new());

/// Publish the frame the panel is about to show.
pub fn publish_frame(bytes: &[u8]) {
    if let Ok(mut guard) = LAST_FRAME.lock() {
        guard.clear();
        guard.extend_from_slice(bytes);
    }
}

/// Snapshot of the last published frame (native 800x480, 1 = white).
#[must_use]
pub fn last_frame() -> Vec<u8> {
    LAST_FRAME.lock().map(|guard| guard.clone()).unwrap_or_default()
}

/// One authenticated browser session code is shown on the e-paper screen.
pub const WIFI_TRANSFER_CODE_DIGITS: usize = 6;
/// Bound one directory listing to protect the HTTP task heap.
pub const WIFI_TRANSFER_MAX_DIRECTORY_ROWS: usize = 256;

/// User request handed from the hardware-independent UI into `main.rs`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WifiTransferUiRequest {
    Start,
    Stop,
}

/// Compact UI-facing lifecycle state.  This snapshot never contains a Wi-Fi
/// password and remains safe to render or log.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WifiTransferState {
    #[default]
    Off,
    Starting,
    Ready,
    Failed,
}

impl WifiTransferState {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "已关闭",
            Self::Starting => "启动中",
            Self::Ready => "已就绪",
            Self::Failed => "启动失败",
        }
    }
}

/// Small main-loop snapshot updated when the server starts, stops or handles a
/// completed filesystem request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WifiTransferSnapshot {
    pub state: WifiTransferState,
    pub url: Option<String>,
    pub code: Option<String>,
    pub last_action: String,
    pub last_bytes: usize,
    pub error: Option<String>,
}

impl Default for WifiTransferSnapshot {
    fn default() -> Self {
        Self {
            state: WifiTransferState::Off,
            url: None,
            code: None,
            last_action: "传输页未开启".into(),
            last_bytes: 0,
            error: None,
        }
    }
}

impl WifiTransferSnapshot {
    #[must_use]
    pub fn starting() -> Self {
        Self {
            state: WifiTransferState::Starting,
            last_action: "正在启动局域网传输页".into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn failed(error: impl Into<String>) -> Self {
        Self {
            state: WifiTransferState::Failed,
            last_action: "传输页启动失败".into(),
            error: Some(error.into()),
            ..Self::default()
        }
    }

    #[must_use]
    pub const fn is_active(&self) -> bool {
        matches!(
            self.state,
            WifiTransferState::Starting | WifiTransferState::Ready
        )
    }

    #[must_use]
    pub fn url_label(&self) -> &str {
        self.url.as_deref().unwrap_or("--")
    }

    #[must_use]
    pub fn code_label(&self) -> &str {
        self.code.as_deref().unwrap_or("------")
    }
}

/// Reject empty, traversal, absolute and overlong relative portal paths.
/// Returned paths always stay beneath `/sdcard/RUSTMIX`.
pub fn resolve_portal_path(relative: &str) -> Result<PathBuf, &'static str> {
    let decoded = percent_decode(relative)?;
    if decoded.len() > WIFI_TRANSFER_MAX_PATH_BYTES {
        return Err("path exceeds portal limit");
    }
    let trimmed = decoded.trim_start_matches('/');
    let relative_path = Path::new(trimmed);
    let mut safe = PathBuf::from(WIFI_TRANSFER_ROOT);
    for component in relative_path.components() {
        match component {
            Component::Normal(name) => {
                let name = name.to_str().ok_or("path is not UTF-8")?;
                if !is_portal_component(name) {
                    return Err("use FAT 8.3-safe names");
                }
                safe.push(name);
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err("path traversal is blocked")
            }
        }
    }
    Ok(safe)
}

/// Configuration files stay hidden and cannot be modified by the initial LAN
/// portal.  This prevents accidental credential disclosure or live config
/// replacement while services are running.
#[must_use]
pub fn is_protected_portal_path(relative: &str) -> bool {
    let upper = relative.trim_start_matches('/').to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "WIFI.TXT"
            | "ALARMS.TXT"
            | "DISPLAY.TXT"
            | "WEATHER.TXT"
            | "VOICE/META.TXT"
            | "VOICE/SETTINGS.TXT"
            | "APPS/CALENDAR/EVENTS.TMP"
            | "APPS/CALENDAR/EVENTS.BAK"
    )
}

/// Folder names are at most eight uppercase-safe characters.  Files are 8.3.
#[must_use]
pub fn is_fat83_component(component: &str) -> bool {
    if component.is_empty() || component == "." || component == ".." {
        return false;
    }
    let mut parts = component.split('.');
    let stem = parts.next().unwrap_or_default();
    let extension = parts.next();
    if parts.next().is_some() || stem.is_empty() || stem.len() > 8 {
        return false;
    }
    if extension.is_some_and(|value| value.is_empty() || value.len() > 3) {
        return false;
    }
    component
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.' | b'~'))
}

/// Keep the file portal's FAT-safe names while exposing generated EPUB files,
/// whose standard four-character extension requires a FAT long filename entry.
#[must_use]
pub fn is_portal_component(component: &str) -> bool {
    if is_fat83_component(component) {
        return true;
    }
    let Some((stem, extension)) = component.rsplit_once('.') else {
        return false;
    };
    !stem.is_empty()
        && stem.len() <= 8
        && extension.eq_ignore_ascii_case("EPUB")
        && stem
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'~'))
}

/// Tiny query parser used by the portal API.  The firmware intentionally avoids
/// allocating a generic web framework.
#[must_use]
pub fn query_value(uri: &str, key: &str) -> Option<String> {
    let query = uri.split_once('?')?.1;
    query.split('&').find_map(|part| {
        let (candidate, value) = part.split_once('=')?;
        (candidate == key)
            .then(|| percent_decode(value).ok())
            .flatten()
    })
}

fn percent_decode(value: &str) -> Result<String, &'static str> {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' if index + 2 < bytes.len() => {
                let high = hex(bytes[index + 1]).ok_or("invalid percent escape")?;
                let low = hex(bytes[index + 2]).ok_or("invalid percent escape")?;
                output.push((high << 4) | low);
                index += 3;
            }
            b'+' => {
                output.push(b' ');
                index += 1;
            }
            byte => {
                output.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(output).map_err(|_| "path is not UTF-8")
}

const fn hex(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}

#[cfg(target_os = "espidf")]
pub mod espidf {
    use std::{
        fs::{self, File, OpenOptions},
        io::{Read as StdRead, Write as StdWrite},
        path::Path,
        sync::{Arc, Mutex},
        time::{Duration, Instant},
    };

    use anyhow::{anyhow, bail, Context, Result};
    use embedded_svc::{
        http::{client::Client as HttpClient, Method},
        io::Write as _,
        utils::io,
    };
    use esp_idf_svc::{
        http::{
            client::{
                Configuration as HttpConfiguration, EspHttpConnection, FollowRedirectsPolicy,
            },
            server::{Configuration, EspHttpServer},
        },
        sys,
    };
    use log::info;

    use super::{
        is_protected_portal_path, query_value, resolve_portal_path, WifiTransferSnapshot,
        WifiTransferState, WIFI_TRANSFER_HTTP_PORT, WIFI_TRANSFER_INACTIVITY_SECONDS,
        WIFI_TRANSFER_MAX_DIRECTORY_ROWS, WIFI_TRANSFER_MAX_UPLOAD_BYTES, WIFI_TRANSFER_ROOT,
        WIFI_TRANSFER_SERVER_STACK_BYTES, WIFI_TRANSFER_STREAM_CHUNK_BYTES,
    };

    const PORTAL_HTML: &str = include_str!("web/portal.html");
    const NETWORK_FETCH_WORKER_STACK_BYTES: usize = 64 * 1024;
    const MAX_NETWORK_AUDIO_BYTES: usize = 32 * 1024 * 1024;
    const NETWORK_FETCH_TIMEOUT_SECONDS: u64 = 30;
    const PROJECT_GUTENBERG_USER_AGENT: &str =
        "MoonlightOS/1 (+https://github.com/aimindseye/rustmix-wave/issues)";

    #[derive(Debug)]
    struct SharedStatus {
        snapshot: WifiTransferSnapshot,
        last_activity: Instant,
        book_search_results: Vec<crate::opds::OpdsBook>,
        last_book_search: Option<Instant>,
        network_fetch_busy: bool,
    }

    impl SharedStatus {
        fn new(url: String, code: String) -> Self {
            Self {
                snapshot: WifiTransferSnapshot {
                    state: WifiTransferState::Ready,
                    url: Some(url),
                    code: Some(code),
                    last_action: "传输页已就绪".into(),
                    last_bytes: 0,
                    error: None,
                },
                last_activity: Instant::now(),
                book_search_results: Vec::new(),
                last_book_search: None,
                network_fetch_busy: false,
            }
        }

        fn touch(&mut self, action: impl Into<String>, bytes: usize) {
            self.snapshot.last_action = action.into();
            self.snapshot.last_bytes = bytes;
            self.snapshot.error = None;
            self.last_activity = Instant::now();
        }
    }

    /// RAII wrapper.  Constructing starts ESP-IDF's dedicated HTTP task;
    /// dropping stops that task and frees its resources.
    pub struct WifiTransferServer {
        _server: EspHttpServer<'static>,
        shared: Arc<Mutex<SharedStatus>>,
    }

    impl WifiTransferServer {
        pub fn start(ipv4: &str, code: String) -> Result<Self> {
            let url = format!("http://{ipv4}/");
            let shared = Arc::new(Mutex::new(SharedStatus::new(url.clone(), code.clone())));
            let mut server = EspHttpServer::new(&Configuration {
                http_port: WIFI_TRANSFER_HTTP_PORT,
                stack_size: WIFI_TRANSFER_SERVER_STACK_BYTES,
                max_open_sockets: 2,
                max_sessions: 2,
                max_uri_handlers: 15,
                session_timeout: Duration::from_secs(60),
                ..Default::default()
            })?;

            server.fn_handler("/", Method::Get, move |request| {
                request
                    .into_ok_response()?
                    .write_all(PORTAL_HTML.as_bytes())?;
                Ok::<(), anyhow::Error>(())
            })?;

            let frame_code = code.clone();
            server.fn_handler("/api/frame.pbm", Method::Get, move |request| {
                authenticate(request.uri(), &frame_code)?;
                let bytes = super::last_frame();
                if bytes.is_empty() {
                    request
                        .into_response(503, Some("no frame yet"), &[])?
                        .write_all(b"")?;
                    return Ok(());
                }
                let mut body = Vec::with_capacity(bytes.len() + 24);
                body.extend_from_slice(
                    format!("P4\n{} {}\n", crate::framebuffer::WIDTH, crate::framebuffer::HEIGHT)
                        .as_bytes(),
                );
                // The panel stores 1 = white; PBM stores 1 = black.
                body.extend(bytes.iter().map(|byte| !byte));
                request.into_ok_response()?.write_all(&body)?;
                Ok::<(), anyhow::Error>(())
            })?;

            let wallpaper_shared = Arc::clone(&shared);
            let wallpaper_code = code.clone();
            server.fn_handler("/api/wallpaper", Method::Post, move |mut request| {
                authenticate(request.uri(), &wallpaper_code)?;
                let directory = Path::new(crate::sleep_images::SLEEP_IMAGE_DIRECTORY);
                fs::create_dir_all(directory)?;
                if fs::read_dir(directory)?
                    .filter_map(|e| e.ok())
                    .filter(|e| {
                        e.path()
                            .extension()
                            .and_then(|x| x.to_str())
                            .is_some_and(|x| x.eq_ignore_ascii_case("BMP"))
                    })
                    .count()
                    >= crate::sleep_images::MAX_SLEEP_IMAGE_CANDIDATES
                {
                    bail!("wallpaper gallery is full");
                }
                let name = format!(
                    "P{:07X}.BMP",
                    unsafe { esp_idf_svc::sys::esp_random() } & 0x0fff_ffff
                );
                let destination = directory.join(&name);
                if destination.exists() {
                    bail!("wallpaper name collision; retry");
                }
                let temporary = temporary_path(&destination)?;
                let result = (|| -> Result<()> {
                    let mut file = fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(&temporary)?;
                    let mut buffer = [0_u8; WIFI_TRANSFER_STREAM_CHUNK_BYTES];
                    let mut total = 0;
                    loop {
                        let read = request.read(&mut buffer)?;
                        if read == 0 {
                            break;
                        }
                        total += read;
                        if total > 48_062 {
                            bail!("wallpaper exceeds native BMP limit");
                        }
                        StdWrite::write_all(&mut file, &buffer[..read])?;
                    }
                    file.sync_all()?;
                    drop(file);
                    crate::sleep_images::decode_sleep_bmp_file(&temporary)?;
                    fs::rename(&temporary, &destination)?;
                    crate::sleep_images::set_active_sleep_image(directory, &name)?;
                    Ok(())
                })();
                if let Err(error) = result {
                    let _ = fs::remove_file(&temporary);
                    return Err(error);
                }
                lock(&wallpaper_shared).touch(format!("已设置屏保 {name}"), 48_062);
                request
                    .into_ok_response()?
                    .write_all(format!("{{\"name\":\"{name}\"}}").as_bytes())?;
                Ok::<(), anyhow::Error>(())
            })?;

            let select_shared = Arc::clone(&shared);
            let select_code = code.clone();
            server.fn_handler("/api/wallpaper/select", Method::Post, move |request| {
                authenticate(request.uri(), &select_code)?;
                let name = required_query(request.uri(), "name")?;
                crate::sleep_images::set_active_sleep_image(
                    Path::new(crate::sleep_images::SLEEP_IMAGE_DIRECTORY),
                    &name,
                )?;
                lock(&select_shared).touch(format!("已选择屏保 {name}"), 0);
                request.into_ok_response()?.write_all(b"selected")?;
                Ok::<(), anyhow::Error>(())
            })?;

            let books_shared = Arc::clone(&shared);
            let books_code = code.clone();
            server.fn_handler("/api/books/search", Method::Get, move |request| {
                authenticate(request.uri(), &books_code)?;
                let query = crate::opds::validate_query(&required_query(request.uri(), "query")?)
                    .map_err(|error| anyhow!(error))?
                    .to_string();
                {
                    let mut status = lock(&books_shared);
                    if status.network_fetch_busy {
                        bail!("设备正在进行网络下载，请稍后再试。");
                    }
                    if status
                        .last_book_search
                        .is_some_and(|last| last.elapsed() < Duration::from_secs(5))
                    {
                        bail!("搜索请求过于频繁，请稍后再试。");
                    }
                    status.network_fetch_busy = true;
                    status.last_book_search = Some(Instant::now());
                }
                let fetch_query = query.clone();
                let fetched = crate::runtime_worker::run_named_worker(
                    "opds-search",
                    NETWORK_FETCH_WORKER_STACK_BYTES,
                    move || fetch_gutenberg_books(&fetch_query),
                );
                lock(&books_shared).network_fetch_busy = false;
                let books = fetched.map_err(|error| anyhow!("书库搜索失败：{error}"))?;
                let mut body = String::from("{\"books\":[");
                for (index, book) in books.iter().enumerate() {
                    if index > 0 {
                        body.push(',');
                    }
                    body.push_str(&format!(
                        "{{\"title\":\"{}\",\"author\":\"{}\"}}",
                        json_escape(&book.title),
                        json_escape(&book.author)
                    ));
                }
                body.push_str("]}");
                {
                    let mut status = lock(&books_shared);
                    status.book_search_results = books;
                    status.touch(format!("在线书库搜索完成：{}", query), body.len());
                }
                request.into_ok_response()?.write_all(body.as_bytes())?;
                Ok::<(), anyhow::Error>(())
            })?;

            let book_download_shared = Arc::clone(&shared);
            let book_download_code = code.clone();
            server.fn_handler("/api/books/download", Method::Post, move |request| {
                authenticate(request.uri(), &book_download_code)?;
                if required_query(request.uri(), "rights")? != "1" {
                    bail!("请先确认你已阅读版权提示。");
                }
                let index = required_query(request.uri(), "index")?
                    .parse::<usize>()
                    .context("invalid book index")?;
                let book = {
                    let mut status = lock(&book_download_shared);
                    if status.network_fetch_busy {
                        bail!("已有书籍正在下载，请稍后再试。");
                    }
                    let book = status
                        .book_search_results
                        .get(index)
                        .cloned()
                        .ok_or_else(|| anyhow!("搜索结果已失效，请重新搜索。"))?;
                    status.network_fetch_busy = true;
                    book
                };
                let download_book = book.clone();
                let downloaded = crate::runtime_worker::run_named_worker(
                    "opds-download",
                    NETWORK_FETCH_WORKER_STACK_BYTES,
                    move || download_gutenberg_book(&download_book),
                );
                lock(&book_download_shared).network_fetch_busy = false;
                let (file_name, title) =
                    downloaded.map_err(|error| anyhow!("书籍下载失败：{error}"))?;
                let body = format!(
                    "{{\"file\":\"{}\",\"title\":\"{}\"}}",
                    json_escape(&file_name),
                    json_escape(&title)
                );
                lock(&book_download_shared).touch(format!("已保存 EPUB：{file_name}"), 0);
                request.into_ok_response()?.write_all(body.as_bytes())?;
                Ok::<(), anyhow::Error>(())
            })?;

            let audio_fetch_shared = Arc::clone(&shared);
            let audio_fetch_code = code.clone();
            server.fn_handler("/api/music/fetch", Method::Post, move |mut request| {
                authenticate(request.uri(), &audio_fetch_code)?;
                let mut source = Vec::with_capacity(256);
                let mut source_chunk = [0_u8; 128];
                loop {
                    let read = request.read(&mut source_chunk)?;
                    if read == 0 {
                        break;
                    }
                    if source.len().saturating_add(read) > 512 {
                        bail!("MP3 直链不能超过 512 字节。");
                    }
                    source.extend_from_slice(&source_chunk[..read]);
                }
                let source_url = String::from_utf8(source).context("MP3 URL must be UTF-8")?;
                if !crate::online_audio::is_allowed_archive_mp3_url(&source_url) {
                    bail!("仅支持 Internet Archive 的 HTTPS 直链 MP3。");
                }
                let token = unsafe { sys::esp_random() };
                let temporary = Path::new(crate::music::MUSIC_ROOT)
                    .join(format!("NET{:05X}.TMP", token & 0x000F_FFFF));
                if temporary.exists() {
                    bail!("临时文件名冲突，请稍后重试。");
                }
                {
                    let mut status = lock(&audio_fetch_shared);
                    if status.network_fetch_busy {
                        bail!("设备正在进行网络下载，请稍后再试。");
                    }
                    status.network_fetch_busy = true;
                }
                let destination = temporary.clone();
                let fetch_url = source_url.clone();
                let fetched = crate::runtime_worker::run_named_worker(
                    "online-music-fetch",
                    NETWORK_FETCH_WORKER_STACK_BYTES,
                    move || fetch_archive_mp3(&fetch_url, &destination),
                );
                lock(&audio_fetch_shared).network_fetch_busy = false;
                let total = fetched.map_err(|error| anyhow!("网络音频获取失败：{error}"))?;
                let result = (|| -> Result<()> {
                    let mut file = File::open(&temporary)?;
                    let mut response = request.into_ok_response()?;
                    let mut buffer = [0_u8; WIFI_TRANSFER_STREAM_CHUNK_BYTES];
                    loop {
                        let read = StdRead::read(&mut file, &mut buffer)?;
                        if read == 0 {
                            break;
                        }
                        response.write_all(&buffer[..read])?;
                    }
                    Ok(())
                })();
                let _ = fs::remove_file(&temporary);
                result?;
                lock(&audio_fetch_shared).touch("已获取网络 MP3，等待手机转换", total);
                Ok::<(), anyhow::Error>(())
            })?;

            let list_shared = Arc::clone(&shared);
            let list_code = code.clone();
            server.fn_handler("/api/list", Method::Get, move |request| {
                authenticate(request.uri(), &list_code)?;
                let relative = query_value(request.uri(), "path").unwrap_or_else(|| "/".into());
                let body = list_directory_json(&relative)?;
                lock(&list_shared).touch(format!("已查看 {relative}"), body.len());
                request.into_ok_response()?.write_all(body.as_bytes())?;
                Ok::<(), anyhow::Error>(())
            })?;

            let download_shared = Arc::clone(&shared);
            let download_code = code.clone();
            server.fn_handler("/api/download", Method::Get, move |request| {
                authenticate(request.uri(), &download_code)?;
                let relative = required_query(request.uri(), "path")?;
                reject_protected(&relative)?;
                let path = resolve_portal_path(&relative).map_err(|error| anyhow!(error))?;
                let mut file = File::open(&path).with_context(|| format!("open {}", path.display()))?;
                let mut response = request.into_ok_response()?;
                let mut buffer = [0_u8; WIFI_TRANSFER_STREAM_CHUNK_BYTES];
                let mut total = 0;
                loop {
                    let read = StdRead::read(&mut file, &mut buffer)?;
                    if read == 0 { break; }
                    response.write_all(&buffer[..read])?;
                    total += read;
                }
                lock(&download_shared).touch(format!("已下载 {relative}"), total);
                info!("rustmix-wave=wifi-transfer-request method=GET route=download path={relative} bytes={total} status=completed");
                Ok::<(), anyhow::Error>(())
            })?;

            let upload_shared = Arc::clone(&shared);
            let upload_code = code.clone();
            server.fn_handler("/api/upload", Method::Post, move |mut request| {
                authenticate(request.uri(), &upload_code)?;
                let relative = required_query(request.uri(), "path")?;
                reject_protected(&relative)?;
                let path = resolve_portal_path(&relative).map_err(|error| anyhow!(error))?;
                let temporary = temporary_path(&path)?;
                if temporary.exists() {
                    fs::remove_file(&temporary)?;
                }
                let transfer_result = (|| -> Result<usize> {
                    let mut file = File::create(&temporary)
                        .with_context(|| format!("create {}", temporary.display()))?;
                    let mut buffer = [0_u8; WIFI_TRANSFER_STREAM_CHUNK_BYTES];
                    let mut total = 0;
                    loop {
                        let read = request.read(&mut buffer)?;
                        if read == 0 { break; }
                        total += read;
                        if total > WIFI_TRANSFER_MAX_UPLOAD_BYTES {
                            bail!("upload exceeds 64 MiB limit");
                        }
                        StdWrite::write_all(&mut file, &buffer[..read])?;
                    }
                    StdWrite::flush(&mut file)?;
                    Ok(total)
                })();
                let total = match transfer_result {
                    Ok(total) => total,
                    Err(error) => {
                        let _ = fs::remove_file(&temporary);
                        return Err(error);
                    }
                };
                commit_atomic_upload(&temporary, &path)?;
                lock(&upload_shared).touch(format!("已上传 {relative}"), total);
                info!("rustmix-wave=wifi-transfer-request method=POST route=upload path={relative} bytes={total} status=completed");
                request.into_ok_response()?.write_all(b"uploaded")?;
                Ok::<(), anyhow::Error>(())
            })?;

            let delete_shared = Arc::clone(&shared);
            let delete_code = code.clone();
            server.fn_handler("/api/delete", Method::Post, move |request| {
                authenticate(request.uri(), &delete_code)?;
                let relative = required_query(request.uri(), "path")?;
                reject_protected(&relative)?;
                let path = resolve_portal_path(&relative).map_err(|error| anyhow!(error))?;
                if path.is_dir() { fs::remove_dir(&path)?; } else { fs::remove_file(&path)?; }
                lock(&delete_shared).touch(format!("已删除 {relative}"), 0);
                info!("rustmix-wave=wifi-transfer-request method=POST route=delete path={relative} status=completed");
                request.into_ok_response()?.write_all(b"deleted")?;
                Ok::<(), anyhow::Error>(())
            })?;

            let mkdir_shared = Arc::clone(&shared);
            let mkdir_code = code.clone();
            server.fn_handler("/api/mkdir", Method::Post, move |request| {
                authenticate(request.uri(), &mkdir_code)?;
                let relative = required_query(request.uri(), "path")?;
                reject_protected(&relative)?;
                let path = resolve_portal_path(&relative).map_err(|error| anyhow!(error))?;
                fs::create_dir_all(&path)?;
                lock(&mkdir_shared).touch(format!("已创建目录 {relative}"), 0);
                info!("rustmix-wave=wifi-transfer-request method=POST route=mkdir path={relative} status=completed");
                request.into_ok_response()?.write_all(b"created")?;
                Ok::<(), anyhow::Error>(())
            })?;

            let rename_shared = Arc::clone(&shared);
            let rename_code = code.clone();
            server.fn_handler("/api/rename", Method::Post, move |request| {
                authenticate(request.uri(), &rename_code)?;
                let from = required_query(request.uri(), "from")?;
                let to = required_query(request.uri(), "to")?;
                reject_protected(&from)?;
                reject_protected(&to)?;
                let source = resolve_portal_path(&from).map_err(|error| anyhow!(error))?;
                let destination = resolve_portal_path(&to).map_err(|error| anyhow!(error))?;
                fs::rename(&source, &destination)?;
                lock(&rename_shared).touch(format!("已重命名 {from}"), 0);
                info!("rustmix-wave=wifi-transfer-request method=POST route=rename from={from} to={to} status=completed");
                request.into_ok_response()?.write_all(b"renamed")?;
                Ok::<(), anyhow::Error>(())
            })?;

            let status_shared = Arc::clone(&shared);
            let status_code = code.clone();
            server.fn_handler("/api/status", Method::Get, move |request| {
                authenticate(request.uri(), &status_code)?;
                let snapshot = lock(&status_shared).snapshot.clone();
                let body = format!(
                    "{{\"state\":\"{}\",\"last_action\":\"{}\",\"last_bytes\":{}}}",
                    snapshot.state.label(),
                    json_escape(&snapshot.last_action),
                    snapshot.last_bytes
                );
                request.into_ok_response()?.write_all(body.as_bytes())?;
                Ok::<(), anyhow::Error>(())
            })?;

            info!("rustmix-wave=wifi-transfer-server status=ready url={url} root={WIFI_TRANSFER_ROOT} stack-bytes={WIFI_TRANSFER_SERVER_STACK_BYTES}");
            Ok(Self {
                _server: server,
                shared,
            })
        }

        #[must_use]
        pub fn snapshot(&self) -> WifiTransferSnapshot {
            lock(&self.shared).snapshot.clone()
        }

        #[must_use]
        pub fn is_expired(&self) -> bool {
            lock(&self.shared).last_activity.elapsed()
                >= Duration::from_secs(WIFI_TRANSFER_INACTIVITY_SECONDS)
        }
    }

    impl Drop for WifiTransferServer {
        fn drop(&mut self) {
            info!("rustmix-wave=wifi-transfer-server status=stopped");
        }
    }

    fn lock(shared: &Arc<Mutex<SharedStatus>>) -> std::sync::MutexGuard<'_, SharedStatus> {
        shared
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn authenticate(uri: &str, expected: &str) -> Result<()> {
        if query_value(uri, "code").as_deref() == Some(expected) {
            Ok(())
        } else {
            bail!("session code required")
        }
    }

    fn required_query(uri: &str, key: &str) -> Result<String> {
        query_value(uri, key).ok_or_else(|| anyhow!("missing query parameter: {key}"))
    }

    fn reject_protected(relative: &str) -> Result<()> {
        if is_protected_portal_path(relative) {
            bail!("protected configuration file")
        }
        Ok(())
    }

    fn sibling_path(path: &Path, extension: &str) -> Result<std::path::PathBuf> {
        let stem = path
            .file_stem()
            .and_then(|value| value.to_str())
            .ok_or_else(|| anyhow!("filename required"))?;
        let parent = path
            .parent()
            .ok_or_else(|| anyhow!("parent folder required"))?;
        Ok(parent.join(format!("{stem}.{extension}")))
    }

    fn temporary_path(path: &Path) -> Result<std::path::PathBuf> {
        sibling_path(path, "TMP")
    }

    fn commit_atomic_upload(temporary: &Path, destination: &Path) -> Result<()> {
        let backup = sibling_path(destination, "BAK")?;
        if backup.exists() {
            fs::remove_file(&backup)?;
        }
        let had_destination = destination.exists();
        if had_destination {
            fs::rename(destination, &backup)?;
        }
        if let Err(error) = fs::rename(temporary, destination) {
            if had_destination {
                let _ = fs::rename(&backup, destination);
            }
            let _ = fs::remove_file(temporary);
            return Err(error.into());
        }
        if had_destination {
            fs::remove_file(&backup)?;
        }
        Ok(())
    }

    fn list_directory_json(relative: &str) -> Result<String> {
        let path = resolve_portal_path(relative).map_err(|error| anyhow!(error))?;
        let mut entries = Vec::new();
        for entry in fs::read_dir(path)?.take(WIFI_TRANSFER_MAX_DIRECTORY_ROWS) {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            let child_relative = format!("{}/{}", relative.trim_end_matches('/'), name);
            if is_protected_portal_path(&child_relative) || !super::is_portal_component(&name) {
                continue;
            }
            let metadata = entry.metadata()?;
            entries.push((name, metadata.is_dir(), metadata.len()));
        }
        entries.sort_by(|left, right| left.0.cmp(&right.0));
        let mut json = String::from("[");
        for (index, (name, directory, size)) in entries.into_iter().enumerate() {
            if index > 0 {
                json.push(',');
            }
            let kind = if directory { "folder" } else { "file" };
            json.push_str(&format!(
                r#"{{"name":"{}","kind":"{kind}","size":{size}}}"#,
                json_escape(&name)
            ));
        }
        json.push(']');
        Ok(json)
    }

    fn fetch_gutenberg_books(query: &str) -> Result<Vec<crate::opds::OpdsBook>> {
        let config = HttpConfiguration {
            crt_bundle_attach: Some(sys::esp_crt_bundle_attach),
            timeout: Some(Duration::from_secs(NETWORK_FETCH_TIMEOUT_SECONDS)),
            ..Default::default()
        };
        let connection =
            EspHttpConnection::new(&config).context("HTTPS connection initialization failed")?;
        let mut client = HttpClient::wrap(connection);
        let url = crate::opds::gutenberg_search_url(query);
        let headers = [
            ("accept", "application/atom+xml, application/xml"),
            ("accept-encoding", "identity"),
            ("user-agent", PROJECT_GUTENBERG_USER_AGENT),
        ];
        let request = client
            .request(Method::Get, &url, &headers)
            .context("book catalog request setup failed")?;
        let mut response = request.submit().context("book catalog request failed")?;
        if response.status() != 200 {
            bail!("古腾堡书库返回 HTTP {}。", response.status());
        }
        let mut body = Vec::with_capacity(16 * 1024);
        let mut chunk = [0_u8; WIFI_TRANSFER_STREAM_CHUNK_BYTES];
        loop {
            let read = io::try_read_full(&mut response, &mut chunk)
                .map_err(|error| anyhow!("book catalog read failed: {:?}", error.0))?;
            if read == 0 {
                break;
            }
            if body.len().saturating_add(read) > crate::opds::OPDS_FEED_LIMIT_BYTES {
                bail!("书目页面超过 64 KiB 限制。");
            }
            body.extend_from_slice(&chunk[..read]);
        }
        let text = core::str::from_utf8(&body).context("书目响应不是 UTF-8")?;
        crate::opds::parse_opds_feed(text).map_err(|error| anyhow!(error))
    }

    fn download_gutenberg_book(book: &crate::opds::OpdsBook) -> Result<(String, String)> {
        if !crate::opds::is_allowed_gutenberg_epub_url(&book.download_url) {
            bail!("书目下载地址不在允许范围内。");
        }
        let number = gutenberg_book_number(&book.download_url)?;
        let file_name = format!("B{number:07}.EPUB");
        let directory = Path::new(crate::reader::READER_BOOKS_DIRECTORY);
        fs::create_dir_all(directory).context("create BOOKS folder failed")?;
        let destination = directory.join(&file_name);
        if destination.exists() {
            bail!("这本书已存在于 TF 卡：{file_name}");
        }
        let temporary = temporary_path(&destination)?;
        if temporary.exists() {
            bail!("发现同名未完成下载临时文件：{}", temporary.display());
        }

        let result = (|| -> Result<(String, String)> {
            let config = HttpConfiguration {
                crt_bundle_attach: Some(sys::esp_crt_bundle_attach),
                timeout: Some(Duration::from_secs(NETWORK_FETCH_TIMEOUT_SECONDS)),
                ..Default::default()
            };
            let connection = EspHttpConnection::new(&config)
                .context("HTTPS connection initialization failed")?;
            let mut client = HttpClient::wrap(connection);
            let headers = [
                ("accept", "application/epub+zip, application/octet-stream"),
                ("accept-encoding", "identity"),
                ("user-agent", PROJECT_GUTENBERG_USER_AGENT),
            ];
            let request = client
                .request(Method::Get, &book.download_url, &headers)
                .context("EPUB request setup failed")?;
            let mut response = request.submit().context("EPUB request failed")?;
            if response.status() != 200 {
                bail!("古腾堡下载端返回 HTTP {}。", response.status());
            }
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temporary)
                .context("create EPUB temporary file failed")?;
            let mut total = 0_usize;
            let mut chunk = [0_u8; WIFI_TRANSFER_STREAM_CHUNK_BYTES];
            loop {
                let read = io::try_read_full(&mut response, &mut chunk)
                    .map_err(|error| anyhow!("EPUB response read failed: {:?}", error.0))?;
                if read == 0 {
                    break;
                }
                total = total.saturating_add(read);
                if total > crate::epub::EPUB_ARCHIVE_BYTES_LIMIT {
                    bail!("EPUB 超过设备现有 16 MiB 阅读器限制。");
                }
                StdWrite::write_all(&mut file, &chunk[..read])?;
            }
            if total == 0 {
                bail!("服务器返回了空书籍文件。");
            }
            file.sync_all()?;
            drop(file);
            let title = crate::epub::read_epub_title_on_worker(&temporary)
                .map_err(|error| anyhow!("下载文件未通过 EPUB 校验：{error}"))?;
            if destination.exists() {
                bail!("目标文件已存在，拒绝覆盖：{file_name}");
            }
            fs::rename(&temporary, &destination).context("commit EPUB file failed")?;
            Ok((file_name.clone(), title))
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result
    }

    fn gutenberg_book_number(url: &str) -> Result<u32> {
        let path = url
            .strip_prefix("https://www.gutenberg.org/ebooks/")
            .ok_or_else(|| anyhow!("invalid Gutenberg ebook path"))?;
        let digits = path
            .split(['.', '/', '?'])
            .next()
            .ok_or_else(|| anyhow!("Gutenberg ebook number missing"))?;
        let number = digits
            .parse::<u32>()
            .context("Gutenberg ebook number is invalid")?;
        if number > 9_999_999 {
            bail!("Gutenberg ebook number exceeds the FAT filename range");
        }
        Ok(number)
    }

    fn fetch_archive_mp3(url: &str, destination: &Path) -> Result<usize> {
        if !crate::online_audio::is_allowed_archive_mp3_url(url) {
            bail!("音频地址不在允许范围内。");
        }
        fs::create_dir_all(crate::music::MUSIC_ROOT).context("create MUSIC folder failed")?;
        let result = (|| -> Result<usize> {
            let headers = [
                ("accept", "audio/mpeg, application/octet-stream"),
                ("accept-encoding", "identity"),
                ("user-agent", "MoonlightOS/1"),
            ];
            let mut current_url = url.to_string();
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(destination)
                .context("create audio temporary file failed")?;
            let mut total = 0_usize;
            let mut complete = false;
            for redirect_count in 0..=3 {
                let config = HttpConfiguration {
                    crt_bundle_attach: Some(sys::esp_crt_bundle_attach),
                    timeout: Some(Duration::from_secs(NETWORK_FETCH_TIMEOUT_SECONDS)),
                    follow_redirects_policy: FollowRedirectsPolicy::FollowNone,
                    ..Default::default()
                };
                let connection = EspHttpConnection::new(&config)
                    .context("HTTPS connection initialization failed")?;
                let mut client = HttpClient::wrap(connection);
                let request = client
                    .request(Method::Get, &current_url, &headers)
                    .context("MP3 request setup failed")?;
                let mut response = request.submit().context("MP3 request failed")?;
                let status = response.status();
                if matches!(status, 301 | 302 | 303 | 307 | 308) {
                    if redirect_count == 3 {
                        bail!("音频源重定向次数超过限制。");
                    }
                    let location = response
                        .header("location")
                        .map(str::to_string)
                        .ok_or_else(|| anyhow!("音频源重定向缺少 Location。"))?;
                    current_url =
                        crate::online_audio::resolve_archive_mp3_redirect(&current_url, &location)
                            .ok_or_else(|| anyhow!("音频源重定向超出 Internet Archive 范围。"))?;
                    if current_url.len() > 512 {
                        bail!("音频重定向地址超出限制。");
                    }
                    continue;
                }
                if status != 200 {
                    bail!("音频源返回 HTTP {status}。");
                }
                let mut chunk = [0_u8; WIFI_TRANSFER_STREAM_CHUNK_BYTES];
                loop {
                    let read = io::try_read_full(&mut response, &mut chunk)
                        .map_err(|error| anyhow!("MP3 response read failed: {:?}", error.0))?;
                    if read == 0 {
                        break;
                    }
                    total = total.saturating_add(read);
                    if total > MAX_NETWORK_AUDIO_BYTES {
                        bail!("网络音频超过 32 MiB 限制。");
                    }
                    StdWrite::write_all(&mut file, &chunk[..read])?;
                }
                complete = true;
                break;
            }
            if !complete {
                bail!("音频源重定向未能完成。");
            }
            if total < 4 {
                bail!("网络音频文件为空或过短。");
            }
            file.sync_all()?;
            drop(file);
            let mut signature = [0_u8; 3];
            let mut check = File::open(destination)?;
            StdRead::read_exact(&mut check, &mut signature)?;
            if !(signature == *b"ID3" || (signature[0] == 0xFF && signature[1] & 0xE0 == 0xE0)) {
                bail!("下载内容不是可识别的 MP3 文件。");
            }
            Ok(total)
        })();
        if result.is_err() {
            let _ = fs::remove_file(destination);
        }
        result
    }

    fn json_escape(value: &str) -> String {
        let mut escaped = String::with_capacity(value.len());
        for character in value.chars() {
            match character {
                '"' => escaped.push_str("\\\""),
                '\\' => escaped.push_str("\\\\"),
                '\n' => escaped.push_str("\\n"),
                '\r' => escaped.push_str("\\r"),
                '\t' => escaped.push_str("\\t"),
                character if character.is_control() => {
                    use core::fmt::Write as _;
                    let _ = write!(escaped, "\\u{:04x}", u32::from(character));
                }
                character => escaped.push(character),
            }
        }
        escaped
    }
}

#[cfg(test)]
mod tests {
    use super::{
        is_fat83_component, is_portal_component, is_protected_portal_path, query_value,
        resolve_portal_path, WifiTransferSnapshot, WifiTransferState,
    };

    #[test]
    fn portal_is_off_until_the_user_explicitly_starts_it() {
        let snapshot = WifiTransferSnapshot::default();
        assert_eq!(snapshot.state, WifiTransferState::Off);
        assert!(!snapshot.is_active());
    }

    #[test]
    fn portal_paths_are_confined_and_fat83_safe() {
        assert!(resolve_portal_path("/BOOKS/POIROT01.EPU").is_ok());
        assert!(resolve_portal_path("/BOOKS/B0000011.EPUB").is_ok());
        assert!(resolve_portal_path("../WIFI.TXT").is_err());
        assert!(resolve_portal_path("/BOOKS/long-file-name.txt").is_err());
        assert!(is_fat83_component("MAIN.LUA"));
        assert!(is_fat83_component("SUDOKU"));
        assert!(!is_fat83_component("NOT FAT SAFE.TXT"));
        assert!(is_portal_component("B0000011.EPUB"));
        assert!(!is_portal_component("NOT FAT SAFE.EPUB"));
    }

    #[test]
    fn configuration_files_are_protected() {
        assert!(is_protected_portal_path("/WIFI.TXT"));
        assert!(is_protected_portal_path("ALARMS.TXT"));
        assert!(is_protected_portal_path("/VOICE/META.TXT"));
        assert!(is_protected_portal_path("VOICE/SETTINGS.TXT"));
        assert!(is_protected_portal_path("APPS/CALENDAR/EVENTS.TMP"));
        assert!(is_protected_portal_path("APPS/CALENDAR/EVENTS.BAK"));
        assert!(!is_protected_portal_path("APPS/CALENDAR/EVENTS.TXT"));
        assert!(!is_protected_portal_path("/VOICE/VOICE001.WAV"));
        assert!(!is_protected_portal_path("/BOOKS/NOTES001.TXT"));
    }

    #[test]
    fn query_parser_decodes_portal_paths() {
        assert_eq!(
            query_value("/api/list?code=123456&path=%2FBOOKS", "path").as_deref(),
            Some("/BOOKS")
        );
    }
}
