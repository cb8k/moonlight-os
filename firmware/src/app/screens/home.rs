//! Product-facing Home dashboard for the RustMix Wave shell.

use crate::{
    app::{
        display::HomeLayout,
        menu::home_entries,
        state::AppState,
        widgets::{
            card::{draw_card, CardSpec},
            home_dashboard::{
                draw_home_dashboard_strip, draw_home_feature_card, draw_home_footer,
                draw_home_header, draw_home_shortcut, HomeDashboardStrip,
            },
        },
    },
    orientation::OrientedFrameBuffer,
    rtc::RtcDateTime,
};
use core::convert::Infallible;

pub fn render_home(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let date = home_date_label(state);
    let time = state.board.time_label(state.regional);
    let weather = state.weather.current_summary();
    let battery = home_battery_label(state);
    let wifi = format!("Wi-Fi {}", state.network.wifi_state.label());

    draw_home_header(display, state.display)?;
    draw_home_dashboard_strip(
        display,
        state.display,
        HomeDashboardStrip {
            date: &date,
            time: &time,
            weather: &weather,
            battery: &battery,
            wifi: &wifi,
        },
    )?;

    match state.display.home_layout {
        HomeLayout::Dashboard => {
            if let Some(feature) = home_entries().first().copied() {
                draw_home_feature_card(display, state.display, feature, state.home_selected == 0)?;
            }
            for (index, entry) in home_entries().iter().copied().enumerate().skip(1) {
                draw_home_shortcut(
                    display,
                    state.display,
                    entry,
                    18,
                    392 + (index as i32 - 1) * 82,
                    state.home_selected == index,
                )?;
            }
        }
        HomeLayout::List => {
            for (index, entry) in home_entries().iter().copied().enumerate() {
                draw_card(
                    display,
                    state.display,
                    CardSpec {
                        top: 276 + index as i32 * 88,
                        title: entry.label,
                        subtitle: entry.subtitle,
                        badge: entry.badge,
                        selected: state.home_selected == index,
                    },
                )?;
            }
        }
    }

    draw_home_footer(display, state.display)?;
    Ok(())
}

fn home_date_label(state: &AppState) -> String {
    state.board.rtc.map_or_else(
        || "日期不可用".into(),
        |rtc| compact_local_date(state.regional.localize_rtc(rtc)),
    )
}

fn compact_local_date(local: RtcDateTime) -> String {
    const WEEKDAYS: [&str; 7] = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];
    const MONTHS: [&str; 12] = [
        "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
    ];
    let weekday = WEEKDAYS
        .get(usize::from(local.weekday))
        .copied()
        .unwrap_or("--");
    let month = local
        .month
        .checked_sub(1)
        .and_then(|index| MONTHS.get(usize::from(index)))
        .copied()
        .unwrap_or("--");
    format!("{weekday} {month}{}日", local.day)
}

fn home_battery_label(state: &AppState) -> String {
    state
        .board
        .power
        .and_then(|snapshot| snapshot.battery_percent)
        .map_or_else(|| "电池 --".into(), |percent| format!("电池 {percent}%"))
}

#[cfg(test)]
mod tests {
    use super::compact_local_date;
    use crate::rtc::RtcDateTime;

    #[test]
    fn renders_compact_dashboard_date() {
        assert_eq!(
            compact_local_date(RtcDateTime {
                year: 2026,
                month: 6,
                day: 4,
                weekday: 4,
                hour: 8,
                minute: 13,
                second: 0,
            }),
            "周四 6月4日"
        );
    }
}
