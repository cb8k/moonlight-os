//! Size-aware text rows and controls shared by nested UI pages.

use core::convert::Infallible;

use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{Drawable, Point, Primitive, Size},
    primitives::{PrimitiveStyle, Rectangle},
};

use crate::{
    app::typography::{Text, UiTextStyle},
    orientation::OrientedFrameBuffer,
};

const CONTENT_LEFT: i32 = 22;
const CONTENT_RIGHT: i32 = 458;
const LABEL_WIDTH: i32 = 156;
const VALUE_GAP: i32 = 16;

/// Draw one aligned label/value row with a shared compact strike and explicit
/// column bounds. This prevents long labels and values from painting over one
/// another on large profiles.
pub fn draw_key_value(
    display: &mut OrientedFrameBuffer<'_>,
    baseline: i32,
    label: &str,
    value: &str,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    let row_style = style.row_compact();
    let value_x = CONTENT_LEFT + LABEL_WIDTH + VALUE_GAP;
    let value_width = CONTENT_RIGHT - value_x;
    Text::new(label, Point::new(CONTENT_LEFT, baseline), row_style)
        .draw_ellipsized(display, LABEL_WIDTH)?;
    Text::new(value, Point::new(value_x, baseline), row_style)
        .draw_ellipsized(display, value_width)?;
    Ok(())
}

/// Draw a vertically centered selectable row. The text strike is capped to the
/// compact row profile so the glyph stays inside its border.
pub fn draw_action_button(
    display: &mut OrientedFrameBuffer<'_>,
    top: i32,
    height: u32,
    label: &str,
    selected: bool,
    style: UiTextStyle,
) -> Result<(), Infallible> {
    let row_style = style.row_compact();
    let height_i32 = height as i32;
    let baseline = top + (height_i32 + i32::from(row_style.glyph_height())) / 2 - 1;
    let border = if selected {
        PrimitiveStyle::with_stroke(BinaryColor::On, 4)
    } else {
        PrimitiveStyle::with_stroke(BinaryColor::On, 1)
    };
    Rectangle::new(Point::new(CONTENT_LEFT, top), Size::new(436, height))
        .into_styled(border)
        .draw(display)?;
    Text::new(
        if selected { ">" } else { " " },
        Point::new(CONTENT_LEFT + 16, baseline),
        row_style,
    )
    .draw_ellipsized(display, 24)?;
    Text::new(label, Point::new(CONTENT_LEFT + 46, baseline), row_style)
        .draw_ellipsized(display, 370)?;
    Ok(())
}
