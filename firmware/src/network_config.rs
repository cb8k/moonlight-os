//! SD-card Wi-Fi and SNTP provisioning configuration.
//!
//! Credentials are loaded at boot from removable storage. Keep parsing here so
//! firmware wiring never embeds, renders, or logs the password.
//!
//! One file may carry several networks. Blocks are separated by a blank line,
//! so the same `WIFI.TXT` can list the home router and a phone hotspot:
//!
//! ```text
//! ssid=Home
//! password=secret123
//! timezone=Asia/Shanghai
//!
//! ssid=Pixel hotspot
//! password=hotspot123
//! ```
//!
//! The first block defines the boot fallback; `timezone` and `ntp_server` are
//! read from whichever block provides them first.

use std::{collections::BTreeMap, fs, path::Path};

use anyhow::{bail, Context, Result};

/// Read-only provisioning file consumed at boot.
pub const WIFI_CONFIG_PATH: &str = "/sdcard/RUSTMIX/WIFI.TXT";
/// Default SNTP pool used when the optional key is omitted.
pub const DEFAULT_NTP_SERVER: &str = "pool.ntp.org";
/// Default timezone profile used when the optional key is omitted.
pub const DEFAULT_TIMEZONE: &str = "Asia/Shanghai";

const EMBEDDED_WIFI_CONFIG: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/wifi-config.txt"));

/// One known network.
#[derive(Clone, Eq, PartialEq)]
pub struct WifiProfile {
    pub ssid: String,
    pub password: String,
}

impl core::fmt::Debug for WifiProfile {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("WifiProfile")
            .field("ssid", &self.ssid)
            .field("password", &"<redacted>")
            .finish()
    }
}

/// Validated boot-time network configuration.
#[derive(Clone, Eq, PartialEq)]
pub struct NetworkConfig {
    /// Known networks in file order. The first entry is the fallback.
    pub profiles: Vec<WifiProfile>,
    pub timezone: String,
    pub ntp_server: String,
    /// Optional Bridge endpoint for the voice turn, e.g. http://<bridge-host>:8787
    pub bridge_url: Option<String>,
    /// Optional Bridge bearer token; never logged.
    pub bridge_token: Option<String>,
}

impl core::fmt::Debug for NetworkConfig {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("NetworkConfig")
            .field("profiles", &self.profiles)
            .field("timezone", &self.timezone)
            .field("ntp_server", &self.ntp_server)
            .finish()
    }
}

impl NetworkConfig {
    /// Load a private, build-time-provisioned fallback stored in firmware.
    pub fn embedded_default() -> Result<Self> {
        if EMBEDDED_WIFI_CONFIG.is_empty() {
            bail!("no embedded Wi-Fi configuration was supplied for this build");
        }
        let contents = core::str::from_utf8(EMBEDDED_WIFI_CONFIG)
            .context("embedded Wi-Fi configuration is not UTF-8")?;
        Self::parse(contents).context("invalid embedded Wi-Fi configuration")
    }

    /// Load and validate the read-only boot configuration.
    pub fn load_from_path(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let contents = fs::read_to_string(path)
            .with_context(|| format!("unable to read {}", path.display()))?;
        Self::parse(&contents)
            .with_context(|| format!("invalid network configuration in {}", path.display()))
    }

    /// Parse the intentionally small `key=value` provisioning format.
    pub fn parse(contents: &str) -> Result<Self> {
        let mut blocks = split_blocks(contents)?;

        let mut profiles = Vec::new();
        let mut timezone = None;
        let mut ntp_server = None;
        let mut bridge_url = None;
        let mut bridge_token = None;

        for block in blocks.drain(..) {
            let Some(ssid) = block.get("ssid") else {
                bail!("every Wi-Fi block must define ssid");
            };
            if ssid.is_empty() || ssid.len() > 32 {
                bail!("ssid must contain 1 to 32 UTF-8 bytes");
            }
            if profiles.iter().any(|profile: &WifiProfile| profile.ssid == *ssid) {
                bail!("duplicate ssid {ssid:?}; each network may appear once");
            }

            let password = block.get("password").cloned().unwrap_or_default();
            if password.len() > 63 {
                bail!("password must contain at most 63 UTF-8 bytes");
            }
            if !password.is_empty() && password.len() < 8 {
                bail!("secured Wi-Fi password must contain at least 8 UTF-8 bytes");
            }

            profiles.push(WifiProfile {
                ssid: ssid.clone(),
                password,
            });

            if timezone.is_none() {
                timezone = block.get("timezone").cloned();
            }
            if ntp_server.is_none() {
                ntp_server = block.get("ntp_server").cloned();
            }
            if bridge_url.is_none() {
                bridge_url = block.get("bridge_url").cloned();
            }
            if bridge_token.is_none() {
                bridge_token = block.get("bridge_token").cloned();
            }
        }

        if profiles.is_empty() {
            bail!("no Wi-Fi profile was configured");
        }

        let timezone = timezone.unwrap_or_else(|| DEFAULT_TIMEZONE.into());
        if !matches!(
            timezone.as_str(),
            "America/New_York" | "Asia/Shanghai" | "UTC"
        ) {
            bail!("timezone must be America/New_York, Asia/Shanghai, or UTC");
        }

        let ntp_server = ntp_server.unwrap_or_else(|| DEFAULT_NTP_SERVER.into());
        if ntp_server.is_empty()
            || ntp_server.len() > 63
            || ntp_server.chars().any(char::is_whitespace)
        {
            bail!("ntp_server must be a non-empty hostname without whitespace");
        }

        let bridge_url = bridge_url.filter(|value| {
            value.starts_with("http://") && !value.contains(char::is_whitespace)
        });
        let bridge_token = bridge_token.filter(|value| !value.is_empty());

        Ok(Self {
            profiles,
            timezone,
            ntp_server,
            bridge_url,
            bridge_token,
        })
    }

    /// Fallback profile (first block in the file).
    #[must_use]
    pub fn primary(&self) -> &WifiProfile {
        &self.profiles[0]
    }
}


impl NetworkConfig {
    /// Serialize back to the provisioning format so a phone or serial console
    /// can rewrite `WIFI.TXT` without pulling the card.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        for (index, profile) in self.profiles.iter().enumerate() {
            if index > 0 {
                out.push('\n');
            }
            out.push_str(&format!("ssid={}\n", profile.ssid));
            out.push_str(&format!("password={}\n", profile.password));
            if index == 0 {
                out.push_str(&format!("timezone={}\n", self.timezone));
                out.push_str(&format!("ntp_server={}\n", self.ntp_server));
                if let Some(url) = self.bridge_url.as_deref() {
                    out.push_str(&format!("bridge_url={url}\n"));
                }
                if let Some(token) = self.bridge_token.as_deref() {
                    out.push_str(&format!("bridge_token={token}\n"));
                }
            }
        }
        out
    }

    /// Add or replace one network, keeping the others and the time settings.
    ///
    /// Provisioning always writes the newest credentials: a repeated SSID is
    /// replaced in place so a corrected password cannot leave two entries that
    /// disagree.
    pub fn with_profile(&self, ssid: &str, password: &str) -> Result<Self> {
        let ssid = ssid.trim();
        if ssid.is_empty() || ssid.len() > 32 {
            bail!("ssid must contain 1 to 32 UTF-8 bytes");
        }
        if password.len() > 63 {
            bail!("password must contain at most 63 UTF-8 bytes");
        }
        if !password.is_empty() && password.len() < 8 {
            bail!("secured Wi-Fi password must contain at least 8 UTF-8 bytes");
        }
        let mut profiles = self.profiles.clone();
        let entry = WifiProfile {
            ssid: ssid.to_owned(),
            password: password.to_owned(),
        };
        match profiles.iter_mut().find(|profile| profile.ssid == ssid) {
            Some(existing) => *existing = entry,
            None => profiles.push(entry),
        }
        Ok(Self {
            profiles,
            timezone: self.timezone.clone(),
            ntp_server: self.ntp_server.clone(),
            bridge_url: self.bridge_url.clone(),
            bridge_token: self.bridge_token.clone(),
        })
    }

    /// Persist to the provisioning path, replacing the file atomically.
    pub fn save_to_path(&self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("create {} failed", parent.display()))?;
        }
        let temporary = path.with_extension("TMP");
        fs::write(&temporary, self.render())
            .with_context(|| format!("write {} failed", temporary.display()))?;
        fs::rename(&temporary, path)
            .with_context(|| format!("replace {} failed", path.display()))?;
        Ok(())
    }
}

fn split_blocks(contents: &str) -> Result<Vec<BTreeMap<String, String>>> {
    let mut blocks = Vec::new();
    let mut current = BTreeMap::new();

    for (line_number, raw_line) in contents.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() {
            if !current.is_empty() {
                blocks.push(core::mem::take(&mut current));
            }
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| anyhow::anyhow!("line {} must use key=value", line_number + 1))?;
        let key = key.trim();
        let value = value.trim();
        if !matches!(
            key,
            "ssid" | "password" | "timezone" | "ntp_server" | "bridge_url" | "bridge_token"
        ) {
            bail!("line {} uses unsupported key {key:?}", line_number + 1);
        }
        if current.insert(key.into(), value.into()).is_some() {
            bail!("line {} repeats key {key:?}", line_number + 1);
        }
    }
    if !current.is_empty() {
        blocks.push(current);
    }
    Ok(blocks)
}

/// Order profiles for connection attempts: strongest known network first, then
/// the remaining profiles in file order.
///
/// `seen` is the scan result as `(ssid, rssi)` pairs. An empty scan (radio still
/// starting, or scan failed) keeps the file order untouched.
#[must_use]
pub fn rank_profiles(profiles: &[WifiProfile], seen: &[(String, i32)]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..profiles.len()).collect();
    if seen.is_empty() {
        return order;
    }
    let best = profiles
        .iter()
        .enumerate()
        .filter_map(|(index, profile)| {
            seen.iter()
                .find(|(ssid, _)| *ssid == profile.ssid)
                .map(|(_, rssi)| (index, *rssi))
        })
        .max_by_key(|(_, rssi)| *rssi)
        .map(|(index, _)| index);
    if let Some(best) = best {
        order.retain(|index| *index != best);
        order.insert(0, best);
    }
    order
}

#[cfg(test)]
mod tests {
    use super::{rank_profiles, NetworkConfig, WifiProfile, DEFAULT_NTP_SERVER, DEFAULT_TIMEZONE};

    #[test]
    fn parses_minimal_configuration_with_safe_defaults() {
        let config = NetworkConfig::parse("ssid=Lab WiFi\npassword=correct-horse\n").unwrap();
        assert_eq!(config.profiles.len(), 1);
        assert_eq!(config.primary().ssid, "Lab WiFi");
        assert_eq!(config.primary().password, "correct-horse");
        assert_eq!(config.timezone, DEFAULT_TIMEZONE);
        assert_eq!(config.ntp_server, DEFAULT_NTP_SERVER);
    }

    #[test]
    fn parses_two_networks_separated_by_a_blank_line() {
        let config = NetworkConfig::parse(
            "ssid=Home\npassword=homepass1\ntimezone=Asia/Shanghai\n\nssid=Pixel hotspot\npassword=hotspot1\n",
        )
        .unwrap();
        assert_eq!(config.profiles.len(), 2);
        assert_eq!(config.profiles[1].ssid, "Pixel hotspot");
        assert_eq!(config.timezone, "Asia/Shanghai");
    }

    #[test]
    fn timezone_and_ntp_may_live_in_a_later_block() {
        let config = NetworkConfig::parse(
            "ssid=Home\npassword=homepass1\n\nssid=Phone\npassword=phonepass\ntimezone=UTC\nntp_server=time.example.org\n",
        )
        .unwrap();
        assert_eq!(config.timezone, "UTC");
        assert_eq!(config.ntp_server, "time.example.org");
    }

    #[test]
    fn rejects_duplicates_unknown_keys_and_short_passwords() {
        assert!(NetworkConfig::parse("ssid=A\npassword=aaaaaaaa\n\nssid=A\npassword=bbbbbbbb\n").is_err());
        assert!(NetworkConfig::parse("ssid=A\nextra=1\n").is_err());
        assert!(NetworkConfig::parse("ssid=A\npassword=short\n").is_err());
        assert!(NetworkConfig::parse("password=aaaaaaaa\n").is_err());
    }

    #[test]
    fn debug_output_never_leaks_password() {
        let config = NetworkConfig::parse("ssid=Lab\npassword=secret123\n").unwrap();
        let debug = format!("{config:?}");
        assert!(debug.contains("<redacted>"));
        assert!(!debug.contains("secret123"));
    }

    #[test]
    fn ranking_prefers_the_strongest_known_network() {
        let profiles = vec![
            WifiProfile {
                ssid: "Home".into(),
                password: "x".into(),
            },
            WifiProfile {
                ssid: "Phone".into(),
                password: "y".into(),
            },
        ];
        let seen = vec![("Home".to_string(), -80), ("Phone".to_string(), -40)];
        assert_eq!(rank_profiles(&profiles, &seen), vec![1, 0]);
    }

    #[test]
    fn render_round_trips_through_parse() {
        let config = NetworkConfig::parse(
            "ssid=Home\npassword=homepass1\ntimezone=UTC\nntp_server=time.example.org\n\nssid=Phone\npassword=phonepass\n",
        )
        .unwrap();
        let reparsed = NetworkConfig::parse(&config.render()).unwrap();
        assert_eq!(reparsed, config);
    }

    #[test]
    fn provisioning_replaces_a_known_network_and_appends_a_new_one() {
        let config = NetworkConfig::parse("ssid=Home\npassword=oldpass1\n").unwrap();
        let replaced = config.with_profile("Home", "newpass1").unwrap();
        assert_eq!(replaced.profiles.len(), 1);
        assert_eq!(replaced.profiles[0].password, "newpass1");
        let appended = replaced.with_profile("Phone", "phonepass").unwrap();
        assert_eq!(appended.profiles.len(), 2);
        assert_eq!(appended.profiles[1].ssid, "Phone");
        assert_eq!(appended.timezone, config.timezone);
    }

    #[test]
    fn provisioning_rejects_short_passwords_and_empty_ssids() {
        let config = NetworkConfig::parse("ssid=Home\npassword=homepass1\n").unwrap();
        assert!(config.with_profile("Home", "short").is_err());
        assert!(config.with_profile("", "homepass1").is_err());
        assert!(config.with_profile("Home", "").is_ok());
    }

    #[test]
    fn ranking_without_scan_keeps_file_order() {
        let profiles = vec![
            WifiProfile {
                ssid: "Home".into(),
                password: "x".into(),
            },
            WifiProfile {
                ssid: "Phone".into(),
                password: "y".into(),
            },
        ];
        assert_eq!(rank_profiles(&profiles, &[]), vec![0, 1]);
        assert_eq!(
            rank_profiles(&profiles, &[("Cafe".to_string(), -30)]),
            vec![0, 1]
        );
    }
}
