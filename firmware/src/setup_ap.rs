//! Phone-based Wi-Fi provisioning over a temporary access point.
//!
//! When no configured network is reachable the device stops guessing and asks:
//! it raises `Moonlight-XXXX`, serves one small page and lets the phone do the
//! typing. Credentials are written back to the SD provisioning file, then the
//! device restarts into station mode.

use anyhow::{Context, Result};
use embedded_svc::io::Write as _;
use esp_idf_svc::{
    http::server::{Configuration as HttpConfiguration, EspHttpServer},
    wifi::{AccessPointConfiguration, AuthMethod, BlockingWifi, Configuration, EspWifi},
};
use log::{info, warn};
use std::{thread, time::Duration};

use crate::network_config::{NetworkConfig, WIFI_CONFIG_PATH};

/// Address the phone must open while joined to the setup network.
pub const SETUP_AP_IP: &str = "192.168.4.1";

/// What the user needs to type/join, mirrored into the device log.
#[derive(Clone, Debug)]
pub struct SetupApInfo {
    pub ssid: String,
    pub password: String,
    pub url: String,
}

/// Raise the setup access point and start serving the provisioning page.
///
/// `visible` is the SSID list from the last scan so the page can offer a picker.
/// The HTTP server is intentionally forgotten: this mode always ends in a
/// restart, and keeping the handle alive would mean threading it through the
/// runtime just to drop it seconds later.
pub fn start(
    wifi: &mut BlockingWifi<EspWifi<'static>>,
    visible: &[String],
) -> Result<SetupApInfo> {
    let ssid = access_point_name();
    let password = random_password();
    wifi.set_configuration(&Configuration::AccessPoint(AccessPointConfiguration {
        ssid: ssid.as_str().try_into().context("setup SSID too long")?,
        password: password.as_str().try_into().context("setup password too long")?,
        auth_method: AuthMethod::WPA2Personal,
        max_connections: 4,
        ..Default::default()
    }))?;
    wifi.start()?;

    let url = format!("http://{SETUP_AP_IP}");
    let page = build_page(&ssid, &password, visible);
    let mut server = EspHttpServer::new(&HttpConfiguration {
        http_port: 80,
        stack_size: 16 * 1024,
        max_uri_handlers: 3,
        max_open_sockets: 4,
        ..Default::default()
    })?;

    let page_owned = page.clone();
    server.fn_handler("/", esp_idf_svc::http::Method::Get, move |request| {
        request
            .into_ok_response()?
            .write_all(page_owned.as_bytes())?;
        Ok::<(), anyhow::Error>(())
    })?;

    server.fn_handler("/api/wifi", esp_idf_svc::http::Method::Post, move |mut request| {
        let mut buffer = [0u8; 512];
        let read = request.read(&mut buffer).unwrap_or(0);
        let body = String::from_utf8_lossy(&buffer[..read]).to_string();
        let (ssid, password) = parse_form(&body).unwrap_or_default();
        let saved = save_credentials(&ssid, &password);
        let accepted = saved.is_ok();
        let reply = match saved {
            Ok(()) => "已保存，设备正在重启并连接…".to_string(),
            Err(error) => format!("保存失败：{error}"),
        };
        request.into_ok_response()?.write_all(result_page(&reply).as_bytes())?;
        if accepted {
            thread::spawn(|| {
                thread::sleep(Duration::from_millis(1200));
                unsafe { esp_idf_svc::sys::esp_restart() };
            });
        }
        Ok::<(), anyhow::Error>(())
    })?;

    core::mem::forget(server);
    let info = SetupApInfo {
        ssid: ssid.clone(),
        password: password.clone(),
        url,
    };
    info!(
        "rustmix-wave=setup-ap status=ready ssid={} password={} url={}",
        info.ssid, info.password, info.url
    );
    Ok(info)
}

fn save_credentials(ssid: &str, password: &str) -> Result<()> {
    let base = NetworkConfig::load_from_path(WIFI_CONFIG_PATH)
        .or_else(|_| NetworkConfig::embedded_default())?;
    let updated = base.with_profile(ssid, password)?;
    updated.save_to_path(WIFI_CONFIG_PATH)?;
    warn!(
        "rustmix-wave=setup-ap status=saved ssid={} profiles={} path={}",
        ssid,
        updated.profiles.len(),
        WIFI_CONFIG_PATH
    );
    Ok(())
}

fn access_point_name() -> String {
    // A per-boot suffix is enough to tell two nearby devices apart, and the
    // name is printed to the serial log for the person doing the setup.
    let id = unsafe { esp_idf_svc::sys::esp_random() };
    format!("Moonlight-{:04X}", (id & 0xFFFF) as u16)
}

fn random_password() -> String {
    const ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
    let mut out = String::with_capacity(8);
    for _ in 0..8 {
        let value = unsafe { esp_idf_svc::sys::esp_random() } as usize;
        out.push(ALPHABET[value % ALPHABET.len()] as char);
    }
    out
}

fn parse_form(body: &str) -> Option<(String, String)> {
    let mut ssid = None;
    let mut password = None;
    for pair in body.split('&') {
        let (key, value) = pair.split_once('=')?;
        let decoded = percent_decode(value);
        match key {
            "ssid" => ssid = Some(decoded),
            "password" => password = Some(decoded),
            _ => {}
        }
    }
    Some((ssid?, password.unwrap_or_default()))
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).ok();
                match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    Some(byte) => {
                        out.push(byte);
                        index += 3;
                    }
                    None => {
                        out.push(bytes[index]);
                        index += 1;
                    }
                }
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn build_page(ssid: &str, password: &str, visible: &[String]) -> String {
    let mut options = String::new();
    for candidate in visible.iter().filter(|name| !name.is_empty()) {
        options.push_str(&format!(
            "<option value=\"{}\">{}</option>",
            escape(candidate),
            escape(candidate)
        ));
    }
    format!(
        r#"<!doctype html><html lang="zh-CN"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>月见 · 配网</title>
<style>body{{font-family:-apple-system,sans-serif;margin:0;padding:24px;background:#f2f4ef;color:#1c211c}}
h1{{font-size:20px;margin:0 0 4px}}p{{color:#5a635a;font-size:14px}}
label{{display:block;margin:16px 0 6px;font-size:14px}}
select,input{{width:100%;padding:12px;font-size:16px;border:1px solid #c9cec4;border-radius:8px;background:#fff}}
button{{width:100%;margin-top:20px;padding:14px;font-size:16px;border:0;border-radius:8px;background:#1c211c;color:#fff}}
code{{background:#e6e9e2;padding:2px 6px;border-radius:4px}}</style></head><body>
<h1>月见配网</h1>
<p>当前热点 <code>{ap}</code>，密码 <code>{pass}</code>。选一个 2.4 GHz 的 Wi-Fi 并输入密码。</p>
<form method="post" action="/api/wifi">
<label>Wi-Fi 名称</label>
<input name="ssid" list="known" required value="">
<datalist id="known">{options}</datalist>
<label>密码</label>
<input name="password" type="password" autocomplete="off">
<button type="submit">保存并连接</button>
</form>
<p style="margin-top:16px;font-size:12px">只支持 2.4 GHz。保存后设备会重启。</p>
</body></html>"#,
        ap = escape(ssid),
        pass = escape(password),
        options = options
    )
}

fn result_page(message: &str) -> String {
    format!(
        r#"<!doctype html><html lang="zh-CN"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>月见 · 配网</title>
<style>body{{font-family:-apple-system,sans-serif;padding:32px;background:#f2f4ef;color:#1c211c}}</style>
</head><body><h1>{}</h1></body></html>"#,
        escape(message)
    )
}
