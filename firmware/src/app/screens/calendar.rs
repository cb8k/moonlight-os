//! Native RTC-localized Calendar with X4-compatible U.S. and personal events.

use core::convert::Infallible;

use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{Drawable, Point, Primitive, Size},
    primitives::{PrimitiveStyle, PrimitiveStyleBuilder, Rectangle},
};

use crate::{
    app::{
        state::AppState,
        typography::{Text, UiTextRole, UiTextStyle},
        widgets::{
            footer::draw_footer,
            header::draw_header,
            rows::draw_key_value,
            status_row::{draw_status_row, StatusRow},
        },
    },
    calendar::{
        compact_text, days_in_month, weekday, CalendarDate, CalendarEvent, CalendarEventKind,
        CALENDAR_EDITOR_KEY_ROWS,
    },
    orientation::OrientedFrameBuffer,
};

const GRID_LEFT: i32 = 26;
const GRID_TOP: i32 = 264;
const CELL_WIDTH: i32 = 61;
const CELL_HEIGHT: i32 = 48;
const AGENDA_SUMMARY_TOP: i32 = 190;
const AGENDA_SUMMARY_HEIGHT: u32 = 94;
const AGENDA_STATUS_BASELINE: i32 = 218;
const AGENDA_NOTICE_BASELINE: i32 = 242;
const AGENDA_RANGE_BASELINE: i32 = 266;
const AGENDA_FIRST_ROW_TOP: i32 = 300;
const AGENDA_ROW_STEP: i32 = 60;
const AGENDA_ROW_HEIGHT: u32 = 54;
const AGENDA_FOOTER_HINT: &str = "上/下拨移动  中键打开  短按BOOT返回";
const CALENDAR_EDITOR_FOOTER_HINT: &str = "拨轮移动  中键输入  短按BOOT返回";
const WEEKDAY_LABELS: [&str; 7] = ["周日", "周一", "周二", "周三", "周四", "周五", "周六"];
/// Single-character fallback used when the cell is narrower than the full label.
const WEEKDAY_SHORT_LABELS: [&str; 7] = ["日", "一", "二", "三", "四", "五", "六"];
const MONTH_LABELS: [&str; 12] = [
    "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月", "12月",
];

/// Render the RTC-localized monthly Calendar page with compact event markers.
pub fn render_calendar(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let cursor = state.calendar.cursor;
    let month = format!("{}年{}", cursor.year, month_label(cursor.month));
    let month_year = month;
    let selected = selected_date_label(cursor);
    let today = state
        .board
        .rtc
        .map(|rtc| CalendarDate::from_rtc(state.regional.localize_rtc(rtc)));

    draw_header(display, state.display, "日历", "节日参考与日程")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: state.calendar.mode.label(),
            middle: &month_year,
            right: "本地时钟",
        },
    )?;

    Text::new(
        &month_year,
        Point::new(24, 172),
        state.display.heading_style(),
    )
    .draw(display)?;
    Text::new(
        "中键切换按日 / 按月。",
        Point::new(24, 212),
        state.display.detail_style(),
    )
    .draw_ellipsized(display, 432)?;

    // The weekday header shares the month grid's column pitch, so the label has
    // to be measured against the cell instead of assuming two glyphs fit. At the
    // 40 px profile "周日" is 64 px wide and the cell is 61 px: fall back to the
    // single-character form and centre it rather than letting the columns collide.
    let weekday_style = state.display.detail_style();
    let column_pitch = CELL_WIDTH - 4;
    for (column, label) in WEEKDAY_LABELS.iter().enumerate() {
        let wide = weekday_style.text_width(label);
        let (text, width) = if wide <= column_pitch {
            (*label, wide)
        } else {
            let short = WEEKDAY_SHORT_LABELS[column];
            (short, weekday_style.text_width(short))
        };
        let x = GRID_LEFT + column as i32 * CELL_WIDTH + (CELL_WIDTH - width) / 2;
        Text::new(text, Point::new(x, 252), weekday_style)
            .draw_ellipsized(display, column_pitch)?;
    }

    draw_month_grid(display, state, cursor, today)?;

    // Three lines live inside a fixed 112 px panel: use the compact strides so
    // the 40 px profile still fits instead of pushing the summary into the value.
    const PANEL_TOP: i32 = 584;
    const PANEL_HEIGHT: i32 = 112;
    Rectangle::new(Point::new(22, PANEL_TOP), Size::new(436, PANEL_HEIGHT as u32))
        .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
        .draw(display)?;
    let selected_label_style = state.display.detail_style().row_compact();
    let selected_value_style = state.display.heading_style().row_compact();
    let summary_style = state.display.body_style().row_compact();
    let selected_label_y = PANEL_TOP + 8 + i32::from(selected_label_style.glyph_height());
    let selected_value_y = selected_label_y + 8 + i32::from(selected_value_style.glyph_height());
    let summary_y = selected_value_y + 6 + i32::from(summary_style.glyph_height());
    let status_y = PANEL_TOP + PANEL_HEIGHT + 6 + i32::from(state.display.detail_style().glyph_height());
    Text::new(
        "所选日期",
        Point::new(40, selected_label_y),
        selected_label_style,
    )
    .draw(display)?;
    Text::new(
        &selected,
        Point::new(40, selected_value_y),
        selected_value_style,
    )
    .draw(display)?;
    Text::new(
        &state.calendar.selected_day_summary(),
        Point::new(40, summary_y),
        summary_style,
    )
    .draw(display)?;
    Text::new(
        &state.calendar.catalog.status_label(),
        Point::new(24, status_y),
        state.display.detail_style(),
    )
    .draw(display)?;

    draw_footer(
        display,
        state.display,
        "上/下拨移动  中键切换模式  短按BOOT返回",
    )?;
    Ok(())
}

/// Render the selected-day scrollable agenda.
pub fn render_calendar_agenda(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let date = selected_date_label(state.calendar.cursor);
    let events = state.calendar.selected_day_events();
    let count = agenda_event_count_label(events.len());
    draw_header(display, state.display, "日历", "当日日程")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: "日程",
            middle: &count,
            right: "节日 + 个人",
        },
    )?;
    Text::new(&date, Point::new(22, 172), state.display.heading_style()).draw(display)?;
    Rectangle::new(
        Point::new(22, AGENDA_SUMMARY_TOP),
        Size::new(436, AGENDA_SUMMARY_HEIGHT),
    )
    .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
    .draw(display)?;
    Text::new(
        &compact_text(&state.calendar.catalog.status_label(), 54),
        Point::new(34, AGENDA_STATUS_BASELINE),
        state.display.detail_style(),
    )
    .draw(display)?;
    Text::new(
        &compact_text(&state.calendar.notice, 54),
        Point::new(34, AGENDA_NOTICE_BASELINE),
        state.display.detail_style(),
    )
    .draw(display)?;
    let visible = state.calendar.agenda_visible_range();
    Text::new(
        &agenda_visible_range_label(events.len(), &visible),
        Point::new(34, AGENDA_RANGE_BASELINE),
        state.display.detail_style(),
    )
    .draw(display)?;

    if events.is_empty() {
        Rectangle::new(Point::new(22, AGENDA_FIRST_ROW_TOP), Size::new(436, 118))
            .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
            .draw(display)?;
        Text::new(
            "所选日期没有日程。",
            Point::new(44, AGENDA_FIRST_ROW_TOP + 58),
            state.display.body_style(),
        )
        .draw(display)?;
    } else {
        for (visible_index, event_index) in visible.enumerate() {
            let event = events[event_index];
            let selected = event_index == state.calendar.agenda_selected;
            draw_agenda_row(
                display,
                state,
                AGENDA_FIRST_ROW_TOP + visible_index as i32 * AGENDA_ROW_STEP,
                event,
                selected,
            )?;
        }
    }

    draw_footer(display, state.display, AGENDA_FOOTER_HINT)?;
    Ok(())
}

/// Render one personal or read-only U.S. calendar event.
pub fn render_calendar_event_details(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let Some(event) = state.calendar.selected_agenda_event() else {
        draw_header(display, state.display, "日历事项", "安全详情")?;
        draw_status_row(
            display,
            state.display,
            StatusRow {
                left: "日程",
                middle: "无事项",
                right: "安全回退",
            },
        )?;
        Text::new(
            "未选择日历事项。",
            Point::new(22, 230),
            state.display.body_style(),
        )
        .draw(display)?;
        draw_footer(display, state.display, "短按BOOT返回")?;
        return Ok(());
    };

    let personal = event.kind == CalendarEventKind::Personal;
    draw_header(
        display,
        state.display,
        "日历事项",
        if personal {
            "个人事项"
        } else {
            "只读节日"
        },
    )?;
    let date = selected_date_label(event.date);
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: event.kind.label(),
            middle: &date,
            right: if personal { "可编辑" } else { "只读" },
        },
    )?;
    Text::new(
        &event.title,
        Point::new(22, 176),
        state.display.heading_style(),
    )
    .draw_ellipsized(display, 436)?;
    detail_line(
        display,
        230,
        "来源",
        event.kind.source_file(),
        state.display.body_style(),
    )?;
    detail_line(
        display,
        274,
        "类别",
        event.kind.label(),
        state.display.body_style(),
    )?;
    detail_line(display, 318, "日期", &date, state.display.body_style())?;
    Rectangle::new(Point::new(22, 350), Size::new(436, 148))
        .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
        .draw(display)?;
    Text::new("详情", Point::new(40, 386), state.display.detail_style()).draw(display)?;
    draw_wrapped_detail(display, state, &event.detail, 40, 434)?;

    if personal {
        for (index, label) in ["编辑个人事项", "删除个人事项", "返回日程"]
            .iter()
            .enumerate()
        {
            draw_action_row(
                display,
                state,
                526 + index as i32 * 54,
                label,
                index == state.calendar.details_action_selected,
            )?;
        }
        Text::new(
            "仅个人 EVENTS.TXT 条目可修改。",
            Point::new(22, 714),
            state.display.detail_style(),
        )
        .draw(display)?;
        draw_footer(
            display,
            state.display,
            "上/下拨移动  中键操作  短按BOOT返回",
        )?;
    } else {
        Text::new(
            "美国节日数据只读。",
            Point::new(22, 572),
            state.display.body_style(),
        )
        .draw(display)?;
        draw_footer(display, state.display, "短按BOOT返回")?;
    }
    Ok(())
}

/// Render create/edit personal-event keyboard screen.
pub fn render_calendar_event_editor(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let Some(editor) = state.calendar.editor.as_ref() else {
        draw_header(display, state.display, "日历编辑", "安全回退")?;
        Text::new(
            "当前没有打开个人事项编辑器。",
            Point::new(22, 220),
            state.display.body_style(),
        )
        .draw(display)?;
        draw_footer(display, state.display, "短按BOOT返回")?;
        return Ok(());
    };
    let date = calendar_editor_status_date_label(editor.date);
    draw_header(display, state.display, "日历编辑", editor.mode.label())?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: editor.active_field.label(),
            middle: &date,
            right: editor.navigation_mode_label(),
        },
    )?;
    Text::new("标题", Point::new(22, 170), state.display.body_style()).draw(display)?;
    Rectangle::new(Point::new(22, 184), Size::new(436, 46))
        .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
        .draw(display)?;
    let title_style = state.display.body_style().row_compact();
    let title_baseline = 184 + (46 + i32::from(title_style.glyph_height())) / 2 - 1;
    Text::new(
        &truncate_or_placeholder(&editor.title, "_", 44),
        Point::new(34, title_baseline),
        title_style,
    )
    .draw_ellipsized(display, 408)?;
    Text::new("详情", Point::new(22, 260), state.display.body_style()).draw(display)?;
    Rectangle::new(Point::new(22, 274), Size::new(436, 58))
        .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
        .draw(display)?;
    let detail_style = state.display.detail_style().row_compact();
    let detail_baseline = 274 + (58 + i32::from(detail_style.glyph_height())) / 2 - 1;
    Text::new(
        &truncate_or_placeholder(&editor.detail, "_", 50),
        Point::new(34, detail_baseline),
        detail_style,
    )
    .draw_ellipsized(display, 408)?;
    Text::new(
        &compact_text(&editor.message, 56),
        Point::new(22, 360),
        state.display.detail_style(),
    )
    .draw(display)?;
    draw_editor_keyboard(display, state)?;
    draw_footer(display, state.display, CALENDAR_EDITOR_FOOTER_HINT)?;
    Ok(())
}

/// Render explicit delete confirmation for one personal row.
pub fn render_calendar_delete_confirmation(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    draw_header(
        display,
        state.display,
        "删除此日历事项？",
        "个人 EVENTS.TXT 条目",
    )?;
    let title = state
        .calendar
        .selected_agenda_event()
        .map_or("未选择事项", |event| event.title.as_str());
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: "确认",
            middle: "仅限个人事项",
            right: "安全写入",
        },
    )?;
    Text::new(
        &compact_text(title, 36),
        Point::new(22, 206),
        state.display.heading_style(),
    )
    .draw(display)?;
    Text::new(
        "美国节日数据不会被修改。",
        Point::new(22, 254),
        state.display.body_style(),
    )
    .draw(display)?;
    for (index, label) in ["取消", "永久删除"].iter().enumerate() {
        draw_action_row(
            display,
            state,
            332 + index as i32 * 64,
            label,
            index == state.calendar.delete_confirmation_selected,
        )?;
    }
    draw_footer(
        display,
        state.display,
        "上/下拨移动  中键确认  短按BOOT返回",
    )?;
    Ok(())
}

fn draw_month_grid(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
    cursor: CalendarDate,
    today: Option<CalendarDate>,
) -> Result<(), Infallible> {
    let first_weekday = usize::from(weekday(cursor.year, cursor.month, 1));
    let month_days = days_in_month(cursor.year, cursor.month);

    for day in 1..=month_days {
        let index = first_weekday + usize::from(day - 1);
        let column = (index % 7) as i32;
        let row = (index / 7) as i32;
        let left = GRID_LEFT + column * CELL_WIDTH;
        let top = GRID_TOP + row * CELL_HEIGHT;
        let cell_date = CalendarDate {
            year: cursor.year,
            month: cursor.month,
            day,
        };
        let is_selected = cell_date == cursor;
        let is_today = today.is_some_and(|value| value == cell_date);
        let has_event = state.calendar.event_count_for_date(cell_date) > 0;
        let border = PrimitiveStyleBuilder::new()
            .stroke_color(BinaryColor::On)
            .stroke_width(if is_selected { 3 } else { 1 })
            .fill_color(if is_selected {
                BinaryColor::On
            } else {
                BinaryColor::Off
            })
            .build();
        let ink = if is_selected {
            BinaryColor::Off
        } else {
            BinaryColor::On
        };

        Rectangle::new(Point::new(left, top), Size::new(54, 40))
            .into_styled(border)
            .draw(display)?;
        Text::new(
            &format!("{day:>2}"),
            Point::new(left + 14, top + 28),
            state.display.text_style(UiTextRole::Body, ink),
        )
        .draw(display)?;
        if is_today {
            Rectangle::new(Point::new(left + 43, top + 6), Size::new(5, 5))
                .into_styled(PrimitiveStyle::with_fill(ink))
                .draw(display)?;
        }
        if has_event {
            Rectangle::new(Point::new(left + 6, top + 31), Size::new(10, 3))
                .into_styled(PrimitiveStyle::with_fill(ink))
                .draw(display)?;
        }
    }
    Ok(())
}

fn draw_agenda_row(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
    top: i32,
    event: &CalendarEvent,
    selected: bool,
) -> Result<(), Infallible> {
    let box_style = if selected {
        PrimitiveStyle::with_fill(BinaryColor::On)
    } else {
        PrimitiveStyle::with_stroke(BinaryColor::On, 1)
    };
    let ink = if selected {
        BinaryColor::Off
    } else {
        BinaryColor::On
    };
    Rectangle::new(Point::new(22, top), Size::new(436, AGENDA_ROW_HEIGHT))
        .into_styled(box_style)
        .draw(display)?;
    Text::new(
        event.kind.label(),
        Point::new(36, top + 22),
        state.display.text_style(UiTextRole::Detail, ink),
    )
    .draw(display)?;
    Text::new(
        &compact_text(&event.title, 31),
        Point::new(112, top + 32),
        state.display.text_style(UiTextRole::Body, ink),
    )
    .draw(display)?;
    Ok(())
}

fn agenda_event_count_label(event_count: usize) -> String {
    if event_count == 1 {
        "1 项日程".into()
    } else {
        format!("{event_count} 项日程")
    }
}

fn agenda_visible_range_label(event_count: usize, visible: &core::ops::Range<usize>) -> String {
    if event_count == 0 {
        "显示 0 / 0".into()
    } else {
        format!("显示 {}-{} / {event_count}", visible.start + 1, visible.end)
    }
}

fn detail_line(
    display: &mut OrientedFrameBuffer<'_>,
    y: i32,
    label: &str,
    value: &str,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    draw_key_value(display, y, label, value, style)
}

fn draw_wrapped_detail(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
    detail: &str,
    left: i32,
    first_baseline: i32,
) -> Result<(), Infallible> {
    let text = if detail.is_empty() {
        "没有补充说明。"
    } else {
        detail
    };
    Text::new(
        text,
        Point::new(left, first_baseline),
        state.display.body_style(),
    )
    .draw_wrapped(display, 396, 2)?;
    Ok(())
}

fn draw_action_row(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
    top: i32,
    label: &str,
    selected: bool,
) -> Result<(), Infallible> {
    let style = if selected {
        PrimitiveStyle::with_fill(BinaryColor::On)
    } else {
        PrimitiveStyle::with_stroke(BinaryColor::On, 1)
    };
    let ink = if selected {
        BinaryColor::Off
    } else {
        BinaryColor::On
    };
    Rectangle::new(Point::new(22, top), Size::new(436, 42))
        .into_styled(style)
        .draw(display)?;
    let text_style = state
        .display
        .text_style(UiTextRole::Body, ink)
        .row_compact();
    let baseline = top + (42 + i32::from(text_style.glyph_height())) / 2 - 1;
    Text::new(label, Point::new(40, baseline), text_style).draw_ellipsized(display, 398)?;
    Ok(())
}

fn draw_editor_keyboard(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let editor = state
        .calendar
        .editor
        .as_ref()
        .expect("editor checked before keyboard");
    for (row_index, row) in CALENDAR_EDITOR_KEY_ROWS.iter().enumerate() {
        for (column_index, label) in row.iter().enumerate() {
            let display_label = match *label {
                "SP" => "空格",
                "DEL" => "删除",
                "FIELD" => "字段",
                "SAVE" => "保存",
                "CANCEL" => "取消",
                value => value,
            };
            let index = row_index * 7 + column_index;
            let left = 22 + column_index as i32 * 62;
            let top = 390 + row_index as i32 * 54;
            let selected = editor.selected_key_index() == index;
            Rectangle::new(Point::new(left, top), Size::new(58, 46))
                .into_styled(PrimitiveStyle::with_stroke(
                    BinaryColor::On,
                    if selected { 3 } else { 1 },
                ))
                .draw(display)?;
            let key_style = state.display.detail_style().row_compact();
            let text_width = key_style.text_width(display_label).min(50);
            Text::new(
                display_label,
                Point::new(
                    left + ((58 - text_width) / 2),
                    top + (46 + i32::from(key_style.glyph_height())) / 2 - 1,
                ),
                key_style,
            )
            .draw_ellipsized(display, 50)?;
        }
    }
    Ok(())
}

fn truncate_or_placeholder(value: &str, placeholder: &str, max_chars: usize) -> String {
    if value.is_empty() {
        placeholder.into()
    } else {
        compact_text(value, max_chars)
    }
}

fn month_label(month: u8) -> &'static str {
    month
        .checked_sub(1)
        .and_then(|index| MONTH_LABELS.get(usize::from(index)))
        .copied()
        .unwrap_or("未知")
}

fn calendar_editor_status_date_label(date: CalendarDate) -> String {
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day)
}

fn selected_date_label(date: CalendarDate) -> String {
    const WEEKDAYS: [&str; 7] = [
        "星期日",
        "星期一",
        "星期二",
        "星期三",
        "星期四",
        "星期五",
        "星期六",
    ];
    let weekday = WEEKDAYS
        .get(usize::from(date.weekday()))
        .copied()
        .unwrap_or("未知");
    format!("{}月{}日 {weekday}", date.month, date.day)
}

#[cfg(test)]
mod tests {
    use super::{
        agenda_event_count_label, agenda_visible_range_label, calendar_editor_status_date_label,
        month_label, selected_date_label, AGENDA_FIRST_ROW_TOP, AGENDA_FOOTER_HINT,
        AGENDA_RANGE_BASELINE, AGENDA_ROW_HEIGHT, AGENDA_ROW_STEP, CALENDAR_EDITOR_FOOTER_HINT,
    };
    use crate::{
        app::AppState,
        calendar::{CalendarDate, CALENDAR_AGENDA_VISIBLE_ROWS},
        framebuffer::FrameBuffer,
        orientation::OrientedFrameBuffer,
    };

    #[test]
    fn renders_readable_selected_date() {
        let date = CalendarDate::new(2026, 6, 4).unwrap();
        assert_eq!(month_label(6), "6月");
        assert_eq!(selected_date_label(date), "6月4日 星期四");
    }

    #[test]
    fn editor_and_delete_confirmation_render_without_sd_card() {
        let mut state = AppState::default();
        state.calendar.begin_create_personal();
        let mut frame = FrameBuffer::new_white();
        let mut display = OrientedFrameBuffer::new(&mut frame, Default::default());
        super::render_calendar_event_editor(&mut display, &state).unwrap();
        super::render_calendar_delete_confirmation(&mut display, &state).unwrap();
    }

    #[test]
    fn editor_status_date_and_footer_fit_the_shared_status_strip() {
        let date = CalendarDate::new(2026, 6, 6).unwrap();
        assert_eq!(calendar_editor_status_date_label(date), "2026-06-06");
        assert!(calendar_editor_status_date_label(date).chars().count() <= 10);
        assert_eq!(
            CALENDAR_EDITOR_FOOTER_HINT,
            "拨轮移动  中键输入  短按BOOT返回"
        );
        assert!(CALENDAR_EDITOR_FOOTER_HINT.chars().count() <= 40);
    }

    #[test]
    fn agenda_labels_use_singular_plural_and_safe_vertical_bounds() {
        assert_eq!(agenda_event_count_label(0), "0 项日程");
        assert_eq!(agenda_event_count_label(1), "1 项日程");
        assert_eq!(agenda_event_count_label(2), "2 项日程");
        assert_eq!(agenda_visible_range_label(0, &(0..0)), "显示 0 / 0");
        assert_eq!(agenda_visible_range_label(1, &(0..1)), "显示 1-1 / 1");
        assert!(AGENDA_RANGE_BASELINE < AGENDA_FIRST_ROW_TOP);
        let last_row_bottom = AGENDA_FIRST_ROW_TOP
            + (CALENDAR_AGENDA_VISIBLE_ROWS as i32 - 1) * AGENDA_ROW_STEP
            + AGENDA_ROW_HEIGHT as i32;
        assert!(last_row_bottom < 746);
    }

    #[test]
    fn agenda_footer_hint_is_compact_for_the_e_paper_width() {
        assert_eq!(AGENDA_FOOTER_HINT, "上/下拨移动  中键打开  短按BOOT返回");
        assert!(AGENDA_FOOTER_HINT.chars().count() <= 40);
    }
}
