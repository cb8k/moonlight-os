//! SHTC3-backed environment overview and readable sensor details.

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

/// Draw temperature and humidity from the onboard SHTC3.
pub fn render_environment(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let large = state.display.large_style();
    let outline = PrimitiveStyle::with_stroke(BinaryColor::On, 2);
    let temperature = state.board.temperature_label();
    let humidity = state.board.humidity_label();
    let battery = state.board.battery_label();

    draw_header(display, state.display, "环境", "温度与湿度")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: &temperature,
            middle: &humidity,
            right: &battery,
        },
    )?;

    Rectangle::new(Point::new(22, 156), Size::new(436, 160))
        .into_styled(outline)
        .draw(display)?;
    Text::new("温度", Point::new(42, 198), heading).draw(display)?;
    Text::new(&temperature, Point::new(42, 270), large).draw(display)?;

    Rectangle::new(Point::new(22, 352), Size::new(436, 160))
        .into_styled(outline)
        .draw(display)?;
    Text::new("相对湿度", Point::new(42, 394), heading).draw(display)?;
    Text::new(&humidity, Point::new(42, 466), large).draw(display)?;

    draw_action(display, 640, "传感器详情", body)?;
    draw_footer(display, state.display, "中键查看详情  短按BOOT返回")?;
    Ok(())
}

pub fn render_environment_details(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let id = state
        .board
        .environment_sensor_id
        .map_or_else(|| "不可用".into(), |id| format!("0x{id:04X}"));
    let status = if state.board.environment.is_some() {
        "就绪"
    } else {
        "不可用"
    };

    draw_header(display, state.display, "传感器详情", "SHTC3 环境传感器")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: "SHTC3",
            middle: status,
            right: "详情",
        },
    )?;

    Text::new("传感器", Point::new(22, 166), heading).draw(display)?;
    line(display, 214, "状态", status, body)?;
    line(display, 254, "设备 ID", &id, body)?;
    line(display, 294, "命令", "唤醒 / 测量 / 休眠", body)?;
    line(display, 334, "校验", "Sensirion CRC-8", body)?;

    Text::new("校准", Point::new(22, 410), heading).draw(display)?;
    line(display, 458, "补偿", "-1.5 °C", body)?;
    line(display, 498, "实时刷新", "每 30 秒", body)?;

    Text::new("短按BOOT返回环境页。", Point::new(22, 666), body).draw(display)?;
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
    use super::{render_environment, render_environment_details};
    use crate::{app::AppState, framebuffer::FrameBuffer, orientation::OrientedFrameBuffer};

    #[test]
    fn environment_overview_and_details_render_without_sensor() {
        let mut frame = FrameBuffer::new_white();
        let mut display = OrientedFrameBuffer::new(&mut frame, Default::default());
        let state = AppState::default();
        render_environment(&mut display, &state).unwrap();
        render_environment_details(&mut display, &state).unwrap();
    }
}
