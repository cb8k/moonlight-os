//! SD-card PCM WAV music player screen.

use core::convert::Infallible;

use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{Drawable, Point, Primitive, Size},
    primitives::{PrimitiveStyle, Rectangle},
};

use crate::{
    app::{
        state::AppState,
        typography::Text,
        widgets::{
            footer::draw_footer,
            header::draw_header,
            status_row::{draw_status_row, StatusRow},
        },
    },
    orientation::OrientedFrameBuffer,
};

pub fn render_music(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    draw_header(display, state.display, "音乐播放器", "TF 卡 PCM WAV")?;
    let playback = if state.music.playing_file.is_some() {
        format!("播放 {}%", state.music.progress_percent())
    } else {
        "已停止".into()
    };
    let track_count = format!("曲目 {}", state.music.tracks.len());
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: &track_count,
            middle: "16kHz WAV",
            right: &playback,
        },
    )?;

    let range = state.music.visible_range();
    if range.is_empty() {
        Text::new(
            "把 16kHz 单声道 WAV 放入：",
            Point::new(24, 240),
            state.display.body_style(),
        )
        .draw_ellipsized(display, 430)?;
        Text::new(
            "RUSTMIX/MUSIC",
            Point::new(24, 302),
            state.display.body_style(),
        )
        .draw(display)?;
    } else {
        let row_height = 72_i32;
        let top = 178_i32;
        for (visible_index, track_index) in range.enumerate() {
            let track = &state.music.tracks[track_index];
            let row_top = top + visible_index as i32 * row_height;
            let selected = track_index == state.music.selected;
            let border = if selected {
                PrimitiveStyle::with_stroke(BinaryColor::On, 3)
            } else {
                PrimitiveStyle::with_stroke(BinaryColor::On, 1)
            };
            Rectangle::new(Point::new(20, row_top), Size::new(440, 62))
                .into_styled(border)
                .draw(display)?;
            let marker = if selected { ">" } else { " " };
            Text::new(
                marker,
                Point::new(34, row_top + 44),
                state.display.body_style(),
            )
            .draw_ellipsized(display, 30)?;
            let label = if state.music.playing_file.as_deref() == Some(&track.file_name) {
                format!("播放：{}", track.file_name)
            } else {
                track.file_name.clone()
            };
            Text::new(
                &label,
                Point::new(68, row_top + 44),
                state.display.body_style(),
            )
            .draw_ellipsized(display, 372)?;
        }
    }

    if let Some(error) = state.music.error.as_deref() {
        Text::new(error, Point::new(24, 708), state.display.detail_style())
            .draw_ellipsized(display, 430)?;
    }
    draw_footer(
        display,
        state.display,
        "拨轮选曲  中键播放/停止  短按 BOOT 返回",
    )?;
    Ok(())
}
