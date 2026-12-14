//! Reusable black product header.

use core::convert::Infallible;

use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{Drawable, Point, Primitive, Size},
    primitives::{PrimitiveStyle, Rectangle},
};

use crate::{
    app::{display::DisplayPreferences, typography::Text},
    orientation::OrientedFrameBuffer,
};

/// Draw the product header shared by every portrait screen.
pub fn draw_header(
    display: &mut OrientedFrameBuffer<'_>,
    preferences: DisplayPreferences,
    title: &str,
    subtitle: &str,
) -> Result<(), Infallible> {
    let black = PrimitiveStyle::with_fill(BinaryColor::On);
    let title_style = preferences.header_title_style();
    let subtitle_style = preferences.header_subtitle_style();
    let title_height = i32::from(title_style.glyph_height());
    let subtitle_height = i32::from(subtitle_style.glyph_height());
    let height = header_height(preferences);
    let title_y = 6 + title_height;
    let subtitle_y = title_y + 4 + subtitle_height;
    Rectangle::new(Point::new(0, 0), Size::new(480, height))
        .into_styled(black)
        .draw(display)?;
    Text::new(title, Point::new(18, title_y), title_style).draw_ellipsized(display, 444)?;
    Text::new(subtitle, Point::new(18, subtitle_y), subtitle_style)
        .draw_ellipsized(display, 444)?;
    Ok(())
}

/// Height reserved by the shared header for the selected title and compact
/// subtitle styles.
#[must_use]
pub fn header_height(preferences: DisplayPreferences) -> u32 {
    let title_height = u32::from(preferences.header_title_style().glyph_height());
    let subtitle_height = u32::from(preferences.header_subtitle_style().glyph_height());
    (title_height + subtitle_height + 14).max(70)
}
