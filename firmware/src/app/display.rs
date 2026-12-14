//! Persistent global UI display and home-layout preferences.
//!
//! Preferences are loaded from `/sdcard/RUSTMIX/DISPLAY.TXT` at boot. The UI
//! remains usable when the SD card or file is unavailable: built-in fonts,
//! Large sizing and the Dashboard home remain safe defaults. Changes are
//! persisted best-effort by the runtime.

use std::{fs, path::Path};

use anyhow::{bail, Context, Result};

/// SD-backed global appearance preference file.
pub const DISPLAY_CONFIG_PATH: &str = "/sdcard/RUSTMIX/DISPLAY.TXT";
/// Removable font packages stay outside firmware and are read on demand.
pub const FONT_PACKS_ROOT: &str = "/sdcard/RUSTMIX/FONTS";

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum UiFontFamily {
    #[default]
    Inter,
    AtkinsonHyperlegible,
}

impl UiFontFamily {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Inter => "常规",
            Self::AtkinsonHyperlegible => "易读",
        }
    }

    #[must_use]
    pub const fn compact_label(self) -> &'static str {
        match self {
            Self::Inter => "常规",
            Self::AtkinsonHyperlegible => "易读",
        }
    }

    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::Inter => "inter",
            Self::AtkinsonHyperlegible => "atkinson-hyperlegible",
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Inter => Self::AtkinsonHyperlegible,
            Self::AtkinsonHyperlegible => Self::Inter,
        }
    }

    fn parse(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "inter" => Ok(Self::Inter),
            "atkinson-hyperlegible" | "atkinson_hyperlegible" | "atkinson" => {
                Ok(Self::AtkinsonHyperlegible)
            }
            // Older builds used this marker to enable a single custom CJK
            // pack. Keep accepting it, but select CJK packs independently.
            "custom" | "sd-card" => Ok(Self::Inter),
            other => bail!("unsupported font_family value {other:?}"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum UiFontSize {
    Small,
    #[default]
    Medium,
    Large,
    ExtraLarge,
}

impl UiFontSize {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Small => "小",
            Self::Medium => "中",
            Self::Large => "大",
            Self::ExtraLarge => "特大",
        }
    }

    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
            Self::ExtraLarge => "extra-large",
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Small | Self::Medium => Self::Large,
            Self::Large => Self::ExtraLarge,
            Self::ExtraLarge => Self::Medium,
        }
    }

    fn parse(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "compact" | "standard" | "small" => Ok(Self::Medium),
            "medium" => Ok(Self::Medium),
            "large" => Ok(Self::Large),
            "extra-large" | "extra_large" | "xlarge" | "huge" => Ok(Self::ExtraLarge),
            other => bail!("unsupported font_size value {other:?}"),
        }
    }
}

/// Selectable home presentation, also configurable from the SD card file.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum HomeLayout {
    /// Moonlight dashboard with a voice and productivity feature card.
    #[default]
    Dashboard,
    /// Compact vertical menu retained for users who prefer a plain list.
    List,
}

impl HomeLayout {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dashboard => "月见看板",
            Self::List => "功能列表",
        }
    }

    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::Dashboard => "dashboard",
            Self::List => "list",
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Dashboard => Self::List,
            Self::List => Self::Dashboard,
        }
    }

    fn parse(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "dashboard" | "cards" => Ok(Self::Dashboard),
            "list" => Ok(Self::List),
            other => bail!("unsupported home_layout value {other:?}"),
        }
    }
}

/// Monochrome page palette, including the full-screen background polarity.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum UiTheme {
    /// White paper with black text and dividers.
    #[default]
    Paper,
    /// Black paper with all foreground pixels reversed to white.
    Inverted,
}

impl UiTheme {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Paper => "纸白",
            Self::Inverted => "反白",
        }
    }

    #[must_use]
    pub const fn marker(self) -> &'static str {
        match self {
            Self::Paper => "paper",
            Self::Inverted => "inverted",
        }
    }

    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Paper => Self::Inverted,
            Self::Inverted => Self::Paper,
        }
    }

    #[must_use]
    pub const fn inverts_pixels(self) -> bool {
        matches!(self, Self::Inverted)
    }

    fn parse(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "paper" | "light" => Ok(Self::Paper),
            "inverted" | "ink" | "dark" => Ok(Self::Inverted),
            other => bail!("unsupported theme value {other:?}"),
        }
    }
}

/// Safe ASCII package name used under `/sdcard/RUSTMIX/FONTS/`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UiFontPackName {
    bytes: [u8; 24],
    len: u8,
}

impl UiFontPackName {
    pub const BUILTIN_ID: &'static str = "builtin";

    const EMPTY: Self = Self {
        bytes: [0; 24],
        len: 0,
    };

    pub(crate) fn parse(value: &str) -> Result<Self> {
        let value = value.trim();
        if value.eq_ignore_ascii_case(Self::BUILTIN_ID)
            || value.eq_ignore_ascii_case("noto-sans-sc")
        {
            return Ok(Self::builtin());
        }
        if value.is_empty() || value.len() > 24 {
            bail!("font_pack must contain 1 to 24 ASCII characters");
        }
        if !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            bail!("font_pack may contain only ASCII letters, digits, '-' and '_'");
        }

        let mut name = Self::EMPTY;
        name.bytes[..value.len()].copy_from_slice(value.as_bytes());
        name.len = value.len() as u8;
        Ok(name)
    }

    #[must_use]
    pub const fn builtin() -> Self {
        let mut name = Self::EMPTY;
        name.bytes[0] = b'b';
        name.bytes[1] = b'u';
        name.bytes[2] = b'i';
        name.bytes[3] = b'l';
        name.bytes[4] = b't';
        name.bytes[5] = b'i';
        name.bytes[6] = b'n';
        name.len = 7;
        name
    }

    #[must_use]
    pub const fn is_builtin(self) -> bool {
        self.len == 7
            && self.bytes[0] == b'b'
            && self.bytes[1] == b'u'
            && self.bytes[2] == b'i'
            && self.bytes[3] == b'l'
            && self.bytes[4] == b't'
            && self.bytes[5] == b'i'
            && self.bytes[6] == b'n'
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..usize::from(self.len)]).unwrap_or("noto-sans-sc")
    }
}

/// One validated CJK font package available on the SD card.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UiFontPackChoice {
    pub id: UiFontPackName,
    pub label: String,
}

impl UiFontPackChoice {
    #[must_use]
    pub fn builtin() -> Self {
        Self {
            id: UiFontPackName::builtin(),
            label: "内置 Noto Sans SC".into(),
        }
    }
}

impl Default for UiFontPackName {
    fn default() -> Self {
        Self::builtin()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DisplayPreferences {
    pub theme: UiTheme,
    pub font_family: UiFontFamily,
    pub font_size: UiFontSize,
    pub home_layout: HomeLayout,
    pub font_pack: UiFontPackName,
}

impl Default for DisplayPreferences {
    fn default() -> Self {
        Self {
            theme: UiTheme::default(),
            font_family: UiFontFamily::default(),
            font_size: UiFontSize::Large,
            home_layout: HomeLayout::default(),
            font_pack: UiFontPackName::builtin(),
        }
    }
}

impl DisplayPreferences {
    pub fn cycle_font_family(&mut self) {
        self.font_family = self.font_family.next();
    }

    pub fn cycle_font_pack(&mut self, choices: &[UiFontPackChoice]) {
        if choices.is_empty() {
            self.font_pack = UiFontPackName::builtin();
            return;
        }
        let next = choices
            .iter()
            .position(|choice| choice.id == self.font_pack)
            .map_or(0, |index| (index + 1) % choices.len());
        self.font_pack = choices[next].id;
    }

    pub fn cycle_font_size(&mut self) {
        self.font_size = self.font_size.next();
    }

    pub fn cycle_home_layout(&mut self) {
        self.home_layout = self.home_layout.next();
    }

    #[must_use]
    pub fn font_family_label(&self) -> &str {
        self.font_family.label()
    }

    #[must_use]
    pub fn font_pack_label<'a>(&self, choices: &'a [UiFontPackChoice]) -> &'a str {
        choices
            .iter()
            .find(|choice| choice.id == self.font_pack)
            .map_or("字体包缺失，使用内置", |choice| {
                choice.label.as_str()
            })
    }

    pub fn load_from_path(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let text = fs::read_to_string(path)
            .with_context(|| format!("read display config {}", path.display()))?;
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Self> {
        let mut preferences = Self::default();
        let mut saw_theme = false;
        let mut saw_family = false;
        let mut saw_size = false;
        let mut saw_home_layout = false;
        let mut saw_font_pack = false;
        for (line_number, raw_line) in text.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (key, value) = line
                .split_once('=')
                .ok_or_else(|| anyhow::anyhow!("line {} must contain '='", line_number + 1))?;
            match key.trim() {
                "theme" => {
                    if saw_theme {
                        bail!("duplicate theme entry");
                    }
                    preferences.theme = UiTheme::parse(value)?;
                    saw_theme = true;
                }
                "font_family" => {
                    if saw_family {
                        bail!("duplicate font_family entry");
                    }
                    preferences.font_family = UiFontFamily::parse(value)?;
                    saw_family = true;
                }
                "font_size" => {
                    if saw_size {
                        bail!("duplicate font_size entry");
                    }
                    preferences.font_size = UiFontSize::parse(value)?;
                    saw_size = true;
                }
                "home_layout" => {
                    if saw_home_layout {
                        bail!("duplicate home_layout entry");
                    }
                    preferences.home_layout = HomeLayout::parse(value)?;
                    saw_home_layout = true;
                }
                "font_pack" => {
                    if saw_font_pack {
                        bail!("duplicate font_pack entry");
                    }
                    preferences.font_pack = UiFontPackName::parse(value)?;
                    saw_font_pack = true;
                }
                other => bail!("unsupported display config key {other:?}"),
            }
        }
        Ok(preferences)
    }

    pub fn save_to_path(self, path: impl AsRef<Path>) -> Result<()> {
        let path = path.as_ref();
        fs::write(path, self.serialized())
            .with_context(|| format!("write display config {}", path.display()))
    }

    #[must_use]
    pub fn serialized(self) -> String {
        format!(
            "# Moonlight OS appearance\ntheme={}\nfont_family={}\nfont_pack={}\nfont_size={}\nhome_layout={}\n",
            self.theme.marker(),
            self.font_family.marker(),
            self.font_pack.as_str(),
            self.font_size.marker(),
            self.home_layout.marker()
        )
    }

    #[must_use]
    pub const fn persistence_label(self) -> &'static str {
        "TF 卡配置"
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    use super::{
        DisplayPreferences, HomeLayout, UiFontFamily, UiFontPackName, UiFontSize, UiTheme,
    };

    #[test]
    fn defaults_to_paper_inter_large() {
        let preferences = DisplayPreferences::default();
        assert_eq!(preferences.theme, UiTheme::Paper);
        assert_eq!(preferences.font_family, UiFontFamily::Inter);
        assert_eq!(preferences.font_size, UiFontSize::Large);
        assert_eq!(preferences.home_layout, HomeLayout::Dashboard);
        assert_eq!(preferences.font_pack.as_str(), UiFontPackName::BUILTIN_ID);
        assert_eq!(preferences.persistence_label(), "TF 卡配置");
    }

    #[test]
    fn parses_and_serializes_supported_preferences() {
        let parsed = DisplayPreferences::parse(
            "theme=inverted\nfont_family=custom\nfont_pack=arphic-shuyuan\nfont_size=large\nhome_layout=list\n",
        )
        .unwrap();
        assert_eq!(parsed.font_family, UiFontFamily::Inter);
        assert_eq!(parsed.theme, UiTheme::Inverted);
        assert_eq!(parsed.font_pack.as_str(), "arphic-shuyuan");
        assert_eq!(parsed.font_size, UiFontSize::Large);
        assert_eq!(parsed.home_layout, HomeLayout::List);
        assert!(parsed.serialized().contains("font_family=inter"));
        assert!(parsed.serialized().contains("theme=inverted"));
        assert!(parsed.serialized().contains("font_pack=arphic-shuyuan"));
        assert!(parsed.serialized().contains("font_size=large"));
        assert!(parsed.serialized().contains("home_layout=list"));
    }

    #[test]
    fn cycles_through_large_extra_large_and_medium_and_reads_legacy_sizes() {
        let mut preferences = DisplayPreferences::default();
        assert_eq!(preferences.font_size, UiFontSize::Large);
        preferences.cycle_font_size();
        assert_eq!(preferences.font_size, UiFontSize::ExtraLarge);
        preferences.cycle_font_size();
        assert_eq!(preferences.font_size, UiFontSize::Medium);
        preferences.cycle_font_size();
        assert_eq!(preferences.font_size, UiFontSize::Large);

        preferences.cycle_home_layout();
        assert_eq!(preferences.home_layout, HomeLayout::List);

        preferences.cycle_font_family();
        assert_eq!(preferences.font_family, UiFontFamily::AtkinsonHyperlegible);
        preferences.cycle_font_family();
        assert_eq!(preferences.font_family, UiFontFamily::Inter);

        assert_eq!(
            DisplayPreferences::parse("font_size=standard\n")
                .unwrap()
                .font_size,
            UiFontSize::Medium
        );
        assert_eq!(
            DisplayPreferences::parse("font_size=medium\n")
                .unwrap()
                .font_size,
            UiFontSize::Medium
        );
    }

    #[test]
    fn saves_and_loads_display_file() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("rustmix-display-{nanos}.txt"));
        let preferences = DisplayPreferences {
            theme: UiTheme::Paper,
            font_family: UiFontFamily::Inter,
            font_size: UiFontSize::Large,
            home_layout: HomeLayout::List,
            font_pack: UiFontPackName::parse("custom-serif").unwrap(),
        };
        preferences.save_to_path(&path).unwrap();
        assert_eq!(
            DisplayPreferences::load_from_path(&path).unwrap(),
            preferences
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn legacy_compact_setting_falls_back_to_medium() {
        assert_eq!(
            DisplayPreferences::parse("font_size=compact\n")
                .unwrap()
                .font_size,
            UiFontSize::Medium
        );
    }

    #[test]
    fn legacy_custom_family_keeps_the_selected_cjk_pack() {
        let parsed = DisplayPreferences::parse("font_family=custom\nfont_pack=shuyuan\n").unwrap();
        assert_eq!(parsed.font_family, UiFontFamily::Inter);
        assert_eq!(parsed.font_pack.as_str(), "shuyuan");
        assert!(parsed.serialized().contains("font_family=inter"));
        assert!(parsed.serialized().contains("font_pack=shuyuan"));
    }

    #[test]
    fn font_pack_selection_cycles_through_available_packs() {
        let choices = [
            super::UiFontPackChoice::builtin(),
            super::UiFontPackChoice {
                id: UiFontPackName::parse("NTSERIF").unwrap(),
                label: "Noto Serif SC".into(),
            },
        ];
        let mut preferences = DisplayPreferences::default();
        assert_eq!(preferences.font_pack_label(&choices), "内置 Noto Sans SC");
        preferences.cycle_font_pack(&choices);
        assert_eq!(preferences.font_pack.as_str(), "NTSERIF");
        assert_eq!(preferences.font_pack_label(&choices), "Noto Serif SC");
        preferences.cycle_font_pack(&choices);
        assert!(preferences.font_pack.is_builtin());
    }

    #[test]
    fn rejects_unknown_keys_and_values() {
        assert!(DisplayPreferences::parse("font_family=comic-sans\n").is_err());
        assert_eq!(
            DisplayPreferences::parse("font_size=huge\n")
                .unwrap()
                .font_size,
            UiFontSize::ExtraLarge
        );
        assert!(DisplayPreferences::parse("other=value\n").is_err());
    }
}
