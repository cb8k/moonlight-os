//! RTC-backed Clock overview and readable details pages.

use core::convert::Infallible;

use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{Drawable, Point, Primitive, Size},
    primitives::{PrimitiveStyle, Rectangle},
};

use crate::{
    app::{
        state::AppState,
        typography::{Text, UiTextStyle},
        widgets::{
            footer::draw_footer,
            header::draw_header,
            rows::{draw_action_button, draw_key_value},
            status_row::{draw_status_row, StatusRow},
        },
    },
    orientation::OrientedFrameBuffer,
};

/// Draw the user-facing RTC overview.
pub fn render_clock(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let large = state.display.large_style();
    let outline = PrimitiveStyle::with_stroke(BinaryColor::On, 2);
    let time = state.board.time_label(state.regional);
    let date_time = state.board.date_time_label(state.regional);
    let battery = state.board.battery_label();
    let temperature = state.board.temperature_label();
    let humidity = state.board.humidity_label();

    draw_header(display, state.display, "时钟", "RTC 与主板状态")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: &time,
            middle: &battery,
            right: "实时",
        },
    )?;

    Rectangle::new(Point::new(22, 146), Size::new(436, 150))
        .into_styled(outline)
        .draw(display)?;
    Text::new("RTC 当前时间", Point::new(42, 180), heading).draw(display)?;
    Text::new(&time, Point::new(42, 238), large).draw(display)?;
    // The date line must clear the large strike at every font profile.
    let date_y = 238 + i32::from(body.glyph_height());
    Text::new(&date_time, Point::new(42, date_y), body).draw(display)?;

    Text::new("板载状态", Point::new(22, 356), heading).draw(display)?;
    line(display, 404, "温度", &temperature, body)?;
    line(display, 442, "湿度", &humidity, body)?;
    line(
        display,
        480,
        "电池",
        battery.strip_prefix("电池 ").unwrap_or(&battery),
        body,
    )?;

    if let Some(power) = state.board.power {
        let usb = if power.vbus_present {
            "已连接"
        } else {
            "未检测到"
        };
        let charge = if power.charging {
            "充电中"
        } else {
            "未充电"
        };
        line(display, 518, "USB", usb, body)?;
        line(display, 556, "充电状态", charge, body)?;
    }

    draw_action(display, 642, "RTC 详情", body)?;
    draw_footer(display, state.display, "中键查看详情  短按BOOT返回")?;
    Ok(())
}

/// Draw timezone, storage-basis and power details without crowding the overview.
pub fn render_clock_details(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let timezone = state.regional.timezone_label_for_rtc(state.board.rtc);
    let rtc_storage = state.regional.rtc_storage_label();
    let rtc_health = if state.board.rtc_clock_integrity_was_lost {
        "启动时已清除"
    } else {
        "清除"
    };
    let battery_voltage = state.board.power.map_or_else(
        || "不可用".into(),
        |power| {
            power
                .battery_voltage_mv
                .map_or_else(|| "不可用".into(), |mv| format!("{mv} mV"))
        },
    );

    draw_header(display, state.display, "RTC 详情", "时钟配置")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: &state.board.time_label(state.regional),
            middle: "RTC 时钟",
            right: "详情",
        },
    )?;

    Text::new("时间基准", Point::new(22, 164), heading).draw(display)?;
    line(display, 210, "显示时区", &timezone, body)?;
    line(display, 250, "RTC 存储时区", &rtc_storage, body)?;
    line(display, 290, "完整性", rtc_health, body)?;

    Text::new("电源", Point::new(22, 364), heading).draw(display)?;
    line(display, 410, "电池电压", &battery_voltage, body)?;
    if let Some(power) = state.board.power {
        line(
            display,
            450,
            "USB 输入电压",
            if power.vbus_present {
                "已连接"
            } else {
                "未检测到"
            },
            body,
        )?;
        line(
            display,
            490,
            "充电状态",
            if power.charging {
                "充电中"
            } else {
                "未充电"
            },
            body,
        )?;
    }

    Text::new("刷新策略", Point::new(22, 568), heading).draw(display)?;
    line(display, 614, "实时刷新", "30 秒", body)?;
    line(display, 654, "闲置休眠", "60 秒", body)?;
    draw_footer(display, state.display, "短按BOOT返回")?;
    Ok(())
}

fn line(
    display: &mut OrientedFrameBuffer<'_>,
    y: i32,
    label: &str,
    value: &str,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    draw_key_value(display, y, label, value, style)
}

fn draw_action(
    display: &mut OrientedFrameBuffer<'_>,
    top: i32,
    label: &str,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    draw_action_button(display, top, 52, label, true, style)
}

#[cfg(test)]
mod tests {
    use super::{render_clock, render_clock_details};
    use crate::{app::AppState, framebuffer::FrameBuffer, orientation::OrientedFrameBuffer};

    #[test]
    fn clock_overview_and_details_render_without_optional_services() {
        let mut frame = FrameBuffer::new_white();
        let mut display = OrientedFrameBuffer::new(&mut frame, Default::default());
        let state = AppState::default();
        render_clock(&mut display, &state).unwrap();
        render_clock_details(&mut display, &state).unwrap();
    }
}
