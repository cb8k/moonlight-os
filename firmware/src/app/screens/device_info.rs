//! Read-only firmware, board and runtime information split across readable pages.

use core::convert::Infallible;

use embedded_graphics::prelude::Point;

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
    build_info::{FIRMWARE_VERSION, PRODUCT_NAME},
    orientation::OrientedFrameBuffer,
};

/// Page 1/3: product firmware and display contract.
pub fn render_device_info(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let version = format!("v{FIRMWARE_VERSION}");
    let orientation = state.orientation.label();
    let partials = format!("{} / 24", state.partial_refreshes);

    draw_header(display, state.display, "设备信息", "固件与显示")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: "第 1/3 页",
            middle: orientation,
            right: &version,
        },
    )?;

    Text::new("固件", Point::new(22, 164), heading).draw(display)?;
    line(display, 212, "产品", PRODUCT_NAME, body)?;
    line(display, 252, "版本", FIRMWARE_VERSION, body)?;
    line(display, 292, "阶段", "可读性优化", body)?;

    Text::new("显示", Point::new(22, 372), heading).draw(display)?;
    line(display, 420, "逻辑界面", "480 × 800 竖屏", body)?;
    line(display, 460, "原生屏幕", "800 × 480 黑白", body)?;
    line(display, 500, "帧缓冲", "48,000 字节 / 1 位", body)?;
    line(display, 540, "局刷链路", &partials, body)?;

    draw_action(display, 640, "板级服务", body)?;
    draw_footer(display, state.display, "中键下一页  短按BOOT返回")?;
    Ok(())
}

/// Page 2/3: onboard services and read-only storage contract.
pub fn render_device_info_board(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let detail = state.display.detail_style();
    let rtc = availability(state.board.rtc.is_some());
    let environment = availability(state.board.environment.is_some());
    let power = availability(state.board.power.is_some());
    let imu = availability(state.board.imu.is_some());

    draw_header(display, state.display, "设备信息", "板级服务")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: "第 2/3 页",
            middle: "主板",
            right: "只读",
        },
    )?;

    Text::new("共享 I2C 服务", Point::new(22, 164), heading).draw(display)?;
    line(display, 212, "RTC 时钟", rtc, body)?;
    line(display, 252, "环境传感器", environment, body)?;
    line(display, 292, "电源监测", power, body)?;
    line(display, 332, "运动传感器", imu, body)?;

    Text::new("TF 卡存储", Point::new(22, 410), heading).draw(display)?;
    line(display, 458, "挂载状态", state.storage.status_label(), body)?;
    line(display, 498, "模式", "4 位 FAT / 界面只读", body)?;
    Text::new("引脚", Point::new(22, 538), body).draw(display)?;
    Text::new(
        "CLK16 CMD17 D0=15 D1=7 D2=8 D3=18",
        Point::new(22, 572),
        detail,
    )
    .draw(display)?;

    draw_action(display, 640, "运行时服务", body)?;
    draw_footer(display, state.display, "中键下一页  短按BOOT返回")?;
    Ok(())
}

/// Page 3/3: network status and stable hardware ownership.
pub fn render_device_info_runtime(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let detail = state.display.detail_style();
    let timezone = state.regional.timezone_label_for_rtc(state.board.rtc);

    draw_header(display, state.display, "设备信息", "运行资源管理")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: "第 3/3 页",
            middle: "运行状态",
            right: "稳定",
        },
    )?;

    Text::new("运行时服务", Point::new(22, 164), heading).draw(display)?;
    line(display, 212, "网络", state.network.home_badge(), body)?;
    line(display, 252, "天气", state.weather.home_badge(), body)?;
    line(display, 292, "RTC 闹钟", state.alarms.home_badge(), body)?;
    line(display, 332, "显示时区", &timezone, body)?;
    line(display, 372, "温度", "摄氏度", body)?;

    Text::new("资源管理", Point::new(22, 450), heading).draw(display)?;
    line(display, 498, "屏幕忙信号", "GPIO3 / ALDO3 已管理", body)?;
    line(display, 538, "按键", "上拨4 中键5 下拨6", body)?;
    line(display, 578, "电源键", "短按菜单 / 长按休眠", body)?;
    line(display, 618, "RTC 闹钟中断", "GPIO45 低电平有效", body)?;
    Text::new("短按BOOT返回第 2 页。", Point::new(22, 680), detail).draw(display)?;
    draw_footer(display, state.display, "短按BOOT返回")?;
    Ok(())
}

fn availability(ready: bool) -> &'static str {
    if ready {
        "就绪"
    } else {
        "不可用"
    }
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
    use super::{render_device_info, render_device_info_board, render_device_info_runtime};
    use crate::{app::AppState, framebuffer::FrameBuffer, orientation::OrientedFrameBuffer};

    #[test]
    fn device_info_pages_render_without_optional_services() {
        let mut frame = FrameBuffer::new_white();
        let mut display = OrientedFrameBuffer::new(&mut frame, Default::default());
        let state = AppState::default();
        render_device_info(&mut display, &state).unwrap();
        render_device_info_board(&mut display, &state).unwrap();
        render_device_info_runtime(&mut display, &state).unwrap();
    }
}
