//! Read-only sleep-image discovery and strict native-panel BMP decoding.
//!
//! Sleep assets live below `/sdcard/RUSTMIX/SLEEP`. They are deliberately
//! decoded into the panel's native 800 × 480, 1-bpp framebuffer rather than
//! passing through the logical 480 × 800 portrait UI rotation layer.

use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

use crate::framebuffer::{FrameBuffer, FRAMEBUFFER_SIZE, HEIGHT, ROW_BYTES, WIDTH};
use anyhow::{anyhow, bail, Context, Result};

/// Runtime directory containing removable-SD sleep images.
pub const SLEEP_IMAGE_DIRECTORY: &str = "/sdcard/RUSTMIX/SLEEP";
/// Bounded number of files examined on each entry to sleep mode.
pub const MAX_SLEEP_IMAGE_CANDIDATES: usize = 32;
const MAX_SLEEP_DIRECTORY_ENTRIES: usize = 256;
const BMP_FILE_HEADER_BYTES: usize = 14;
const BMP_INFO_HEADER_BYTES: usize = 40;
const BMP_PALETTE_BYTES: usize = 8;
const BMP_MIN_PIXEL_OFFSET: usize =
    BMP_FILE_HEADER_BYTES + BMP_INFO_HEADER_BYTES + BMP_PALETTE_BYTES;
const EMBEDDED_SLEEP_IMAGE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/sleep-image.bmp"));
pub const REFERENCE_SLEEP_IMAGE_NAME: &str = "MOONREF.BMP";
pub const ACTIVE_SLEEP_IMAGE_FILE: &str = "ACTIVE.TXT";

/// Persist a validated selection; an invalid/missing selection never replaces the image.
pub fn set_active_sleep_image(directory: &Path, name: &str) -> Result<()> {
    if name.len() > 12
        || !name.to_ascii_uppercase().ends_with(".BMP")
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_')
    {
        bail!("invalid wallpaper filename");
    }
    decode_sleep_bmp_file(&directory.join(name))?;
    let temporary = directory.join("ACTIVE.TMP");
    let destination = directory.join(ACTIVE_SLEEP_IMAGE_FILE);
    let backup = directory.join("ACTIVE.BAK");
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&temporary)?;
    file.write_all(name.as_bytes())?;
    file.sync_all()?;
    drop(file);
    if backup.exists() {
        fs::remove_file(&backup)?;
    }
    let previous = destination.exists();
    if previous {
        fs::rename(&destination, &backup)?;
    }
    if let Err(error) = fs::rename(&temporary, &destination) {
        if previous {
            let _ = fs::rename(&backup, &destination);
        }
        return Err(error.into());
    }
    if previous {
        fs::remove_file(backup)?;
    }
    Ok(())
}
const SLEEP_IMAGE_TEMPORARY_NAME: &str = "MOONLGT.TMP";
const REFERENCE_SLEEP_IMAGE_V1_MARKER_CONTENT: &[u8] = b"moonlight-reference-image-v1\n";
const REFERENCE_SLEEP_IMAGE_V2_MARKER_CONTENT: &[u8] = b"moonlight-reference-image-v2\n";
const REFERENCE_SLEEP_IMAGE_V3_MARKER_CONTENT: &[u8] = b"moonlight-reference-image-v3\n";
const REFERENCE_SLEEP_IMAGE_V4_MARKER_CONTENT: &[u8] = b"moonlight-reference-image-v4\n";
const REFERENCE_SLEEP_IMAGE_V5_MARKER_CONTENT: &[u8] = b"moonlight-reference-image-v5\n";
const REFERENCE_SLEEP_IMAGE_MARKER_CONTENT: &[u8] =
    b"moonlight-reference-image-refresh-20261116-photo-default\n";
const REFERENCE_SLEEP_IMAGE_INSTALL_GENERATION: &[u8] = b"refresh-20261116-photo-default";

/// Install the user's requested reference image once and select it as the
/// initial active wallpaper. Later phone selections remain active on reboot.
pub fn install_embedded_sleep_image(directory: impl AsRef<Path>) -> Result<bool> {
    install_sleep_image(EMBEDDED_SLEEP_IMAGE, directory.as_ref())
}

fn install_sleep_image(image: &[u8], directory: &Path) -> Result<bool> {
    if image.is_empty() {
        bail!("embedded sleep image is empty");
    }
    decode_sleep_bmp(image).context("embedded sleep image is invalid")?;

    fs::create_dir_all(directory)
        .with_context(|| format!("create sleep-image directory {}", directory.display()))?;
    let destination = directory.join(REFERENCE_SLEEP_IMAGE_NAME);
    let marker = reference_image_install_marker(directory, image);
    if marker.exists() {
        let contents = fs::read(&marker)
            .with_context(|| format!("read sleep image install marker {}", marker.display()))?;
        if contents == REFERENCE_SLEEP_IMAGE_MARKER_CONTENT && destination.is_file() {
            return Ok(false);
        }
        if contents != REFERENCE_SLEEP_IMAGE_MARKER_CONTENT
            && contents != REFERENCE_SLEEP_IMAGE_V1_MARKER_CONTENT
            && contents != REFERENCE_SLEEP_IMAGE_V2_MARKER_CONTENT
            && contents != REFERENCE_SLEEP_IMAGE_V3_MARKER_CONTENT
            && contents != REFERENCE_SLEEP_IMAGE_V4_MARKER_CONTENT
            && contents != REFERENCE_SLEEP_IMAGE_V5_MARKER_CONTENT
        {
            bail!(
                "sleep image install marker {} exists with different contents",
                marker.display()
            );
        }
    }

    let temporary = directory.join(SLEEP_IMAGE_TEMPORARY_NAME);
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&temporary)
        .with_context(|| format!("create temporary sleep image {}", temporary.display()))?;
    file.write_all(image)
        .with_context(|| format!("write temporary sleep image {}", temporary.display()))?;
    file.sync_all()
        .with_context(|| format!("sync temporary sleep image {}", temporary.display()))?;
    drop(file);
    if destination.exists() {
        fs::remove_file(&destination)
            .with_context(|| format!("replace reference sleep image {}", destination.display()))?;
    }
    fs::rename(&temporary, &destination).with_context(|| {
        format!(
            "install sleep image {} as {}",
            temporary.display(),
            destination.display()
        )
    })?;
    set_active_sleep_image(directory, REFERENCE_SLEEP_IMAGE_NAME)
        .context("select the refreshed reference photo as the active wallpaper")?;
    let mut marker_file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&marker)
        .with_context(|| format!("create sleep image install marker {}", marker.display()))?;
    marker_file
        .write_all(REFERENCE_SLEEP_IMAGE_MARKER_CONTENT)
        .with_context(|| format!("write sleep image install marker {}", marker.display()))?;
    marker_file
        .sync_all()
        .with_context(|| format!("sync sleep image install marker {}", marker.display()))?;
    Ok(true)
}

fn reference_image_install_marker(directory: &Path, image: &[u8]) -> PathBuf {
    let hash = image
        .iter()
        .chain(REFERENCE_SLEEP_IMAGE_INSTALL_GENERATION.iter())
        .fold(0x811C_9DC5_u32, |hash, byte| {
            (hash ^ u32::from(*byte)).wrapping_mul(0x0100_0193)
        });
    directory.join(format!("M{:07X}.OK", hash & 0x0FFF_FFFF))
}

/// Scan diagnostics retained with the selected frame so serial logs can
/// distinguish a missing directory from incomplete FAT VFS type hints.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SleepImageScanStats {
    pub raw_entries: usize,
    pub candidate_entries: usize,
    pub metadata_fallbacks: usize,
    pub ignored_entries: usize,
    pub rejected_entries: usize,
}

/// Random-selection diagnostics retained with the selected frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SleepImageChoice {
    pub random_word: u32,
    pub previous_index: Option<usize>,
    pub selected_index: usize,
    pub anti_repeat: bool,
}

/// One selected sleep image ready for direct native-panel transfer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SleepImageSelection {
    pub file_name: String,
    pub frame: FrameBuffer,
    pub valid_count: usize,
    pub rejected_count: usize,
    pub raw_entries: usize,
    pub candidate_entries: usize,
    pub metadata_fallbacks: usize,
    pub ignored_entries: usize,
    pub scan_error: Option<String>,
    pub choice: Option<SleepImageChoice>,
    pub fallback: bool,
}

/// Read-only SD-backed sleep-image catalog.
#[derive(Clone, Debug)]
pub struct SleepImageCatalog {
    directory: PathBuf,
    last_selected_file_name: Option<String>,
}

impl Default for SleepImageCatalog {
    fn default() -> Self {
        Self::new(SLEEP_IMAGE_DIRECTORY)
    }
}

impl SleepImageCatalog {
    #[must_use]
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
            last_selected_file_name: None,
        }
    }

    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Scan read-only assets, skip malformed BMPs and select a hardware-seeded
    /// random valid image. When multiple assets exist, the previous image is
    /// removed from the choice space so consecutive entries never repeat it.
    /// Missing or invalid directories fall back to a built-in native-panel
    /// sleep frame.
    pub fn select_random(&mut self, random_word: u32) -> SleepImageSelection {
        match self.scan_valid_images() {
            Ok((valid, mut stats)) if !valid.is_empty() => {
                let previous_index = self
                    .last_selected_file_name
                    .as_deref()
                    .and_then(|previous| {
                        valid
                            .iter()
                            .position(|path| file_name_label(path) == previous)
                    });
                let active_path = self.directory.join(ACTIVE_SLEEP_IMAGE_FILE);
                let active = fs::metadata(&active_path)
                    .ok()
                    .filter(|m| m.len() <= 12)
                    .and_then(|_| fs::read(&active_path).ok())
                    .filter(|bytes| bytes.len() <= 12)
                    .and_then(|bytes| String::from_utf8(bytes).ok());
                let preferred_index = active
                    .as_deref()
                    .and_then(|name| {
                        valid
                            .iter()
                            .position(|path| file_name_label(path).eq_ignore_ascii_case(name))
                    })
                    .or_else(|| {
                        valid.iter().position(|path| {
                            file_name_label(path).eq_ignore_ascii_case(REFERENCE_SLEEP_IMAGE_NAME)
                        })
                    });
                let (index, anti_repeat) = preferred_index.map_or_else(
                    || choose_random_index(valid.len(), previous_index, random_word),
                    |index| (index, previous_index != Some(index)),
                );
                let path = &valid[index];
                let file_name = file_name_label(path);
                self.last_selected_file_name = Some(file_name.clone());
                let choice = Some(SleepImageChoice {
                    random_word,
                    previous_index,
                    selected_index: index,
                    anti_repeat,
                });
                match decode_sleep_bmp_file(path) {
                    Ok(frame) => {
                        self.selection(file_name, frame, valid.len(), stats, None, choice, false)
                    }
                    Err(error) => {
                        stats.rejected_entries = stats.rejected_entries.saturating_add(1);
                        self.fallback(
                            stats,
                            Some(format!("selected BMP decode failed: {error:#}")),
                        )
                    }
                }
            }
            Ok((_valid, stats)) => self.fallback(stats, None),
            Err(error) => self.fallback(
                SleepImageScanStats::default(),
                Some(format!("directory scan failed: {error}")),
            ),
        }
    }

    fn scan_valid_images(&self) -> io::Result<(Vec<PathBuf>, SleepImageScanStats)> {
        let mut candidates = Vec::new();
        let mut stats = SleepImageScanStats::default();
        for entry in fs::read_dir(&self.directory)?.take(MAX_SLEEP_DIRECTORY_ENTRIES) {
            let entry = entry?;
            stats.raw_entries = stats.raw_entries.saturating_add(1);

            let hinted_type = entry.file_type().ok();
            if hinted_type
                .as_ref()
                .is_some_and(|file_type| file_type.is_symlink())
            {
                stats.ignored_entries = stats.ignored_entries.saturating_add(1);
                continue;
            }

            // ESP-IDF FAT VFS may expose an incomplete d_type hint. Mirror the
            // verified read-only Files browser: use metadata from the
            // immediately following stat call as the final classification.
            let metadata = entry.metadata()?;
            let hint_is_incomplete = hinted_type.as_ref().map_or(true, |file_type| {
                !file_type.is_file() && !file_type.is_dir()
            });
            if hint_is_incomplete {
                stats.metadata_fallbacks = stats.metadata_fallbacks.saturating_add(1);
            }

            if !metadata.file_type().is_file() || !has_bmp_extension(&entry.path()) {
                stats.ignored_entries = stats.ignored_entries.saturating_add(1);
                continue;
            }
            stats.candidate_entries = stats.candidate_entries.saturating_add(1);
            candidates.push(entry.path());
            if candidates.len() == MAX_SLEEP_IMAGE_CANDIDATES {
                break;
            }
        }
        candidates.sort_by_key(|path| file_name_label(path).to_ascii_uppercase());

        let mut valid = Vec::new();
        for path in candidates {
            match decode_sleep_bmp_file(&path) {
                Ok(_) => valid.push(path),
                Err(_) => stats.rejected_entries = stats.rejected_entries.saturating_add(1),
            }
        }
        Ok((valid, stats))
    }

    fn fallback(
        &self,
        stats: SleepImageScanStats,
        scan_error: Option<String>,
    ) -> SleepImageSelection {
        self.selection(
            "built-in".into(),
            built_in_sleep_frame(),
            0,
            stats,
            scan_error,
            None,
            true,
        )
    }

    fn selection(
        &self,
        file_name: String,
        frame: FrameBuffer,
        valid_count: usize,
        stats: SleepImageScanStats,
        scan_error: Option<String>,
        choice: Option<SleepImageChoice>,
        fallback: bool,
    ) -> SleepImageSelection {
        SleepImageSelection {
            file_name,
            frame,
            valid_count,
            rejected_count: stats.rejected_entries,
            raw_entries: stats.raw_entries,
            candidate_entries: stats.candidate_entries,
            metadata_fallbacks: stats.metadata_fallbacks,
            ignored_entries: stats.ignored_entries,
            scan_error,
            choice,
            fallback,
        }
    }
}

/// Choose a bounded random slot while excluding the previous slot when possible.
fn choose_random_index(
    valid_count: usize,
    previous_index: Option<usize>,
    random_word: u32,
) -> (usize, bool) {
    if valid_count <= 1 {
        return (0, false);
    }

    if let Some(previous_index) = previous_index.filter(|index| *index < valid_count) {
        let slot = random_word as usize % (valid_count - 1);
        let selected_index = if slot >= previous_index {
            slot + 1
        } else {
            slot
        };
        (selected_index, true)
    } else {
        (random_word as usize % valid_count, false)
    }
}

/// Decode one strict uncompressed 1-bpp Windows BMP into native panel bytes.
pub fn decode_sleep_bmp_file(path: &Path) -> Result<FrameBuffer> {
    if fs::metadata(path)?.len() > 65_536 {
        bail!("sleep image exceeds native BMP size limit");
    }
    let bytes = fs::read(path).with_context(|| format!("read sleep BMP {}", path.display()))?;
    decode_sleep_bmp(&bytes)
}

/// Decode bytes using a deliberately narrow hardware-safe BMP contract.
pub fn decode_sleep_bmp(bytes: &[u8]) -> Result<FrameBuffer> {
    if bytes.len() < BMP_MIN_PIXEL_OFFSET {
        bail!("BMP is shorter than the required header and palette");
    }
    if &bytes[0..2] != b"BM" {
        bail!("BMP signature is missing");
    }

    let declared_size = read_u32(bytes, 2)? as usize;
    let pixel_offset = read_u32(bytes, 10)? as usize;
    let dib_header_size = read_u32(bytes, 14)? as usize;
    let width = read_i32(bytes, 18)?;
    let height = read_i32(bytes, 22)?;
    let planes = read_u16(bytes, 26)?;
    let bits_per_pixel = read_u16(bytes, 28)?;
    let compression = read_u32(bytes, 30)?;

    if declared_size != bytes.len() {
        bail!(
            "BMP declared size {declared_size} does not match actual size {}",
            bytes.len()
        );
    }
    if dib_header_size < BMP_INFO_HEADER_BYTES {
        bail!("unsupported BMP DIB header size {dib_header_size}");
    }
    if width != WIDTH as i32 || height != HEIGHT as i32 {
        bail!("sleep BMP must be native {} x {} bottom-up", WIDTH, HEIGHT);
    }
    if planes != 1 || bits_per_pixel != 1 || compression != 0 {
        bail!("sleep BMP must be uncompressed 1-bpp BI_RGB");
    }
    if pixel_offset < BMP_MIN_PIXEL_OFFSET || pixel_offset + FRAMEBUFFER_SIZE > bytes.len() {
        bail!("sleep BMP pixel payload is truncated or has an invalid offset");
    }

    let palette0 = palette_luma(bytes, 54)?;
    let palette1 = palette_luma(bytes, 58)?;
    let invert_bits = match (palette0, palette1) {
        (0, 255) => false,
        (255, 0) => true,
        _ => bail!("sleep BMP palette must contain one black and one white entry"),
    };

    let source = &bytes[pixel_offset..pixel_offset + FRAMEBUFFER_SIZE];
    let mut native = vec![0_u8; FRAMEBUFFER_SIZE];
    for destination_y in 0..HEIGHT as usize {
        let source_y = HEIGHT as usize - 1 - destination_y;
        let source_row = &source[source_y * ROW_BYTES..(source_y + 1) * ROW_BYTES];
        let destination_row =
            &mut native[destination_y * ROW_BYTES..(destination_y + 1) * ROW_BYTES];
        if invert_bits {
            for (destination, source) in destination_row.iter_mut().zip(source_row.iter()) {
                *destination = !*source;
            }
        } else {
            destination_row.copy_from_slice(source_row);
        }
    }

    FrameBuffer::from_native_bytes(native).map_err(|message| anyhow!(message))
}

fn built_in_sleep_frame() -> FrameBuffer {
    // `build.rs` validates the embedded native BMP before compilation. Use
    // that same photograph when the SD card is missing or has no valid image;
    // a rectangle-only placeholder was the reason the saver appeared blank.
    decode_sleep_bmp(EMBEDDED_SLEEP_IMAGE).unwrap_or_else(|_| FrameBuffer::new_white())
}

fn has_bmp_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("bmp"))
}

fn file_name_label(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("sleep.bmp")
        .to_string()
}

fn palette_luma(bytes: &[u8], offset: usize) -> Result<u8> {
    let blue = *bytes
        .get(offset)
        .ok_or_else(|| anyhow!("BMP palette is truncated"))?;
    let green = *bytes
        .get(offset + 1)
        .ok_or_else(|| anyhow!("BMP palette is truncated"))?;
    let red = *bytes
        .get(offset + 2)
        .ok_or_else(|| anyhow!("BMP palette is truncated"))?;
    if red == green && green == blue {
        Ok(red)
    } else {
        bail!("sleep BMP palette entries must be grayscale")
    }
}

fn read_u16(bytes: &[u8], offset: usize) -> Result<u16> {
    let slice = bytes
        .get(offset..offset + 2)
        .ok_or_else(|| anyhow!("BMP header is truncated"))?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32(bytes: &[u8], offset: usize) -> Result<u32> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| anyhow!("BMP header is truncated"))?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn read_i32(bytes: &[u8], offset: usize) -> Result<i32> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| anyhow!("BMP header is truncated"))?;
    Ok(i32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::{Path, PathBuf},
        time::{SystemTime, UNIX_EPOCH},
    };

    use super::{
        built_in_sleep_frame, decode_sleep_bmp, install_sleep_image,
        reference_image_install_marker, set_active_sleep_image, SleepImageCatalog,
        ACTIVE_SLEEP_IMAGE_FILE, EMBEDDED_SLEEP_IMAGE, REFERENCE_SLEEP_IMAGE_MARKER_CONTENT,
        REFERENCE_SLEEP_IMAGE_NAME, REFERENCE_SLEEP_IMAGE_V1_MARKER_CONTENT,
        REFERENCE_SLEEP_IMAGE_V3_MARKER_CONTENT, REFERENCE_SLEEP_IMAGE_V4_MARKER_CONTENT,
        REFERENCE_SLEEP_IMAGE_V5_MARKER_CONTENT, SLEEP_IMAGE_TEMPORARY_NAME,
    };
    use crate::framebuffer::{FRAMEBUFFER_SIZE, HEIGHT, ROW_BYTES};

    fn fixture() -> Vec<u8> {
        include_bytes!("../examples/sd-card/RUSTMIX/SLEEP/SLEEP.BMP").to_vec()
    }

    #[test]
    fn accepts_uploaded_native_sleep_fixture() {
        let frame = decode_sleep_bmp(&fixture()).unwrap();
        assert_eq!(frame.as_bytes().len(), FRAMEBUFFER_SIZE);
    }

    #[test]
    fn image_install_temporary_name_fits_fat_short_name_rules() {
        let (stem, extension) = SLEEP_IMAGE_TEMPORARY_NAME
            .split_once('.')
            .expect("temporary image name must include an extension");

        assert!(!stem.is_empty());
        assert!(stem.len() <= 8);
        assert!(!extension.is_empty());
        assert!(extension.len() <= 3);
        assert!(stem.bytes().all(|byte| byte.is_ascii_alphanumeric()));
        assert!(extension.bytes().all(|byte| byte.is_ascii_alphanumeric()));
    }

    #[test]
    fn reference_install_marker_is_stable_and_fat_short_name_compatible() {
        let image = fixture();
        let first = reference_image_install_marker(Path::new("/sdcard"), &image);
        let second = reference_image_install_marker(Path::new("/sdcard"), &image);
        assert_eq!(first, second);
        let name = first.file_name().unwrap().to_str().unwrap();
        let (stem, extension) = name.split_once('.').unwrap();
        assert_eq!(stem.len(), 8);
        assert_eq!(extension, "OK");
        assert!(stem.bytes().all(|byte| byte.is_ascii_alphanumeric()));
    }

    #[test]
    fn reference_image_name_fits_fat_short_name_rules() {
        let (stem, extension) = REFERENCE_SLEEP_IMAGE_NAME
            .split_once('.')
            .expect("reference image name must include an extension");

        assert!(!stem.is_empty());
        assert!(stem.len() <= 8);
        assert!(!extension.is_empty());
        assert!(extension.len() <= 3);
        assert!(!extension.contains('.'));
        assert!(stem.bytes().all(|byte| byte.is_ascii_alphanumeric()));
        assert!(extension.bytes().all(|byte| byte.is_ascii_alphanumeric()));
    }

    #[test]
    fn embedded_reference_image_replaces_once_and_preserves_later_edits() {
        let root = unique_temp_dir("embedded-install");
        fs::create_dir_all(&root).unwrap();
        let destination = root.join(REFERENCE_SLEEP_IMAGE_NAME);
        fs::write(&destination, b"older reference image").unwrap();
        let unrelated_marker = root.join("REFIMG.OK");
        fs::write(&unrelated_marker, b"keep marker from user data").unwrap();

        let image = fixture();
        let marker = reference_image_install_marker(&root, &image);
        fs::write(&marker, b"moonlight-reference-image-v2\n").unwrap();
        assert!(install_sleep_image(&image, &root).unwrap());
        assert_eq!(fs::read(&destination).unwrap(), image);
        assert_eq!(
            fs::read(root.join(ACTIVE_SLEEP_IMAGE_FILE)).unwrap(),
            REFERENCE_SLEEP_IMAGE_NAME.as_bytes()
        );
        assert_eq!(
            fs::read(&marker).unwrap(),
            REFERENCE_SLEEP_IMAGE_MARKER_CONTENT
        );
        assert_eq!(
            fs::read(&unrelated_marker).unwrap(),
            b"keep marker from user data"
        );
        fs::write(&destination, b"later user customization").unwrap();
        assert!(!install_sleep_image(&fixture(), &root).unwrap());
        assert_eq!(fs::read(&destination).unwrap(), b"later user customization");

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reference_image_install_refreshes_v1_marker_once() {
        let root = unique_temp_dir("embedded-install-v1-marker");
        let image = fixture();
        let marker = reference_image_install_marker(&root, &image);
        fs::create_dir_all(&root).unwrap();
        fs::write(&marker, REFERENCE_SLEEP_IMAGE_V1_MARKER_CONTENT).unwrap();

        assert!(install_sleep_image(&image, &root).unwrap());
        assert_eq!(
            fs::read(root.join(REFERENCE_SLEEP_IMAGE_NAME)).unwrap(),
            image
        );
        assert_eq!(
            fs::read(&marker).unwrap(),
            REFERENCE_SLEEP_IMAGE_MARKER_CONTENT
        );

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reference_image_install_restores_missing_file_with_current_marker() {
        let root = unique_temp_dir("embedded-install-missing-file");
        let image = fixture();
        let marker = reference_image_install_marker(&root, &image);
        fs::create_dir_all(&root).unwrap();
        fs::write(&marker, REFERENCE_SLEEP_IMAGE_MARKER_CONTENT).unwrap();

        assert!(install_sleep_image(&image, &root).unwrap());
        assert_eq!(
            fs::read(root.join(REFERENCE_SLEEP_IMAGE_NAME)).unwrap(),
            image
        );

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reference_image_install_refreshes_v3_marker_once() {
        let root = unique_temp_dir("embedded-install-v3-marker");
        let image = fixture();
        let marker = reference_image_install_marker(&root, &image);
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join(REFERENCE_SLEEP_IMAGE_NAME),
            b"older reference image",
        )
        .unwrap();
        fs::write(&marker, REFERENCE_SLEEP_IMAGE_V3_MARKER_CONTENT).unwrap();

        assert!(install_sleep_image(&image, &root).unwrap());
        assert_eq!(
            fs::read(root.join(REFERENCE_SLEEP_IMAGE_NAME)).unwrap(),
            image
        );
        assert_eq!(
            fs::read(&marker).unwrap(),
            REFERENCE_SLEEP_IMAGE_MARKER_CONTENT
        );

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reference_image_install_refreshes_v4_marker_once() {
        let root = unique_temp_dir("embedded-install-v4-marker");
        let image = fixture();
        let marker = reference_image_install_marker(&root, &image);
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join(REFERENCE_SLEEP_IMAGE_NAME),
            b"older reference image",
        )
        .unwrap();
        fs::write(&marker, REFERENCE_SLEEP_IMAGE_V4_MARKER_CONTENT).unwrap();

        assert!(install_sleep_image(&image, &root).unwrap());
        assert_eq!(
            fs::read(root.join(REFERENCE_SLEEP_IMAGE_NAME)).unwrap(),
            image
        );
        assert_eq!(
            fs::read(&marker).unwrap(),
            REFERENCE_SLEEP_IMAGE_MARKER_CONTENT
        );

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn reference_image_install_refreshes_v5_marker_once() {
        let root = unique_temp_dir("embedded-install-v5-marker");
        let image = fixture();
        let marker = reference_image_install_marker(&root, &image);
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join(REFERENCE_SLEEP_IMAGE_NAME),
            b"older reference image",
        )
        .unwrap();
        fs::write(&marker, REFERENCE_SLEEP_IMAGE_V5_MARKER_CONTENT).unwrap();

        assert!(install_sleep_image(&image, &root).unwrap());
        assert_eq!(
            fs::read(root.join(REFERENCE_SLEEP_IMAGE_NAME)).unwrap(),
            image
        );
        assert_eq!(
            fs::read(&marker).unwrap(),
            REFERENCE_SLEEP_IMAGE_MARKER_CONTENT
        );

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_wrong_dimensions_and_color_depth() {
        let mut wrong_width = fixture();
        wrong_width[18..22].copy_from_slice(&799_i32.to_le_bytes());
        assert!(decode_sleep_bmp(&wrong_width).is_err());
        let mut wrong_depth = fixture();
        wrong_depth[28..30].copy_from_slice(&8_u16.to_le_bytes());
        assert!(decode_sleep_bmp(&wrong_depth).is_err());
    }

    #[test]
    fn rejects_compressed_and_truncated_payloads() {
        let mut compressed = fixture();
        compressed[30..34].copy_from_slice(&1_u32.to_le_bytes());
        assert!(decode_sleep_bmp(&compressed).is_err());
        let mut truncated = fixture();
        truncated.truncate(100);
        assert!(decode_sleep_bmp(&truncated).is_err());
    }

    #[test]
    fn reverses_bottom_up_rows_into_native_panel_order() {
        let mut bytes = fixture();
        let pixel_offset = 62;
        bytes[pixel_offset..pixel_offset + FRAMEBUFFER_SIZE].fill(0xFF);
        let bottom_row = pixel_offset + (HEIGHT as usize - 1) * ROW_BYTES;
        bytes[bottom_row] = 0x7F;
        let frame = decode_sleep_bmp(&bytes).unwrap();
        assert_eq!(frame.as_bytes()[0], 0x7F);
        assert_eq!(frame.as_bytes()[ROW_BYTES], 0xFF);
    }

    #[test]
    fn inverts_reversed_black_white_palette() {
        let mut bytes = fixture();
        bytes[54..58].copy_from_slice(&[255, 255, 255, 0]);
        bytes[58..62].copy_from_slice(&[0, 0, 0, 0]);
        let pixel_offset = 62;
        bytes[pixel_offset..pixel_offset + FRAMEBUFFER_SIZE].fill(0x00);
        let frame = decode_sleep_bmp(&bytes).unwrap();
        assert!(frame.as_bytes().iter().all(|byte| *byte == 0xFF));
    }

    #[test]
    fn install_markers_do_not_consume_the_image_budget() {
        let root = unique_temp_dir("wallpaper-markers");
        fs::create_dir_all(&root).unwrap();
        for index in 0..40 {
            fs::write(root.join(format!("M{index:07}.OK")), b"marker").unwrap();
        }
        fs::write(root.join("P0000001.BMP"), fixture()).unwrap();
        super::set_active_sleep_image(&root, "P0000001.BMP").unwrap();
        let selection = SleepImageCatalog::new(&root).select_random(0);
        assert_eq!(selection.file_name, "P0000001.BMP");
        assert!(!selection.fallback);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn phone_wallpaper_selection_overrides_reference_and_rejects_invalid_files() {
        let root = unique_temp_dir("phone-wallpaper");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join(REFERENCE_SLEEP_IMAGE_NAME), fixture()).unwrap();
        fs::write(root.join("P0000001.BMP"), fixture()).unwrap();
        super::set_active_sleep_image(&root, "P0000001.BMP").unwrap();
        let mut catalog = SleepImageCatalog::new(&root);
        assert_eq!(catalog.select_random(0).file_name, "P0000001.BMP");
        assert!(super::set_active_sleep_image(&root, "../BAD.BMP").is_err());
        fs::write(root.join("BAD.BMP"), b"invalid").unwrap();
        assert!(super::set_active_sleep_image(&root, "BAD.BMP").is_err());
        assert_eq!(catalog.select_random(1).file_name, "P0000001.BMP");
        fs::remove_file(root.join("P0000001.BMP")).unwrap();
        assert_eq!(
            catalog.select_random(1).file_name,
            REFERENCE_SLEEP_IMAGE_NAME
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn random_selection_avoids_immediate_repeat_when_multiple_assets_exist() {
        let root = unique_temp_dir("random-anti-repeat");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("SLEEP01.BMP"), fixture()).unwrap();
        fs::write(root.join("SLEEP.BMP"), fixture()).unwrap();
        let mut catalog = SleepImageCatalog::new(&root);
        let first = catalog.select_random(0);
        let second = catalog.select_random(0);
        assert_eq!(first.file_name, "SLEEP.BMP");
        assert_eq!(second.file_name, "SLEEP01.BMP");
        assert_ne!(first.file_name, second.file_name);
        assert!(!first.choice.unwrap().anti_repeat);
        assert!(second.choice.unwrap().anti_repeat);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn user_reference_sleep_image_takes_priority_over_random_assets() {
        let root = unique_temp_dir("reference-priority");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("SLEEP.BMP"), fixture()).unwrap();
        fs::write(root.join(REFERENCE_SLEEP_IMAGE_NAME), fixture()).unwrap();
        let mut catalog = SleepImageCatalog::new(&root);
        let selected = catalog.select_random(u32::MAX);
        assert_eq!(selected.file_name, REFERENCE_SLEEP_IMAGE_NAME);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn scan_reports_candidate_diagnostics_for_valid_assets() {
        let root = unique_temp_dir("diagnostics");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("SLEEP.BMP"), fixture()).unwrap();
        fs::write(root.join("README.TXT"), b"ignored").unwrap();
        let mut catalog = SleepImageCatalog::new(&root);
        let selection = catalog.select_random(0);
        assert!(!selection.fallback);
        assert_eq!(selection.valid_count, 1);
        assert_eq!(selection.raw_entries, 2);
        assert_eq!(selection.candidate_entries, 1);
        assert_eq!(selection.ignored_entries, 1);
        assert!(selection.scan_error.is_none());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn missing_directory_reports_scan_error() {
        let mut catalog = SleepImageCatalog::new(unique_temp_dir("missing-error"));
        let selection = catalog.select_random(0);
        assert!(selection.fallback);
        assert!(selection
            .scan_error
            .as_deref()
            .is_some_and(|error| error.contains("directory scan failed")));
    }

    #[test]
    fn missing_directory_uses_built_in_fallback() {
        let mut catalog = SleepImageCatalog::new(unique_temp_dir("missing"));
        let selection = catalog.select_random(0);
        assert!(selection.fallback);
        assert_eq!(selection.file_name, "built-in");
        assert_eq!(
            selection.frame,
            decode_sleep_bmp(EMBEDDED_SLEEP_IMAGE).unwrap()
        );
        assert_eq!(selection.frame, built_in_sleep_frame());
    }

    #[test]
    fn refreshed_embedded_photo_becomes_default_but_later_phone_choice_persists() {
        let root = unique_temp_dir("active-reference-photo");
        let image = fixture();

        assert!(install_sleep_image(&image, &root).unwrap());
        assert_eq!(
            fs::read(root.join(ACTIVE_SLEEP_IMAGE_FILE)).unwrap(),
            REFERENCE_SLEEP_IMAGE_NAME.as_bytes()
        );

        fs::write(root.join("SLEEP.BMP"), &image).unwrap();
        set_active_sleep_image(&root, "SLEEP.BMP").unwrap();
        assert!(!install_sleep_image(&image, &root).unwrap());
        assert_eq!(
            fs::read(root.join(ACTIVE_SLEEP_IMAGE_FILE)).unwrap(),
            b"SLEEP.BMP"
        );

        let _ = fs::remove_dir_all(root);
    }

    fn unique_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("rustmix-wave-sleep-images-{label}-{nanos}"))
    }
}
