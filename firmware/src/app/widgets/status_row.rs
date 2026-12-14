//! Compact reusable shell status row.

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

use super::header::header_height;

/// Product status labels rendered directly below the header.
pub struct StatusRow<'a> {
    pub left: &'a str,
    pub middle: &'a str,
    pub right: &'a str,
}

/// Draw a three-part status strip.
pub fn draw_status_row(
    display: &mut OrientedFrameBuffer<'_>,
    preferences: DisplayPreferences,
    status: StatusRow<'_>,
) -> Result<(), Infallible> {
    let outline = PrimitiveStyle::with_stroke(BinaryColor::On, 1);
    let body = preferences.status_style();

    let top = status_row_top(preferences);
    let text_height = i32::from(body.glyph_height());
    let height = text_height + 8;
    let baseline = top + (height + text_height) / 2 - 1;
    Rectangle::new(Point::new(14, top), Size::new(452, height as u32))
        .into_styled(outline)
        .draw(display)?;
    Text::new(status.left, Point::new(24, baseline), body).draw_ellipsized(display, 148)?;
    Text::new(status.middle, Point::new(176, baseline), body).draw_ellipsized(display, 178)?;
    Text::new(status.right, Point::new(358, baseline), body).draw_ellipsized(display, 104)?;
    Ok(())
}

/// Top edge of the shared status strip.
#[must_use]
pub fn status_row_top(preferences: DisplayPreferences) -> i32 {
    header_height(preferences) as i32 + 2
}

/// First baseline-safe position below the shared status strip.
#[must_use]
pub fn status_row_bottom(preferences: DisplayPreferences) -> i32 {
    status_row_top(preferences) + i32::from(preferences.status_style().glyph_height()) + 8
}
