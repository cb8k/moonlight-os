//! Generic category list screen with bounded paging.

use core::convert::Infallible;

use embedded_graphics::prelude::Point;

use crate::app::typography::Text;

use crate::{
    app::{
        menu::{category_entries, CATEGORY_PAGE_SIZE},
        state::AppState,
        widgets::{
            footer::draw_footer,
            header::draw_header,
            menu_row::{draw_menu_row, menu_row_step},
            status_row::{draw_status_row, status_row_bottom, StatusRow},
        },
    },
    orientation::OrientedFrameBuffer,
};

pub fn render_category(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let route = state.active_route();
    let entries = category_entries(route);
    let selected = state.category_selection(route);
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let heading_y = status_row_bottom(state.display) + i32::from(heading.glyph_height()) + 8;
    let subtitle_y = heading_y + i32::from(heading.glyph_height()) + 8;
    let rows_top = subtitle_y + 8;
    let rows_step = menu_row_step(state.display);
    let rows_bottom = if state.display.font_size == crate::app::display::UiFontSize::ExtraLarge {
        737
    } else {
        745
    };
    let visible_rows = ((rows_bottom - rows_top + 8) / rows_step).max(1) as usize;
    let page_size = visible_rows.min(CATEGORY_PAGE_SIZE);
    let page_start = (selected / page_size) * page_size;
    let pages = entries.len().max(1).div_ceil(page_size);
    let page = format!("{}/{}", (page_start / page_size) + 1, pages);
    let title = route.label().to_ascii_uppercase();

    draw_header(display, state.display, &title, "分类菜单")?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: "分类",
            middle: &format!("{} 项", entries.len()),
            right: &page,
        },
    )?;
    Text::new("选择一项", Point::new(22, heading_y), heading).draw(display)?;
    Text::new("短按 BOOT 返回。", Point::new(22, subtitle_y), body)
        .draw_ellipsized(display, 436)?;

    for (visible_index, entry) in entries
        .iter()
        .copied()
        .skip(page_start)
        .take(page_size)
        .enumerate()
    {
        draw_menu_row(
            display,
            rows_top + visible_index as i32 * rows_step,
            entry,
            page_start + visible_index == selected,
            state.display,
        )?;
    }

    draw_footer(
        display,
        state.display,
        "上/下拨移动  中键打开  短按BOOT返回",
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::render_category;
    use crate::{
        app::{display::UiFontSize, router::ScreenRoute, state::AppState},
        framebuffer::FrameBuffer,
        orientation::OrientedFrameBuffer,
    };

    #[test]
    fn settings_category_reflows_for_every_font_profile() {
        for font_size in [
            UiFontSize::Small,
            UiFontSize::Medium,
            UiFontSize::Large,
            UiFontSize::ExtraLarge,
        ] {
            let mut state = AppState::default();
            state.display.font_size = font_size;
            state.router.navigate_to(ScreenRoute::Settings);
            let mut frame = FrameBuffer::new_white();
            let mut display = OrientedFrameBuffer::new(&mut frame, Default::default());
            render_category(&mut display, &state).unwrap();
        }
    }
}
