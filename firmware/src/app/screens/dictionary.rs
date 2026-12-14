//! Native rotary-first Dictionary screen backed by the Rustmix X4 prefix pack.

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
    dictionary::{DictionaryUiState, DICTIONARY_KEY_ROWS, DICTIONARY_SHARD_MAX_BYTES},
    orientation::OrientedFrameBuffer,
};

pub fn render_dictionary(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let dictionary = &state.dictionary;
    let body = state.display.body_style();
    let heading = state.display.heading_style();
    let detail = state.display.detail_style();
    let query = if dictionary.query.is_empty() {
        "_".into()
    } else if dictionary.wildcard {
        format!("{}*", dictionary.query)
    } else {
        dictionary.query.clone()
    };
    let shard_label = dictionary
        .current_match()
        .map_or_else(|| "INDEX.TXT".into(), |item| item.shard.clone());
    let mode = if dictionary.wildcard {
        "前缀"
    } else {
        "精确"
    };

    draw_header(display, state.display, "词典", "X4 前缀分片词库")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: if dictionary.pack_ready {
                "就绪"
            } else {
                "TF 卡词库"
            },
            middle: &shard_label,
            right: dictionary.navigation_mode_label(),
        },
    )?;

    Text::new("搜索", Point::new(22, 158), heading).draw(display)?;
    Rectangle::new(Point::new(22, 176), Size::new(436, 52))
        .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 2))
        .draw(display)?;
    let control_style = body.row_compact();
    let query_baseline = 176 + (52 + i32::from(control_style.glyph_height())) / 2 - 1;
    Text::new(&query, Point::new(38, query_baseline), control_style)
        .draw_ellipsized(display, 404)?;
    Text::new(
        &truncate(&dictionary.message, 48),
        Point::new(22, 258),
        control_style,
    )
    .draw_ellipsized(display, 310)?;
    Text::new(
        &format!("{mode}查询"),
        Point::new(350, 258),
        detail.row_compact(),
    )
    .draw_ellipsized(display, 108)?;

    Rectangle::new(Point::new(22, 278), Size::new(436, 190))
        .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
        .draw(display)?;
    if let Some(result) = dictionary.current_match() {
        Text::new(&result.word, Point::new(38, 316), heading.row_compact())
            .draw_ellipsized(display, 286)?;
        Text::new(
            &dictionary.match_label(),
            Point::new(342, 316),
            body.row_compact(),
        )
        .draw_ellipsized(display, 100)?;
        Text::new(
            &result.definition,
            Point::new(38, 352),
            detail.row_compact(),
        )
        .draw_wrapped(display, 396, 4)?;
    } else {
        Text::new("离线本地查询", Point::new(38, 322), heading.row_compact()).draw(display)?;
        Text::new(
            "读取 /RUSTMIX/APPS/DICT",
            Point::new(38, 362),
            control_style,
        )
        .draw_ellipsized(display, 392)?;
        Text::new(
            &format!("分片读取上限：{} KiB", DICTIONARY_SHARD_MAX_BYTES / 1024),
            Point::new(38, 402),
            control_style,
        )
        .draw_ellipsized(display, 392)?;
    }

    draw_keyboard(display, dictionary, body, heading)?;
    draw_footer(
        display,
        state.display,
        "上/下拨移动  中键输入  短按BOOT返回",
    )?;
    Ok(())
}

fn draw_keyboard(
    display: &mut OrientedFrameBuffer<'_>,
    dictionary: &DictionaryUiState,
    body: crate::app::typography::UiTextStyle,
    heading: crate::app::typography::UiTextStyle,
) -> Result<(), Infallible> {
    for (row_index, row) in DICTIONARY_KEY_ROWS.iter().enumerate() {
        for (column_index, label) in row.iter().enumerate() {
            let display_label = match *label {
                "DEL" => "删除",
                "CLR" => "清空",
                "GO" => "查询",
                value => value,
            };
            let index = row_index * 6 + column_index;
            let left = 22 + column_index as i32 * 73;
            let top = 486 + row_index as i32 * 48;
            let selected = dictionary.selected_key_index() == index;
            Rectangle::new(Point::new(left, top), Size::new(68, 40))
                .into_styled(PrimitiveStyle::with_stroke(
                    BinaryColor::On,
                    if selected { 3 } else { 1 },
                ))
                .draw(display)?;
            let style = if selected { heading } else { body }.row_compact();
            let width = style.text_width(display_label).min(60);
            Text::new(
                display_label,
                Point::new(
                    left + ((68 - width) / 2),
                    top + (40 + i32::from(style.glyph_height())) / 2 - 1,
                ),
                style,
            )
            .draw_ellipsized(display, 60)?;
        }
    }
    Ok(())
}

fn truncate(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.into();
    }
    let mut output: String = value.chars().take(max_chars.saturating_sub(3)).collect();
    output.push_str("...");
    output
}

#[cfg(test)]
mod tests {
    use super::render_dictionary;
    use crate::{app::AppState, framebuffer::FrameBuffer, orientation::OrientedFrameBuffer};

    #[test]
    fn dictionary_screen_renders_without_sd_pack() {
        let mut frame = FrameBuffer::new_white();
        let mut display = OrientedFrameBuffer::new(&mut frame, Default::default());
        render_dictionary(&mut display, &AppState::default()).unwrap();
    }
}
