//! SDMMC read-only file-browser screen.

use core::convert::Infallible;

use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{Drawable, Point, Primitive, Size},
    primitives::{PrimitiveStyle, Rectangle},
};

use crate::app::typography::Text;

use crate::{
    app::{
        state::AppState,
        widgets::{
            footer::draw_footer,
            header::draw_header,
            status_row::{draw_status_row, status_row_bottom, StatusRow},
        },
    },
    orientation::OrientedFrameBuffer,
    storage::{FilePreview, StorageSnapshot},
};

/// Draw the read-only SDMMC browser or the bounded text-preview panel.
pub fn render_files(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let storage = &state.storage;
    if let Some(preview) = &storage.preview {
        return render_preview(display, state, storage, preview);
    }

    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let detail = state.display.detail_style();
    let path = truncate_label(&storage.current_path, 18);
    let page = storage.page_label();

    draw_header(display, state.display, "文件管理", "TF 卡只读浏览")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: storage.status_label(),
            middle: &path,
            right: &page,
        },
    )?;

    Text::new("目录", Point::new(22, 152), heading).draw(display)?;
    if storage.error.is_some() {
        Text::new(
            "目录读取失败，请检查 TF 卡并重试。",
            Point::new(22, 180),
            body,
        )
        .draw(display)?;
    } else if storage.scan.retained_entries == 0 {
        // Keep the notice below the heading's descender at every font profile.
        let notice_y = 180.max(152 + i32::from(body.line_height()));
        Text::new("TF 卡中没有文件或目录。", Point::new(22, notice_y), body).draw(display)?;
    } else {
        let notice_y = 180.max(152 + i32::from(body.line_height()));
        Text::new(
            "先显示目录，再显示文件；此页不会写入。",
            Point::new(22, notice_y),
            body,
        )
        .draw(display)?;
    }

    // Each row carries a name and a badge; derive the row height from those two
    // strikes so 7 rows still fit between the notice and the footer at 40 px.
    let name_style = heading.row_compact();
    let badge_style = detail.row_compact();
    let name_height = i32::from(name_style.glyph_height());
    let badge_height = i32::from(badge_style.glyph_height());
    let row_height = name_height + badge_height + 6;
    let row_step = row_height + 6;

    let selected_on_page = storage.selected_on_page();
    for (index, entry) in storage.visible_entries().iter().enumerate() {
        let top = 210 + (index as i32 * row_step);
        let selected = index == selected_on_page;
        let outline = if selected {
            PrimitiveStyle::with_stroke(BinaryColor::On, 3)
        } else {
            PrimitiveStyle::with_stroke(BinaryColor::On, 1)
        };
        Rectangle::new(Point::new(22, top), Size::new(436, row_height as u32))
            .into_styled(outline)
            .draw(display)?;
        let name_y = top + 3 + name_height;
        Text::new(
            if selected { ">" } else { " " },
            Point::new(36, name_y),
            name_style,
        )
        .draw(display)?;
        Text::new(&truncate_label(&entry.name, 29), Point::new(62, name_y), name_style)
            .draw(display)?;
        Text::new(
            entry.kind.badge(),
            Point::new(62, name_y + 3 + badge_height),
            badge_style,
        )
        .draw(display)?;
        Text::new(&entry.size_label(), Point::new(382, name_y), badge_style).draw(display)?;
    }

    draw_footer(
        display,
        state.display,
        "上/下拨移动  中键打开  短按BOOT返回",
    )?;
    Ok(())
}

fn render_preview(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
    storage: &StorageSnapshot,
    preview: &FilePreview,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let detail = state.display.detail_style();
    let path = truncate_label(&storage.current_path, 18);
    let mode = if preview.binary {
        "二进制"
    } else {
        "文本"
    };

    draw_header(display, state.display, "文件预览", "限长只读预览")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: mode,
            middle: &path,
            right: if preview.truncated {
                "截断"
            } else {
                "完整"
            },
        },
    )?;
    let heading_y =
        158.max(status_row_bottom(state.display) + i32::from(heading.glyph_height()) + 8);
    let description_style = body.row_compact();
    let description_y = heading_y + i32::from(heading.glyph_height()) + 8;
    Text::new(&preview.name, Point::new(22, heading_y), heading).draw_ellipsized(display, 436)?;
    Text::new(
        if preview.binary {
            "二进制内容不在此处显示。"
        } else if preview.truncated {
            "最多预览 384 字节，文件不会修改。"
        } else {
            "文本预览，文件不会修改。"
        },
        Point::new(22, description_y),
        description_style,
    )
    .draw_ellipsized(display, 436)?;

    let panel_top = description_y + i32::from(description_style.glyph_height()) + 12;
    let panel_bottom = 722;
    let panel_height = (panel_bottom - panel_top).max(1) as u32;
    Rectangle::new(Point::new(22, panel_top), Size::new(436, panel_height))
        .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
        .draw(display)?;
    let first_baseline = panel_top + i32::from(detail.glyph_height()) + 4;
    let line_step = i32::from(detail.glyph_height()) + 4;
    let visible_lines = ((panel_bottom - first_baseline) / line_step + 1).clamp(1, 18) as usize;
    for (index, line) in preview.display_lines(visible_lines, 52).iter().enumerate() {
        Text::new(
            line,
            Point::new(34, first_baseline + index as i32 * line_step),
            detail,
        )
        .draw_ellipsized(display, 408)?;
    }

    draw_footer(display, state.display, "中键关闭  短按BOOT返回")?;
    Ok(())
}

fn truncate_label(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.into();
    }
    let mut output: String = value.chars().take(max_chars.saturating_sub(3)).collect();
    output.push_str("...");
    output
}
