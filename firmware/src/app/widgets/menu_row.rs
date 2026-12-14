//! Reusable category and settings menu row.

use core::convert::Infallible;

use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{Drawable, Point, Primitive, Size},
    primitives::{PrimitiveStyle, Rectangle},
};

use crate::{
    app::{display::DisplayPreferences, menu::MenuEntry, typography::Text},
    orientation::OrientedFrameBuffer,
};

pub fn draw_menu_row(
    display: &mut OrientedFrameBuffer<'_>,
    top: i32,
    entry: MenuEntry,
    selected: bool,
    preferences: DisplayPreferences,
) -> Result<(), Infallible> {
    let border = if selected {
        PrimitiveStyle::with_stroke(BinaryColor::On, 4)
    } else {
        PrimitiveStyle::with_stroke(BinaryColor::On, 1)
    };
    let heading = preferences.navigation_style();
    let body = preferences.body_style();
    let line_height = i32::from(heading.glyph_height().max(body.glyph_height()));
    let row_height = menu_row_height(preferences);
    let title_baseline = top + 4 + line_height;
    let subtitle_baseline = title_baseline + line_height + 5;

    Rectangle::new(Point::new(22, top), Size::new(436, row_height as u32))
        .into_styled(border)
        .draw(display)?;
    Text::new(
        if selected { ">" } else { " " },
        Point::new(34, title_baseline),
        body,
    )
    .draw(display)?;
    Text::new(entry.label, Point::new(56, title_baseline), heading)
        .draw_ellipsized(display, 300)?;
    Text::new(entry.subtitle, Point::new(56, subtitle_baseline), body)
        .draw_ellipsized(display, 286)?;
    Text::new(entry.badge, Point::new(358, subtitle_baseline), body)
        .draw_ellipsized(display, 92)?;
    Ok(())
}

/// Two-line category row sized from the largest text strike it contains.
#[must_use]
pub fn menu_row_height(preferences: DisplayPreferences) -> i32 {
    2 * i32::from(
        preferences
            .heading_style()
            .glyph_height()
            .max(preferences.body_style().glyph_height()),
    ) + 16
}

/// Vertical pitch includes a clear gap between neighboring row borders.
#[must_use]
pub fn menu_row_step(preferences: DisplayPreferences) -> i32 {
    menu_row_height(preferences) + 8
}
