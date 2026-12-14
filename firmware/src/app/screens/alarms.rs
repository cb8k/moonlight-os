//! SD-backed RTC alarm scheduling and active-alarm actions.

use core::convert::Infallible;

use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{Drawable, Point, Primitive, Size},
    primitives::{PrimitiveStyle, Rectangle},
};

use crate::{
    alarm::ALARMS_CONFIG_PATH,
    app::{
        state::AppState,
        typography::{Text, UiTextStyle},
        widgets::{
            footer::draw_footer,
            header::draw_header,
            rows::draw_action_button,
            status_row::{draw_status_row, StatusRow},
        },
    },
    orientation::OrientedFrameBuffer,
};

pub fn render_alarms(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let alarms = &state.alarms;
    let current_time = state.board.time_label(state.regional);
    let next = alarms.next_label();

    draw_header(display, state.display, "闹钟", "RTC 提醒计划")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: &current_time,
            middle: alarms.home_badge(),
            right: if alarms.hardware_programmed {
                "RTC 已设定"
            } else {
                "RTC 待机"
            },
        },
    )?;

    if let Some(active) = alarms.active.as_ref() {
        Text::new("闹钟正在响", Point::new(22, 158), heading).draw(display)?;
        Text::new(
            &active.label(),
            Point::new(22, 202),
            state.display.detail_style(),
        )
        .draw_ellipsized(display, 436)?;
        Text::new(
            state.audio.alarm_label(),
            Point::new(22, 240),
            state.display.detail_style(),
        )
        .draw_ellipsized(display, 436)?;
        draw_action(display, 318, "稍后提醒", alarms.selected == 0, body)?;
        draw_action(display, 386, "关闭提醒", alarms.selected == 1, body)?;
        Text::new(
            &format!("稍后提醒间隔：{} 分钟", alarms.snooze_minutes),
            Point::new(22, 490),
            state.display.detail_style(),
        )
        .draw_ellipsized(display, 436)?;
        draw_footer(
            display,
            state.display,
            "上/下拨选择  中键执行  短按BOOT返回",
        )?;
        return Ok(());
    }

    if let Some(editor) = alarms.editor.as_ref() {
        Text::new("临时编辑", Point::new(22, 158), heading).draw(display)?;
        Text::new(
            &format!("闹钟：{}", editor.draft.name),
            Point::new(22, 194),
            body,
        )
        .draw(display)?;
        draw_editor_row(
            display,
            238,
            "小时",
            &format!("{:02}", editor.draft.hour),
            editor.field_index == 0,
            body,
        )?;
        draw_editor_row(
            display,
            294,
            "分钟",
            &format!("{:02}", editor.draft.minute),
            editor.field_index == 1,
            body,
        )?;
        draw_editor_row(
            display,
            350,
            "启用",
            editor.draft.status_label(),
            editor.field_index == 2,
            body,
        )?;
        draw_editor_row(
            display,
            406,
            "模式",
            match editor.draft.schedule {
                crate::alarm::AlarmScheduleKind::Recurring { .. } => "重复",
                crate::alarm::AlarmScheduleKind::OneTime { .. } => "单次",
            },
            editor.field_index == 3,
            body,
        )?;
        draw_editor_row(
            display,
            462,
            "星期 / 日期",
            &editor.draft.schedule.compact_label(),
            editor.field_index == 4,
            body,
        )?;
        draw_action(display, 548, "保存本次修改", editor.field_index == 5, body)?;
        Text::new("编辑 ALARMS.TXT 可永久保存。", Point::new(22, 632), body).draw(display)?;
        draw_footer(
            display,
            state.display,
            "上/下拨修改  中键下一项  短按BOOT返回",
        )?;
        return Ok(());
    }

    Text::new("已配置的提醒", Point::new(22, 158), heading).draw(display)?;
    Text::new(
        &format!("下次：{next}"),
        Point::new(22, 198),
        state.display.detail_style(),
    )
    .draw_ellipsized(display, 436)?;
    Text::new(
        &format!("配置：{ALARMS_CONFIG_PATH}"),
        Point::new(22, 234),
        state.display.detail_style(),
    )
    .draw_ellipsized(display, 436)?;

    if alarms.alarms.is_empty() {
        Text::new(
            "未加载闹钟计划。",
            Point::new(22, 298),
            state.display.detail_style(),
        )
        .draw(display)?;
        Text::new(
            "请在 ALARMS.TXT 添加闹钟。",
            Point::new(22, 338),
            state.display.detail_style(),
        )
        .draw(display)?;
    } else {
        for (index, alarm) in alarms.alarms.iter().take(6).enumerate() {
            draw_alarm_row(
                display,
                264 + index as i32 * 62,
                alarm,
                alarms.selected == index,
                body,
            )?;
        }
    }

    if alarms.error.is_some() {
        Text::new(
            "配置读取失败，请检查 ALARMS.TXT。",
            Point::new(22, 674),
            state.display.detail_style(),
        )
        .draw_ellipsized(display, 436)?;
    }
    draw_footer(
        display,
        state.display,
        "上/下拨选择  中键编辑  短按BOOT返回",
    )?;
    Ok(())
}

fn draw_alarm_row(
    display: &mut OrientedFrameBuffer<'_>,
    top: i32,
    alarm: &crate::alarm::AlarmDefinition,
    selected: bool,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    let style = style.row_compact();
    let baseline = top + (52 + i32::from(style.glyph_height())) / 2 - 1;
    let border = if selected {
        PrimitiveStyle::with_stroke(BinaryColor::On, 4)
    } else {
        PrimitiveStyle::with_stroke(BinaryColor::On, 1)
    };
    Rectangle::new(Point::new(22, top), Size::new(436, 52))
        .into_styled(border)
        .draw(display)?;
    Text::new(
        if selected { ">" } else { " " },
        Point::new(36, baseline),
        style,
    )
    .draw_ellipsized(display, 20)?;
    Text::new(&alarm.name, Point::new(58, baseline), style).draw_ellipsized(display, 126)?;
    Text::new(&alarm.time_label(), Point::new(190, baseline), style)
        .draw_ellipsized(display, 68)?;
    Text::new(
        &alarm.schedule.compact_label(),
        Point::new(264, baseline),
        style,
    )
    .draw_ellipsized(display, 120)?;
    Text::new(alarm.status_label(), Point::new(392, baseline), style)
        .draw_ellipsized(display, 64)?;
    Ok(())
}

fn draw_editor_row(
    display: &mut OrientedFrameBuffer<'_>,
    top: i32,
    label: &str,
    value: &str,
    selected: bool,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    let style = style.row_compact();
    let baseline = top + (46 + i32::from(style.glyph_height())) / 2 - 1;
    let border = if selected {
        PrimitiveStyle::with_stroke(BinaryColor::On, 4)
    } else {
        PrimitiveStyle::with_stroke(BinaryColor::On, 1)
    };
    Rectangle::new(Point::new(22, top), Size::new(436, 46))
        .into_styled(border)
        .draw(display)?;
    Text::new(
        if selected { ">" } else { " " },
        Point::new(38, baseline),
        style,
    )
    .draw_ellipsized(display, 24)?;
    Text::new(label, Point::new(68, baseline), style).draw_ellipsized(display, 160)?;
    Text::new(value, Point::new(248, baseline), style).draw_ellipsized(display, 208)?;
    Ok(())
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
    use super::render_alarms;
    use crate::{app::AppState, framebuffer::FrameBuffer, orientation::OrientedFrameBuffer};

    #[test]
    fn alarms_screen_renders_without_loaded_configuration() {
        let mut frame = FrameBuffer::new_white();
        let mut display = OrientedFrameBuffer::new(&mut frame, Default::default());
        render_alarms(&mut display, &AppState::default()).unwrap();
    }
}
