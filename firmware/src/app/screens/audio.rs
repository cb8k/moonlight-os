//! ES8311 playback controls and readable board-profile details.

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
    audio::{
        AUDIO_AMP_ENABLE_GPIO, AUDIO_BCLK_GPIO, AUDIO_DIN_GPIO, AUDIO_DOUT_GPIO, AUDIO_MCLK_GPIO,
        AUDIO_SAMPLE_RATE_HZ, AUDIO_WS_GPIO,
    },
    orientation::OrientedFrameBuffer,
};

pub fn render_audio(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let audio = &state.audio;
    let volume = format!("{}%", audio.volume_percent);
    let amp = if audio.amplifier_enabled {
        "开启"
    } else {
        "关闭"
    };
    let mute = if audio.muted {
        "已静音"
    } else {
        "已启用"
    };

    draw_header(display, state.display, "音频", "播放与闹钟")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: audio.playback_state.label(),
            middle: &volume,
            right: amp,
        },
    )?;

    Text::new("播放控制", Point::new(22, 158), heading).draw(display)?;
    line(display, 202, "状态", mute, body)?;
    line(display, 242, "音量", &volume, body)?;
    line(display, 282, "功放", amp, body)?;

    let labels = [
        "播放测试音",
        "停止播放",
        "提高音量",
        "降低音量",
        if audio.muted {
            "取消静音"
        } else {
            "静音"
        },
        "音频详情",
    ];
    for (index, label) in labels.into_iter().enumerate() {
        draw_action(
            display,
            318 + index as i32 * 58,
            label,
            state.audio_action_selected == index,
            body,
        )?;
    }
    draw_footer(
        display,
        state.display,
        "上/下拨选择  中键执行  短按BOOT返回",
    )?;
    Ok(())
}

pub fn render_audio_details(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let detail = state.display.detail_style();
    let audio = &state.audio;
    let address = audio.codec_address_label();
    let volume = format!("{}%", audio.volume_percent);
    let amp = if audio.amplifier_enabled {
        "开启"
    } else {
        "关闭"
    };
    let mute = if audio.muted { "静音" } else { "已启用" };

    draw_header(display, state.display, "音频详情", "ES8311 板级配置")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: audio.playback_state.label(),
            middle: &volume,
            right: amp,
        },
    )?;

    Text::new("编解码器", Point::new(22, 160), heading).draw(display)?;
    line(display, 204, "设备", "ES8311 BSP-REF58", body)?;
    line(display, 244, "地址", &address, body)?;
    line(display, 284, "I2S 模式", "仅输出 / 16 位双声道", body)?;
    line(
        display,
        324,
        "采样率",
        &format!("{AUDIO_SAMPLE_RATE_HZ} Hz"),
        body,
    )?;

    Text::new("音频路由", Point::new(22, 370), heading).draw(display)?;
    line(
        display,
        414,
        "输出引脚",
        &format!("M{AUDIO_MCLK_GPIO} B{AUDIO_BCLK_GPIO} W{AUDIO_WS_GPIO} D{AUDIO_DOUT_GPIO}"),
        body,
    )?;
    line(
        display,
        454,
        "输入引脚",
        &format!("DIN GPIO{AUDIO_DIN_GPIO} 暂未启用"),
        body,
    )?;
    line(
        display,
        494,
        "功放",
        &format!("GPIO{AUDIO_AMP_ENABLE_GPIO} {amp}"),
        body,
    )?;
    line(display, 534, "静音", mute, body)?;
    line(display, 574, "音量", &volume, body)?;

    Text::new("最近错误", Point::new(22, 624), heading).draw(display)?;
    let error = if audio.error.is_some() {
        "音频模块异常，请检查设备并查看日志。"
    } else {
        "无"
    };
    Text::new(error, Point::new(22, 668), detail).draw_ellipsized(display, 436)?;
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
    draw_action_button(display, top, 48, label, selected, style)
}

#[cfg(test)]
mod tests {
    use super::{render_audio, render_audio_details};
    use crate::{app::AppState, framebuffer::FrameBuffer, orientation::OrientedFrameBuffer};

    #[test]
    fn audio_overview_and_details_render_when_codec_is_unavailable() {
        let mut frame = FrameBuffer::new_white();
        let mut display = OrientedFrameBuffer::new(&mut frame, Default::default());
        let state = AppState::default();
        render_audio(&mut display, &state).unwrap();
        render_audio_details(&mut display, &state).unwrap();
    }
}
