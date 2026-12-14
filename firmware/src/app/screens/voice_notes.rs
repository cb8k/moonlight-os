//! SD-backed voice notes list, details, title editor and recording screens.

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
    voice_note_metadata::format_storage_bytes,
    voice_notes::{format_duration, VoiceNotesMode, VOICE_TITLE_EDITOR_KEY_ROWS},
};

pub fn render_voice_notes(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let body = state.display.body_style();
    let heading = state.display.heading_style();
    let voice = &state.voice_notes;
    let note_count = format!("{} 条录音", voice.notes.len());
    let free = format_storage_bytes(voice.available_storage_bytes);
    draw_header(display, state.display, "录音笔记", "TF 卡 PCM WAV 录音")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: voice.mode.label(),
            middle: &note_count,
            right: &free,
        },
    )?;
    let visible = voice.visible_note_range();
    let recordings = if voice.notes.is_empty() {
        "录音列表".into()
    } else {
        format!(
            "第 {}-{} 条，共 {} 条",
            visible.start + 1,
            visible.end,
            voice.notes.len()
        )
    };
    Text::new(&recordings, Point::new(22, 158), heading).draw(display)?;
    draw_action(display, 198, "开始录音", voice.selected == 0, body)?;
    let gain = format!(
        "麦克风增益：{}（{}）",
        voice.mic_gain.label(),
        voice.mic_gain.db_label()
    );
    draw_action(display, 254, &gain, voice.selected == 1, body)?;
    for (visible_index, note_index) in visible.enumerate() {
        let note = &voice.notes[note_index];
        let row = note_index + 2;
        let duration = format_duration(note.duration_seconds);
        let label = format!("{}   {}", note.title, duration);
        draw_action(
            display,
            308 + visible_index as i32 * 54,
            &label,
            voice.selected == row,
            body,
        )?;
    }
    if voice.error.is_some() {
        Text::new(
            "操作失败，请检查 TF 卡和音频设备。",
            Point::new(22, 686),
            state.display.detail_style(),
        )
        .draw(display)?;
    }
    draw_footer(
        display,
        state.display,
        "上/下拨移动  中键打开  短按BOOT返回",
    )?;
    Ok(())
}

pub fn render_voice_note_details(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let body = state.display.body_style();
    let detail = state.display.detail_style();
    let metadata = state.display.body_style();
    if state.voice_notes.title_editing {
        return render_voice_note_title_editor(display, state);
    }
    draw_header(display, state.display, "录音笔记", "已保存 WAV 详情")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: state.voice_notes.mode.label(),
            middle: "单声道",
            right: "16 kHz",
        },
    )?;
    let Some(note) = state.voice_notes.selected_note() else {
        Text::new("未选择录音。", Point::new(22, 232), detail).draw(display)?;
        draw_footer(display, state.display, "短按BOOT返回")?;
        return Ok(());
    };
    if state.voice_notes.delete_confirmation {
        return render_voice_note_delete_confirmation(display, state);
    }

    Text::new(
        &note.title,
        Point::new(22, 158),
        state.display.heading_style(),
    )
    .draw(display)?;
    line(display, 204, "文件", &note.file_name, metadata)?;
    line(display, 244, "录制时间", &note.recorded_at, metadata)?;
    line(
        display,
        284,
        "时长",
        &format_duration(note.duration_seconds),
        metadata,
    )?;
    line(
        display,
        324,
        "可用空间",
        &format_storage_bytes(state.voice_notes.available_storage_bytes),
        metadata,
    )?;
    line(
        display,
        364,
        "播放",
        &format!(
            "{} / {}",
            format_duration(state.voice_notes.playback_elapsed_seconds()),
            format_duration(note.duration_seconds)
        ),
        metadata,
    )?;
    draw_action(
        display,
        386,
        if state.voice_notes.is_playing_selected() {
            "停止播放"
        } else {
            "播放录音"
        },
        state.voice_notes.detail_selected == 0,
        body,
    )?;
    draw_action(
        display,
        436,
        "修改显示名称",
        state.voice_notes.detail_selected == 1,
        body,
    )?;
    draw_action(
        display,
        486,
        "导出 / 下载",
        state.voice_notes.detail_selected == 2,
        body,
    )?;
    draw_action(
        display,
        536,
        "删除录音",
        state.voice_notes.detail_selected == 3,
        body,
    )?;
    draw_action(
        display,
        586,
        "返回录音列表",
        state.voice_notes.detail_selected == 4,
        body,
    )?;
    if state.voice_notes.export_file.as_deref() == Some(note.file_name.as_str()) {
        line(
            display,
            668,
            "局域网",
            state.wifi_transfer.url_label(),
            metadata,
        )?;
        line(
            display,
            708,
            "访问码",
            state.wifi_transfer.code_label(),
            metadata,
        )?;
    } else if state.voice_notes.error.is_some() {
        Text::new(
            "操作失败，请检查 TF 卡或音频状态。",
            Point::new(22, 682),
            detail,
        )
        .draw(display)?;
    }
    draw_footer(
        display,
        state.display,
        "上/下拨移动  中键执行  短按BOOT返回",
    )?;
    Ok(())
}

fn render_voice_note_title_editor(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let voice = &state.voice_notes;
    let body = state.display.body_style();
    let detail = state.display.detail_style();
    let title = voice.title_edit_buffer.iter().collect::<String>();
    let file = voice
        .selected_note()
        .map_or("VOICE---.WAV", |note| note.file_name.as_str());
    draw_header(display, state.display, "录音标题", "修改显示名称")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: "名称",
            middle: file,
            right: voice.title_editor_navigation_mode_label(),
        },
    )?;
    Text::new("显示名称", Point::new(22, 170), body).draw(display)?;
    Rectangle::new(Point::new(22, 184), Size::new(436, 54))
        .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
        .draw(display)?;
    let title_label = if title.is_empty() {
        "_"
    } else {
        title.as_str()
    };
    Text::new(title_label, Point::new(34, 218), body).draw(display)?;
    Text::new("WAV 文件名保持不变。", Point::new(22, 276), detail).draw(display)?;
    draw_voice_title_keyboard(display, state)?;
    draw_footer(display, state.display, "拨轮移动  中键输入  短按BOOT返回")?;
    Ok(())
}

fn draw_voice_title_keyboard(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let voice = &state.voice_notes;
    for (row_index, row) in VOICE_TITLE_EDITOR_KEY_ROWS.iter().enumerate() {
        for (column_index, label) in row.iter().enumerate() {
            let display_label = match *label {
                "SP" => "空格",
                "DEL" => "删除",
                "SAVE" => "保存",
                "CANCEL" => "取消",
                value => value,
            };
            let index = row_index * 7 + column_index;
            let left = 22 + column_index as i32 * 62;
            let top = 314 + row_index as i32 * 54;
            let selected = voice.title_editor_selected_key_index() == index;
            Rectangle::new(Point::new(left, top), Size::new(58, 46))
                .into_styled(PrimitiveStyle::with_stroke(
                    BinaryColor::On,
                    if selected { 3 } else { 1 },
                ))
                .draw(display)?;
            Text::new(
                display_label,
                Point::new(
                    left + if display_label.chars().count() > 2 {
                        4
                    } else {
                        15
                    },
                    top + 29,
                ),
                state.display.detail_style(),
            )
            .draw(display)?;
        }
    }
    Ok(())
}

fn render_voice_note_delete_confirmation(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let Some(note) = state.voice_notes.selected_note() else {
        return Ok(());
    };
    let body = state.display.body_style();
    let detail = state.display.detail_style();
    Text::new(
        "删除这段录音？",
        Point::new(22, 198),
        state.display.heading_style(),
    )
    .draw(display)?;
    Text::new(&note.title, Point::new(22, 264), body).draw(display)?;
    Text::new(&note.file_name, Point::new(22, 310), detail).draw(display)?;
    Text::new("此操作会永久删除 WAV 文件。", Point::new(22, 370), detail).draw(display)?;
    draw_action(
        display,
        448,
        "取消",
        state.voice_notes.delete_confirm_selected == 0,
        body,
    )?;
    draw_action(
        display,
        516,
        "永久删除",
        state.voice_notes.delete_confirm_selected == 1,
        body,
    )?;
    draw_footer(display, state.display, "上/下拨选择  中键确认")?;
    Ok(())
}

pub fn render_voice_note_recording(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let body = state.display.body_style();
    let heading = state.display.heading_style();
    let detail = state.display.detail_style();
    let voice = &state.voice_notes;
    let elapsed = format_duration(voice.elapsed_seconds);
    let file = voice.active_file.as_deref().unwrap_or("VOICE---.WAV");
    draw_header(
        display,
        state.display,
        "录制语音笔记",
        "ES8311 麦克风录至 TF 卡",
    )?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: voice.mode.label(),
            middle: &elapsed,
            right: "单声道",
        },
    )?;
    Text::new(file, Point::new(22, 176), heading).draw(display)?;
    line(display, 222, "已录时长", &elapsed, body)?;
    line(display, 270, "PCM 字节", &voice.pcm_bytes.to_string(), body)?;
    line(display, 318, "峰值", &voice.peak.to_string(), body)?;
    line(
        display,
        366,
        "开始时间",
        voice.active_recorded_at.as_deref().unwrap_or("日期未知"),
        detail,
    )?;
    line(
        display,
        414,
        "麦克风增益",
        &format!("{} ({})", voice.mic_gain.label(), voice.mic_gain.db_label()),
        body,
    )?;
    line(
        display,
        462,
        "削波",
        &voice.clipped_samples.to_string(),
        body,
    )?;
    match voice.mode {
        VoiceNotesMode::Recording => {
            Text::new("临时文件 VOICE###.TMP", Point::new(22, 546), body).draw(display)?;
            Text::new("上/下拨暂停，中键停止并保存。", Point::new(22, 598), detail)
                .draw(display)?;
        }
        VoiceNotesMode::Paused => {
            Text::new("录音已暂停，WAV 文件保持打开。", Point::new(22, 546), body).draw(display)?;
            Text::new("上/下拨继续，中键停止并保存。", Point::new(22, 598), detail)
                .draw(display)?;
        }
        VoiceNotesMode::Playing => {
            Text::new("正在播放已保存的 WAV。", Point::new(22, 546), body).draw(display)?;
            Text::new("短按BOOT停止并返回。", Point::new(22, 598), body).draw(display)?;
        }
        VoiceNotesMode::Saved => {
            Text::new("已保存为可恢复 WAV。", Point::new(22, 546), body).draw(display)?;
            Text::new("短按BOOT返回。", Point::new(22, 598), body).draw(display)?;
        }
        VoiceNotesMode::Error => {
            Text::new(
                "录音失败，请检查 TF 卡和麦克风。",
                Point::new(22, 546),
                detail,
            )
            .draw(display)?;
            Text::new("短按BOOT返回。", Point::new(22, 598), body).draw(display)?;
        }
        VoiceNotesMode::Idle => {
            Text::new("正在准备麦克风…", Point::new(22, 546), body).draw(display)?;
        }
    }
    draw_footer(display, state.display, "上/下拨暂停/继续  中键停止并保存")?;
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
    draw_action_button(display, top, 46, label, selected, style)
}

#[cfg(test)]
mod tests {
    use super::{render_voice_note_details, render_voice_note_recording, render_voice_notes};
    use crate::{
        app::AppState, framebuffer::FrameBuffer, orientation::OrientedFrameBuffer,
        voice_notes::VoiceNoteEntry,
    };

    #[test]
    fn voice_note_screens_render_without_sd_card() {
        let mut frame = FrameBuffer::new_white();
        let mut display = OrientedFrameBuffer::new(&mut frame, Default::default());
        let state = AppState::default();
        render_voice_notes(&mut display, &state).unwrap();
        render_voice_note_details(&mut display, &state).unwrap();
        render_voice_note_recording(&mut display, &state).unwrap();
    }

    #[test]
    fn friendly_title_grid_editor_renders_with_saved_note() {
        let mut state = AppState::default();
        state.voice_notes.notes.push(VoiceNoteEntry {
            file_name: "VOICE001.WAV".into(),
            title: "VOICE NOTE 001".into(),
            recorded_at: "2026-06-06  11:43:24".into(),
            wav_bytes: 44,
            pcm_bytes: 0,
            duration_seconds: 0,
        });
        state.voice_notes.selected = 2;
        state.voice_notes.begin_title_edit();
        let mut frame = FrameBuffer::new_white();
        let mut display = OrientedFrameBuffer::new(&mut frame, Default::default());
        render_voice_note_details(&mut display, &state).unwrap();
    }
}
