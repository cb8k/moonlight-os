//! QMI8658-backed raw motion diagnostics and native event-bridge sample screen.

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
            status_row::{draw_status_row, status_row_bottom, StatusRow},
        },
    },
    imu::{format_tenths, Axis3Tenths},
    imu_events::{ImuEventBridge, IMU_EVENT_CONTROL_COUNT},
    orientation::OrientedFrameBuffer,
};

/// Draw QMI8658 accelerometer and gyroscope readings.
pub fn render_motion(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let outline = PrimitiveStyle::with_stroke(BinaryColor::On, 1);
    let motion = state
        .board
        .imu
        .map_or_else(|| "IMU 未连接".into(), |reading| reading.magnitude_label());
    let availability = if state.board.imu.is_some() {
        "就绪"
    } else {
        "未检测到 IMU"
    };

    draw_header(display, state.display, "运动传感器", "加速度计与陀螺仪")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: availability,
            middle: &motion,
            right: "10 秒实时",
        },
    )?;

    Text::new("加速度", Point::new(22, 164), heading).draw(display)?;
    Rectangle::new(Point::new(22, 184), Size::new(436, 144))
        .into_styled(outline)
        .draw(display)?;
    if let Some(reading) = state.board.imu {
        draw_axis_lines(display, 226, reading.acceleration_mg_tenths, "mg", body)?;
    } else {
        Text::new("QMI8658 不可用", Point::new(42, 252), body).draw(display)?;
    }

    Text::new("角速度", Point::new(22, 382), heading).draw(display)?;
    Rectangle::new(Point::new(22, 402), Size::new(436, 144))
        .into_styled(outline)
        .draw(display)?;
    if let Some(reading) = state.board.imu {
        draw_axis_lines(display, 444, reading.gyroscope_dps_tenths, "dps", body)?;
    } else {
        Text::new("QMI8658 不可用", Point::new(42, 470), body).draw(display)?;
    }

    draw_action(display, 640, "运动事件接口", body)?;
    draw_footer(display, state.display, "中键查看事件  短按BOOT返回")?;
    Ok(())
}

/// Draw debounced tilt, shake, rotate and level events plus threshold controls.
pub fn render_motion_events(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let detail = state.display.detail_style();
    let availability = if state.board.imu.is_some() {
        "就绪"
    } else {
        "未检测到 IMU"
    };
    let latest = state.imu_events.latest_label();
    let samples = format!("S {}", state.imu_events.samples);

    draw_header(
        display,
        state.display,
        "运动事件",
        "倾斜 / 摇动 / 旋转 / 水平",
    )?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: availability,
            middle: &latest,
            right: &samples,
        },
    )?;

    let heading_height = i32::from(heading.glyph_height());
    let row_style = body.row_compact();
    let row_height = i32::from(row_style.glyph_height());
    let heading_y = status_row_bottom(state.display) + heading_height + 8;
    let first_row_y = heading_y + heading_height + 8;
    let row_step = row_height + 8;
    let count_y = first_row_y + row_step;
    let hint_y = count_y + row_height + 8;
    let controls_heading_y = hint_y + heading_height + 8;
    let first_control_y = controls_heading_y + heading_height + 8;

    Text::new("系统事件诊断", Point::new(22, heading_y), heading).draw(display)?;
    line(display, first_row_y, "最新事件", &latest, body)?;
    line(
        display,
        count_y,
        "计数",
        &format!(
            "T{} S{} R{} L{}",
            state.imu_events.counters.tilt,
            state.imu_events.counters.shake,
            state.imu_events.counters.rotate,
            state.imu_events.counters.level
        ),
        body,
    )?;
    Text::new(
        "QMI8658 原始数据由系统 I2C 管理。",
        Point::new(22, hint_y),
        detail,
    )
    .draw(display)?;

    Text::new("阈值与去抖", Point::new(22, controls_heading_y), heading).draw(display)?;
    for index in 0..IMU_EVENT_CONTROL_COUNT {
        draw_control(
            display,
            &state.imu_events,
            index,
            first_control_y + index as i32 * 42,
            body,
        )?;
    }
    draw_footer(
        display,
        state.display,
        "上/下拨选择行  中键修改  短按BOOT返回",
    )?;
    Ok(())
}

pub fn render_motion_details(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let detail = state.display.detail_style();
    let availability = if state.board.imu.is_some() {
        "就绪"
    } else {
        "未检测到 IMU"
    };

    draw_header(display, state.display, "运动详情", "QMI8658 诊断")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: availability,
            middle: "QMI8658",
            right: "详情",
        },
    )?;

    Text::new("传感器状态", Point::new(22, 164), heading).draw(display)?;
    if let Some(reading) = state.board.imu {
        let address = state
            .board
            .imu_address
            .map_or_else(|| "--".into(), |value| format!("0x{value:02X}"));
        let revision = state
            .board
            .imu_revision
            .map_or_else(|| "--".into(), |value| format!("0x{value:02X}"));
        line(display, 214, "幅值", &reading.magnitude_label(), body)?;
        line(display, 254, "主方向", reading.dominant_axis.label(), body)?;
        line(
            display,
            294,
            "地址 / 版本",
            &format!("{address} / {revision}"),
            body,
        )?;
        line(display, 334, "芯片温度", &reading.temperature_label(), body)?;
        line(
            display,
            374,
            "状态寄存器",
            &format!("0x{:02X}", reading.status0),
            body,
        )?;
    } else {
        Text::new("可选 IMU 服务不可用。", Point::new(22, 214), body).draw(display)?;
    }

    Text::new("量程", Point::new(22, 462), heading).draw(display)?;
    Text::new("±8 g 与 ±512 dps", Point::new(22, 510), body).draw(display)?;
    Text::new(
        "采样：传感器 1000 Hz / 接口 80 ms",
        Point::new(22, 550),
        body,
    )
    .draw(display)?;
    Text::new("技术参数以缩写显示。", Point::new(22, 612), detail).draw(display)?;
    draw_footer(display, state.display, "短按BOOT返回")?;
    Ok(())
}

fn draw_control(
    display: &mut OrientedFrameBuffer<'_>,
    bridge: &ImuEventBridge,
    index: usize,
    y: i32,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    let style = style.row_compact();
    if index == bridge.selected_control {
        Rectangle::new(
            Point::new(18, y - i32::from(style.glyph_height()) - 4),
            Size::new(444, u32::from(style.glyph_height()) + 8),
        )
        .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 3))
        .draw(display)?;
        Text::new(">", Point::new(28, y), style).draw_ellipsized(display, 18)?;
    }
    Text::new(
        ImuEventBridge::control_label(index),
        Point::new(52, y),
        style,
    )
    .draw_ellipsized(display, 238)?;
    Text::new(&bridge.control_value(index), Point::new(306, y), style)
        .draw_ellipsized(display, 150)?;
    Ok(())
}

fn draw_axis_lines(
    display: &mut OrientedFrameBuffer<'_>,
    start_y: i32,
    axes: Axis3Tenths,
    unit: &str,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    let style = style.row_compact();
    let step = i32::from(style.glyph_height()) + 8;
    Text::new(
        &format!("X 轴      {} {unit}", format_tenths(axes.x)),
        Point::new(42, start_y),
        style,
    )
    .draw(display)?;
    Text::new(
        &format!("Y 轴      {} {unit}", format_tenths(axes.y)),
        Point::new(42, start_y + step),
        style,
    )
    .draw(display)?;
    Text::new(
        &format!("Z 轴      {} {unit}", format_tenths(axes.z)),
        Point::new(42, start_y + 2 * step),
        style,
    )
    .draw(display)?;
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
    use super::{render_motion, render_motion_details, render_motion_events};
    use crate::{app::AppState, framebuffer::FrameBuffer, orientation::OrientedFrameBuffer};

    #[test]
    fn motion_overview_events_and_details_render_without_imu() {
        let mut frame = FrameBuffer::new_white();
        let mut display = OrientedFrameBuffer::new(&mut frame, Default::default());
        let state = AppState::default();
        render_motion(&mut display, &state).unwrap();
        render_motion_events(&mut display, &state).unwrap();
        render_motion_details(&mut display, &state).unwrap();
    }
}
