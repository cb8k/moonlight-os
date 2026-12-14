//! Wi-Fi, SNTP and explicitly activated SD-card transfer portal screens.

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
    network::NetworkSnapshot,
    orientation::OrientedFrameBuffer,
};

pub fn render_network(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let network = &state.network;
    let rssi = network.rssi_label();
    let transfer_label = if state.wifi_transfer.is_active() {
        "停止 Wi-Fi 传输"
    } else {
        "启动 Wi-Fi 传输"
    };

    draw_header(display, state.display, "网络", "Wi-Fi、时间与 TF 卡传输")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: network.wifi_state.label(),
            middle: network.ntp_state.label(),
            right: state.wifi_transfer.state.label(),
        },
    )?;

    Text::new("Wi-Fi 连接", Point::new(22, 158), heading).draw(display)?;
    line(display, 206, "状态", network.wifi_state.label(), body)?;
    line(display, 246, "Wi-Fi 名称", network.ssid_label(), body)?;
    line(display, 286, "IPv4 地址", network.ipv4_label(), body)?;
    line(display, 326, "信号强度", &rssi, body)?;

    Text::new("操作", Point::new(22, 404), heading).draw(display)?;
    draw_action(
        display,
        448,
        transfer_label,
        state.network_action_selected == 0,
        body,
    )?;
    draw_action(
        display,
        516,
        "网络配置详情",
        state.network_action_selected == 1,
        body,
    )?;
    draw_action(
        display,
        584,
        "手机配网（热点）",
        state.network_action_selected == 2,
        body,
    )?;
    draw_footer(
        display,
        state.display,
        "上/下拨移动  中键打开  短按BOOT返回",
    )?;
    Ok(())
}

pub fn render_wifi_transfer(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let detail = state.display.detail_style();
    let transfer = &state.wifi_transfer;

    draw_header(
        display,
        state.display,
        "手机 AI 助手",
        "图片、音频与月见对话",
    )?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: transfer.state.label(),
            middle: "仅限局域网",
            right: "RUSTMIX",
        },
    )?;

    Text::new("门户状态", Point::new(22, 164), heading).draw(display)?;
    line(display, 212, "状态", transfer.state.label(), body)?;
    line(display, 252, "打开", transfer.url_label(), detail)?;
    line(display, 292, "访问码", transfer.code_label(), body)?;
    line(display, 332, "根目录", "/RUSTMIX", body)?;

    Text::new("最近请求", Point::new(22, 412), heading).draw(display)?;
    Text::new(&transfer.last_action, Point::new(22, 460), detail).draw(display)?;
    let bytes = format!("{} 字节", transfer.last_bytes);
    Text::new(&bytes, Point::new(22, 500), detail).draw(display)?;
    if transfer.error.is_some() {
        Text::new("传输页异常，请检查设备日志。", Point::new(22, 548), detail).draw(display)?;
    }

    draw_action(display, 640, "停止并返回", true, body)?;
    draw_footer(display, state.display, "中键停止  短按BOOT停止并返回")?;
    Ok(())
}

pub fn render_network_details(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let detail = state.display.detail_style();
    let network = &state.network;
    let zone = state.regional.timezone_label_for_rtc(state.board.rtc);
    let error = if network.error.is_some() {
        "网络异常，请检查配置和连接。"
    } else {
        "无"
    };

    draw_header(display, state.display, "网络详情", "TF 卡网络配置")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: network.wifi_state.label(),
            middle: network.ntp_state.label(),
            right: "详情",
        },
    )?;

    Text::new("配置文件", Point::new(22, 164), heading).draw(display)?;
    Text::new(NetworkSnapshot::config_path(), Point::new(22, 212), body).draw(display)?;
    Text::new("编辑 TF 卡上的配置文件并重启", Point::new(22, 264), body).draw(display)?;
    Text::new("使 Wi-Fi 设置生效。", Point::new(22, 304), body).draw(display)?;

    Text::new("区域设置", Point::new(22, 382), heading).draw(display)?;
    line(display, 430, "时区", &zone, body)?;
    line(
        display,
        470,
        "RTC 存储时区",
        &state.regional.rtc_storage_label(),
        body,
    )?;
    line(display, 510, "NTP 服务器", &network.ntp_server, body)?;

    Text::new("最近错误", Point::new(22, 588), heading).draw(display)?;
    Text::new(error, Point::new(22, 628), detail).draw(display)?;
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
    selected: bool,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    draw_action_button(display, top, 52, label, selected, style)
}

#[cfg(test)]
mod tests {
    use super::{render_network, render_network_details, render_wifi_transfer};
    use crate::{app::AppState, framebuffer::FrameBuffer, orientation::OrientedFrameBuffer};

    #[test]
    fn network_overview_details_and_transfer_render_without_configuration() {
        let mut frame = FrameBuffer::new_white();
        let mut display = OrientedFrameBuffer::new(&mut frame, Default::default());
        let state = AppState::default();
        render_network(&mut display, &state).unwrap();
        render_network_details(&mut display, &state).unwrap();
        render_wifi_transfer(&mut display, &state).unwrap();
    }
}
