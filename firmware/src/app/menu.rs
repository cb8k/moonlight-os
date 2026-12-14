//! Data-driven category menu definitions for the main product shell.
//!
//! Category rows contain applications only. Hierarchical navigation uses the
//! dedicated GPIO0 BOOT-button short press instead of synthetic Back rows.

use super::router::ScreenRoute;

pub const MAIN_CATEGORY_COUNT: usize = 5;
pub const CATEGORY_COUNT: usize = 4;
pub const CATEGORY_PAGE_SIZE: usize = 6;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MenuEntry {
    pub label: &'static str,
    pub subtitle: &'static str,
    pub badge: &'static str,
    pub route: ScreenRoute,
}

const HOME_ENTRIES: [MenuEntry; MAIN_CATEGORY_COUNT] = [
    MenuEntry {
        label: "语音与效率",
        subtitle: "录音笔记、日历与逐字稿",
        badge: "优先",
        route: ScreenRoute::Productivity,
    },
    MenuEntry {
        label: "音乐播放器",
        subtitle: "播放 TF 卡 PCM WAV",
        badge: "WAV",
        route: ScreenRoute::Music,
    },
    MenuEntry {
        label: "阅读与书库",
        subtitle: "TXT、EPUB 与阅读进度",
        badge: "3",
        route: ScreenRoute::Reader,
    },
    MenuEntry {
        label: "工具",
        subtitle: "文件、词典与单位换算",
        badge: "3",
        route: ScreenRoute::Tools,
    },
    MenuEntry {
        label: "设置",
        subtitle: "设备、显示与网络",
        badge: "9",
        route: ScreenRoute::Settings,
    },
];

const READER_ENTRIES: [MenuEntry; 3] = [
    MenuEntry {
        label: "继续阅读",
        subtitle: "恢复上次阅读进度",
        badge: "就绪",
        route: ScreenRoute::ContinueReading,
    },
    MenuEntry {
        label: "书库",
        subtitle: "TXT 与 EPUB 书籍",
        badge: "就绪",
        route: ScreenRoute::Library,
    },
    MenuEntry {
        label: "书签",
        subtitle: "已保存的阅读位置",
        badge: "就绪",
        route: ScreenRoute::Bookmarks,
    },
];

const PRODUCTIVITY_ENTRIES: [MenuEntry; 2] = [
    MenuEntry {
        label: "录音笔记",
        subtitle: "录制 WAV 到 TF 卡",
        badge: "就绪",
        route: ScreenRoute::VoiceNotes,
    },
    MenuEntry {
        label: "日历",
        subtitle: "月历与日程",
        badge: "就绪",
        route: ScreenRoute::Calendar,
    },
];

const TOOLS_ENTRIES: [MenuEntry; 4] = [
    MenuEntry {
        label: "文件管理",
        subtitle: "浏览 TF 卡文件",
        badge: "就绪",
        route: ScreenRoute::Files,
    },
    MenuEntry {
        label: "离线词典",
        subtitle: "查找词条",
        badge: "就绪",
        route: ScreenRoute::Dictionary,
    },
    MenuEntry {
        label: "单位换算",
        subtitle: "常用单位换算",
        badge: "就绪",
        route: ScreenRoute::UnitConverter,
    },
    MenuEntry {
        label: "扩展应用",
        subtitle: "从 TF 卡加载受限应用",
        badge: "就绪",
        route: ScreenRoute::LuaApps,
    },
];

const SETTINGS_ENTRIES: [MenuEntry; 9] = [
    MenuEntry {
        label: "闹钟",
        subtitle: "RTC 定时提醒",
        badge: "就绪",
        route: ScreenRoute::Alarms,
    },
    MenuEntry {
        label: "音频",
        subtitle: "ES8311 播放",
        badge: "就绪",
        route: ScreenRoute::Audio,
    },
    MenuEntry {
        label: "时钟",
        subtitle: "本地时间与时区",
        badge: "就绪",
        route: ScreenRoute::Clock,
    },
    MenuEntry {
        label: "外观与主题",
        subtitle: "字体包、字号与首页样式",
        badge: "主题",
        route: ScreenRoute::Display,
    },
    MenuEntry {
        label: "设备信息",
        subtitle: "固件与硬件信息",
        badge: "就绪",
        route: ScreenRoute::DeviceInfo,
    },
    MenuEntry {
        label: "环境",
        subtitle: "温度与湿度",
        badge: "就绪",
        route: ScreenRoute::Environment,
    },
    MenuEntry {
        label: "运动",
        subtitle: "QMI8658 传感器",
        badge: "就绪",
        route: ScreenRoute::Motion,
    },
    MenuEntry {
        label: "网络",
        subtitle: "Wi-Fi 与时间同步",
        badge: "就绪",
        route: ScreenRoute::Network,
    },
    MenuEntry {
        label: "天气",
        subtitle: "天气预报",
        badge: "就绪",
        route: ScreenRoute::Weather,
    },
];

#[must_use]
pub const fn home_entries() -> &'static [MenuEntry] {
    &HOME_ENTRIES
}

#[must_use]
pub const fn category_entries(route: ScreenRoute) -> &'static [MenuEntry] {
    match route {
        ScreenRoute::Reader => &READER_ENTRIES,
        ScreenRoute::Productivity => &PRODUCTIVITY_ENTRIES,
        ScreenRoute::Tools => &TOOLS_ENTRIES,
        ScreenRoute::Settings => &SETTINGS_ENTRIES,
        _ => &[],
    }
}

#[must_use]
pub const fn category_index(route: ScreenRoute) -> Option<usize> {
    match route {
        ScreenRoute::Reader => Some(0),
        ScreenRoute::Productivity => Some(1),
        ScreenRoute::Tools => Some(2),
        ScreenRoute::Settings => Some(3),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{category_entries, home_entries, MAIN_CATEGORY_COUNT};
    use crate::app::router::ScreenRoute;

    #[test]
    fn exposes_requested_main_category_counts_without_synthetic_back_rows() {
        assert_eq!(home_entries().len(), MAIN_CATEGORY_COUNT);
        assert_eq!(category_entries(ScreenRoute::Reader).len(), 3);
        assert_eq!(category_entries(ScreenRoute::Productivity).len(), 2);
        assert_eq!(category_entries(ScreenRoute::Games).len(), 0);
        assert_eq!(category_entries(ScreenRoute::Tools).len(), 4);
        assert_eq!(category_entries(ScreenRoute::Settings).len(), 9);
        for route in [
            ScreenRoute::Reader,
            ScreenRoute::Productivity,
            ScreenRoute::Tools,
            ScreenRoute::Settings,
        ] {
            assert!(category_entries(route)
                .iter()
                .all(|entry| entry.route != ScreenRoute::Home));
        }
    }

    #[test]
    fn reader_contains_ready_txt_library() {
        let reader = category_entries(ScreenRoute::Reader);
        for route in [
            ScreenRoute::ContinueReading,
            ScreenRoute::Library,
            ScreenRoute::Bookmarks,
        ] {
            let entry = reader
                .iter()
                .find(|entry| entry.route == route)
                .expect("Reader entry");
            assert_eq!(entry.badge, "就绪");
        }
    }

    #[test]
    fn tools_contains_ready_dictionary() {
        let tools = category_entries(ScreenRoute::Tools);
        let dictionary = tools
            .iter()
            .find(|entry| entry.route == ScreenRoute::Dictionary)
            .expect("Dictionary entry");
        assert_eq!(dictionary.badge, "就绪");
    }

    #[test]
    fn tools_contains_ready_unit_converter() {
        let tools = category_entries(ScreenRoute::Tools);
        let converter = tools
            .iter()
            .find(|entry| entry.route == ScreenRoute::UnitConverter)
            .expect("Unit Converter entry");
        assert_eq!(converter.badge, "就绪");
    }

    #[test]
    fn tools_contains_ready_sd_lua_catalog() {
        let tools = category_entries(ScreenRoute::Tools);
        let catalog = tools
            .iter()
            .find(|entry| entry.route == ScreenRoute::LuaApps)
            .expect("SD Lua Apps entry");
        assert_eq!(catalog.badge, "就绪");
    }

    #[test]
    fn settings_contains_display_before_existing_diagnostics() {
        let settings = category_entries(ScreenRoute::Settings);
        assert!(settings
            .iter()
            .any(|entry| entry.route == ScreenRoute::Display));
        assert!(settings
            .iter()
            .any(|entry| entry.route == ScreenRoute::Weather));
    }

    #[test]
    fn main_categories_use_chinese_labels_and_descriptions() {
        let home = home_entries();
        assert_eq!(home[0].label, "语音与效率");
        assert_eq!(home[0].subtitle, "录音笔记、日历与逐字稿");
        assert_eq!(home[1].label, "音乐播放器");
        assert_eq!(home[4].label, "设置");
    }
}
