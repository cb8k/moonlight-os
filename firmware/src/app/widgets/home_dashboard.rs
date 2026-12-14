//! Home-only Chinese dashboard chrome for the product landing page.

use core::convert::Infallible;

use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{Drawable, Point, Primitive, Size},
    primitives::{PrimitiveStyle, PrimitiveStyleBuilder, Rectangle},
};

use crate::{
    app::{
        display::{DisplayPreferences, UiFontSize},
        menu::MenuEntry,
        typography::{Text, UiTextRole},
    },
    orientation::OrientedFrameBuffer,
};

/// Product-facing values shown above the five main category cards.
pub struct HomeDashboardStrip<'a> {
    pub date: &'a str,
    pub time: &'a str,
    pub weather: &'a str,
    pub battery: &'a str,
    pub wifi: &'a str,
}

/// Draw the Chinese-first Home header without milestone or developer copy.
pub fn draw_home_header(
    display: &mut OrientedFrameBuffer<'_>,
    preferences: DisplayPreferences,
) -> Result<(), Infallible> {
    let black = PrimitiveStyle::with_fill(BinaryColor::On);
    let title = preferences.text_style(UiTextRole::Large, BinaryColor::Off);

    Rectangle::new(Point::new(0, 0), Size::new(480, 66))
        .into_styled(black)
        .draw(display)?;
    Text::new("月见", Point::new(18, 44), title).draw(display)?;
    Ok(())
}

/// Draw date/time and the user-relevant weather, battery and Wi-Fi summary.
pub fn draw_home_dashboard_strip(
    display: &mut OrientedFrameBuffer<'_>,
    preferences: DisplayPreferences,
    strip: HomeDashboardStrip<'_>,
) -> Result<(), Infallible> {
    let divider = PrimitiveStyle::with_fill(BinaryColor::On);
    let body = preferences.body_style();
    let detail = preferences.detail_style();
    let clock =
        preferences.text_style_for(UiFontSize::ExtraLarge, UiTextRole::Large, BinaryColor::On);

    Text::new(strip.date, Point::new(22, 111), body).draw_ellipsized(display, 430)?;
    Text::new(strip.time, Point::new(18, 184), clock).draw_ellipsized(display, 220)?;
    Text::new(strip.weather, Point::new(260, 178), body).draw_ellipsized(display, 196)?;
    Rectangle::new(Point::new(18, 210), Size::new(444, 1))
        .into_styled(divider)
        .draw(display)?;
    Text::new(strip.battery, Point::new(22, 245), detail).draw_ellipsized(display, 190)?;
    Text::new(strip.wifi, Point::new(232, 245), detail).draw_ellipsized(display, 230)?;
    Ok(())
}

/// Draw the fixed dark Home action bar. Home intentionally omits Back because
/// it is the hierarchy root.
pub fn draw_home_footer(
    display: &mut OrientedFrameBuffer<'_>,
    preferences: DisplayPreferences,
) -> Result<(), Infallible> {
    let black = PrimitiveStyleBuilder::new()
        .fill_color(BinaryColor::On)
        .build();
    let body = preferences.text_style(UiTextRole::Detail, BinaryColor::Off);

    Rectangle::new(Point::new(0, 744), Size::new(480, 56))
        .into_styled(black)
        .draw(display)?;
    Text::new("上/下翻页  中键打开", Point::new(18, 781), body).draw(display)?;
    Ok(())
}

/// Draw the featured Moonlight voice and productivity entry on Dashboard home.
pub fn draw_home_feature_card(
    display: &mut OrientedFrameBuffer<'_>,
    preferences: DisplayPreferences,
    entry: MenuEntry,
    selected: bool,
) -> Result<(), Infallible> {
    let ink = if selected {
        BinaryColor::Off
    } else {
        BinaryColor::On
    };
    let style = PrimitiveStyleBuilder::new()
        .stroke_color(BinaryColor::On)
        .stroke_width(if selected { 2 } else { 1 })
        .fill_color(if selected {
            BinaryColor::On
        } else {
            BinaryColor::Off
        })
        .build();
    Rectangle::new(Point::new(18, 276), Size::new(444, 104))
        .into_styled(style)
        .draw(display)?;

    let title = preferences.text_style_for(UiFontSize::Large, UiTextRole::Large, ink);
    let body = preferences.text_style(UiTextRole::Body, ink);
    Text::new(if selected { ">" } else { " " }, Point::new(31, 336), body).draw(display)?;
    Text::new(entry.label, Point::new(54, 336), title).draw_ellipsized(display, 294)?;
    // The subtitle sits under the title baseline; at 40 px the fixed 369 would
    // push it into the title descenders.
    let subtitle_y = (336 + i32::from(body.glyph_height())).min(376);
    Text::new(entry.subtitle, Point::new(40, subtitle_y), body).draw_ellipsized(display, 390)?;
    Text::new(entry.badge, Point::new(386, 336), body).draw_ellipsized(display, 66)?;
    Ok(())
}

/// Draw a compact shortcut tile for one Moonlight product feature.
pub fn draw_home_shortcut(
    display: &mut OrientedFrameBuffer<'_>,
    preferences: DisplayPreferences,
    entry: MenuEntry,
    left: i32,
    top: i32,
    selected: bool,
) -> Result<(), Infallible> {
    let ink = if selected {
        BinaryColor::Off
    } else {
        BinaryColor::On
    };
    let style = PrimitiveStyleBuilder::new()
        .stroke_color(BinaryColor::On)
        .stroke_width(if selected { 2 } else { 1 })
        .fill_color(if selected {
            BinaryColor::On
        } else {
            BinaryColor::Off
        })
        .build();
    Rectangle::new(Point::new(left, top), Size::new(444, 76))
        .into_styled(style)
        .draw(display)?;

    let title = preferences.text_style_for(UiFontSize::Large, UiTextRole::Heading, ink);
    let body = preferences.text_style(UiTextRole::Detail, ink);
    Text::new(entry.label, Point::new(left + 20, top + 34), title).draw_ellipsized(display, 270)?;
    Text::new(entry.subtitle, Point::new(left + 20, top + 66), body)
        .draw_ellipsized(display, 330)?;
    Text::new(entry.badge, Point::new(left + 370, top + 66), body).draw_ellipsized(display, 62)?;

    if selected {
        Rectangle::new(Point::new(left + 424, top + 2), Size::new(14, 4))
            .into_styled(PrimitiveStyle::with_fill(ink))
            .draw(display)?;
    }
    Ok(())
}
