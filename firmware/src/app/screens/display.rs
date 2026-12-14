//! Persistent global user-interface appearance settings.

use core::convert::Infallible;

use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{Drawable, Point, Primitive, Size},
    primitives::{PrimitiveStyle, Rectangle},
};

use crate::app::typography::{Text, UiTextRole, UiTextStyle};

use crate::{
    app::display::UiFontSize,
    app::{
        state::AppState,
        widgets::{
            footer::draw_footer,
            header::draw_header,
            status_row::{draw_status_row, StatusRow},
        },
    },
    orientation::OrientedFrameBuffer,
};

pub fn render_display(
    display: &mut OrientedFrameBuffer<'_>,
    state: &AppState,
) -> Result<(), Infallible> {
    let heading = state.display.heading_style();
    let body = state.display.body_style();
    let prefs = state.display;

    draw_header(
        display,
        state.display,
        "外观与主题",
        "屏幕主题、字体与首页样式",
    )?;
    draw_status_row(
        display,
        state.display,
        StatusRow {
            left: prefs.theme.label(),
            middle: prefs.font_pack_label(&state.font_pack_catalog),
            right: prefs.font_size.label(),
        },
    )?;

    let (
        heading_y,
        first_row_y,
        second_row_y,
        third_row_y,
        fourth_row_y,
        fifth_row_y,
        row_height,
        preview_heading_y,
        preview_top,
        preview_height,
        preview_lines,
    ) = match prefs.font_size {
        UiFontSize::Small => (
            136,
            154,
            208,
            262,
            316,
            370,
            49,
            433,
            451,
            222,
            [484, 536, 588],
        ),
        UiFontSize::Medium => (
            144,
            162,
            216,
            270,
            324,
            378,
            49,
            441,
            459,
            214,
            [491, 543, 595],
        ),
        UiFontSize::Large => (
            154,
            174,
            228,
            282,
            336,
            390,
            50,
            457,
            475,
            196,
            [507, 556, 605],
        ),
        UiFontSize::ExtraLarge => (
            174,
            196,
            254,
            312,
            370,
            428,
            54,
            499,
            517,
            178,
            [548, 596, 644],
        ),
    };
    // The preview block must clear the last setting row: keep the table for the
    // row rhythm, but push the preview down by whatever the heading needs.
    let table_preview_heading_y = preview_heading_y;
    let preview_heading_y = table_preview_heading_y.max(
        fifth_row_y + row_height + i32::from(heading.glyph_height()) + 6,
    );
    let preview_shift = preview_heading_y - table_preview_heading_y;
    let preview_top = preview_top + preview_shift;
    let preview_lines = [
        preview_lines[0] + preview_shift,
        preview_lines[1] + preview_shift,
        preview_lines[2] + preview_shift,
    ];

    Text::new("月见主题设置", Point::new(22, heading_y), heading).draw(display)?;

    draw_setting_row(
        display,
        first_row_y,
        row_height,
        "屏幕主题",
        prefs.theme.label(),
        state.display_action_selected == 0,
        body,
    )?;
    draw_setting_row(
        display,
        second_row_y,
        row_height,
        "界面字体",
        prefs.font_family_label(),
        state.display_action_selected == 1,
        body,
    )?;
    draw_setting_row(
        display,
        third_row_y,
        row_height,
        "中文字库",
        prefs.font_pack_label(&state.font_pack_catalog),
        state.display_action_selected == 2,
        body,
    )?;
    draw_setting_row(
        display,
        fourth_row_y,
        row_height,
        "界面字号",
        prefs.font_size.label(),
        state.display_action_selected == 3,
        body,
    )?;
    draw_setting_row(
        display,
        fifth_row_y,
        row_height,
        "首页样式",
        prefs.home_layout.label(),
        state.display_action_selected == 4,
        body,
    )?;

    Text::new("中文字库预览", Point::new(22, preview_heading_y), heading).draw(display)?;
    Rectangle::new(Point::new(22, preview_top), Size::new(436, preview_height))
        .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On, 1))
        .draw(display)?;
    Text::new(
        "中：月见 123 Wi-Fi",
        Point::new(44, preview_lines[0]),
        prefs.text_style_for(UiFontSize::Medium, UiTextRole::Body, BinaryColor::On),
    )
    .draw(display)?;
    Text::new(
        "大：月见 123 Wi-Fi",
        Point::new(44, preview_lines[1]),
        prefs.text_style_for(UiFontSize::Large, UiTextRole::Body, BinaryColor::On),
    )
    .draw(display)?;
    Text::new(
        "特大：月见 123 Wi-Fi",
        Point::new(44, preview_lines[2]),
        prefs.text_style_for(UiFontSize::ExtraLarge, UiTextRole::Body, BinaryColor::On),
    )
    .draw(display)?;

    draw_footer(display, state.display, "拨轮移动  中键确认  短按 BOOT 返回")?;
    Ok(())
}

fn draw_setting_row(
    display: &mut OrientedFrameBuffer<'_>,
    top: i32,
    height: i32,
    label: &str,
    value: &str,
    selected: bool,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    let style = style.row_compact();
    let baseline = top + (height + i32::from(style.glyph_height())) / 2 - 1;
    let border = if selected {
        PrimitiveStyle::with_stroke(BinaryColor::On, 4)
    } else {
        PrimitiveStyle::with_stroke(BinaryColor::On, 1)
    };
    Rectangle::new(Point::new(22, top), Size::new(436, height as u32))
        .into_styled(border)
        .draw(display)?;
    Text::new(
        if selected { ">" } else { " " },
        Point::new(38, baseline),
        style,
    )
    .draw_ellipsized(display, 24)?;
    Text::new(label, Point::new(68, baseline), style).draw_ellipsized(display, 180)?;
    Text::new(value, Point::new(258, baseline), style).draw_ellipsized(display, 200)?;
    Ok(())
}
