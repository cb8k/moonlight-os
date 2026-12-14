//! Global user-interface typography for RustMix Wave.
//!
//! UI text uses pre-rasterized 1-bpp glyph atlases derived from Inter,
//! Atkinson Hyperlegible and Noto Sans SC. Interface roles share regular body
//! faces; size profiles control the visible scale without bold variants.

use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{DrawTarget, Pixel, Point},
};
use std::{io, path::Path};

use super::display::{
    DisplayPreferences, UiFontFamily, UiFontPackChoice, UiFontPackName, UiFontSize,
};

mod assets;
mod cjk_assets;
mod font_pack;

/// Scan the removable font directory for complete, valid CJK font packages.
pub fn scan_font_packs(root: &Path) -> io::Result<Vec<UiFontPackChoice>> {
    font_pack::scan(root)
}

/// One rasterized printable-ASCII glyph relative to its text baseline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Glyph {
    pub offset: u32,
    pub width: u8,
    pub height: u8,
    pub advance: u8,
    pub left: i8,
    pub top: i8,
}

/// One complete printable-ASCII bitmap-font strike.
#[derive(Clone, Copy, Debug)]
pub struct BitmapFont {
    pub glyphs: &'static [Glyph; 95],
    pub bitmap: &'static [u8],
    pub line_height: u8,
}

impl BitmapFont {
    #[must_use]
    fn glyph(self, character: char) -> Glyph {
        let code = character as u32;
        let index = if (32..=126).contains(&code) {
            (code - 32) as usize
        } else {
            ('?' as usize) - 32
        };
        self.glyphs[index]
    }
}

#[derive(Clone, Copy)]
struct GlyphBitmap {
    glyph: Glyph,
    source_glyph: Glyph,
    bitmap: GlyphBitmapSource,
}

#[derive(Clone, Copy)]
enum GlyphBitmapSource {
    Static(&'static [u8]),
    FontPack {
        pack: UiFontPackName,
        index: usize,
        pixel_size: u8,
    },
}

/// Semantic UI text role. A size profile selects the concrete raster strike.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UiTextRole {
    /// Dense diagnostics, paths and compact values. Still larger than v0.13.1.
    Detail,
    /// Standard labels, descriptions, header subtitles and footers.
    Body,
    /// Menu titles, section headings and selected-row emphasis.
    Heading,
    /// Product titles and large sensor values.
    Large,
}

/// Half-open clipping rectangle for bounded text drawing.
///
/// Reader pages use this guard so body glyphs cannot cross the shared body
/// viewport even when a proportional bitmap strike contains a wide glyph.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TextBounds {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl TextBounds {
    #[must_use]
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    #[must_use]
    pub const fn width(self) -> i32 {
        self.right - self.left
    }

    #[must_use]
    const fn contains(self, point: Point) -> bool {
        point.x >= self.left && point.x < self.right && point.y >= self.top && point.y < self.bottom
    }
}

/// Transparent UI text style used by the firmware-local bitmap renderer.
#[derive(Clone, Copy, Debug)]
pub struct UiTextStyle {
    font: &'static BitmapFont,
    color: BinaryColor,
    line_height: u8,
    cjk_size: u8,
    latin_scale_numerator: u8,
    custom_font_pack: Option<UiFontPackName>,
}

impl UiTextStyle {
    #[must_use]
    pub const fn new(font: &'static BitmapFont, color: BinaryColor) -> Self {
        let line_height = if font.line_height < 20 {
            20
        } else {
            font.line_height
        };
        Self {
            font,
            color,
            line_height,
            cjk_size: 20,
            latin_scale_numerator: 4,
            custom_font_pack: None,
        }
    }

    const fn with_custom_font_pack(mut self, pack: UiFontPackName) -> Self {
        self.custom_font_pack = Some(pack);
        self
    }

    const fn with_builtin_cjk(mut self) -> Self {
        self.custom_font_pack = None;
        self
    }

    const fn with_cjk_size(mut self, size: u8) -> Self {
        self.cjk_size = size;
        self.line_height = if self.font.line_height < size {
            size
        } else {
            self.font.line_height
        };
        self
    }

    const fn with_latin_scale(mut self, numerator: u8) -> Self {
        self.latin_scale_numerator = numerator;
        self
    }

    #[must_use]
    pub const fn line_height(self) -> u8 {
        self.line_height
    }

    /// Height of a full-width CJK glyph in the selected raster strike.
    #[must_use]
    pub const fn glyph_height(self) -> u8 {
        self.cjk_size
    }

    /// Return a compact but readable strike for dense controls and key/value
    /// rows. Dense layouts must follow the selected profile without letting a
    /// 32-40 px glyph collide with the fixed row rhythm used by those screens.
    #[must_use]
    pub const fn row_compact(self) -> Self {
        match self.cjk_size {
            32 => self.with_cjk_size(26).with_latin_scale(4),
            40 => self.with_cjk_size(32).with_latin_scale(5),
            _ => self,
        }
    }

    fn glyph_bitmap(self, character: char) -> GlyphBitmap {
        let codepoint = character as u32;
        if (32..=126).contains(&codepoint) {
            let source_glyph = self.font.glyph(character);
            let glyph = scale_glyph(source_glyph, self.latin_scale_numerator);
            return GlyphBitmap {
                glyph,
                source_glyph,
                bitmap: GlyphBitmapSource::Static(self.font.bitmap),
            };
        }

        let Ok(index) = cjk_assets::CODEPOINTS.binary_search(&codepoint) else {
            return GlyphBitmap {
                glyph: scale_glyph(self.font.glyph('?'), self.latin_scale_numerator),
                source_glyph: self.font.glyph('?'),
                bitmap: GlyphBitmapSource::Static(self.font.bitmap),
            };
        };

        let size = self.cjk_size;
        let (builtin_bitmap, builtin_source_size) = match size {
            20 => (cjk_assets::BITMAP_32, 32),
            26 | 32 => (cjk_assets::BITMAP_32, 32),
            40 => (cjk_assets::BITMAP_40, 40),
            _ => unreachable!("unsupported generated CJK strike"),
        };
        let (bitmap, source_size, offset) = match self.custom_font_pack {
            Some(pack) => (
                GlyphBitmapSource::FontPack {
                    pack,
                    index,
                    pixel_size: size,
                },
                size,
                0,
            ),
            None => {
                let stride = usize::from(builtin_source_size).div_ceil(8);
                let offset = index * stride * usize::from(builtin_source_size);
                (
                    GlyphBitmapSource::Static(builtin_bitmap),
                    builtin_source_size,
                    offset,
                )
            }
        };
        let source_glyph = Glyph {
            offset: offset as u32,
            width: source_size,
            height: source_size,
            advance: source_size,
            left: 0,
            top: 1 - source_size as i8,
        };

        GlyphBitmap {
            glyph: Glyph {
                offset: offset as u32,
                width: size,
                height: size,
                advance: size,
                left: 0,
                top: 1 - size as i8,
            },
            source_glyph,
            bitmap,
        }
    }

    /// Measure mixed Latin and supported CJK text using the same fallback as
    /// drawing. Newline characters do not contribute to the line width.
    #[must_use]
    pub fn text_width(self, text: &str) -> i32 {
        text.chars()
            .filter(|character| *character != '\n')
            .map(|character| i32::from(self.glyph_bitmap(character).glyph.advance))
            .sum()
    }
}

/// Small drop-in drawable mirroring the `Text::new(...).draw(...)` call shape
/// used by the existing shell screens.
pub struct Text<'a> {
    text: &'a str,
    baseline: Point,
    style: UiTextStyle,
}

impl<'a> Text<'a> {
    #[must_use]
    pub const fn new(text: &'a str, baseline: Point, style: UiTextStyle) -> Self {
        Self {
            text,
            baseline,
            style,
        }
    }

    /// Draw transparent mixed Latin and CJK text with a printable-ASCII
    /// fallback for unsupported Unicode characters.
    pub fn draw<D>(&self, display: &mut D) -> Result<Point, D::Error>
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        self.draw_with_bounds(display, None)
    }

    /// Draw transparent text while discarding pixels outside one half-open
    /// viewport. The returned cursor still advances through the full string so
    /// callers can use this as a final rendering guard without altering source
    /// byte anchors or pagination state.
    pub fn draw_clipped<D>(&self, display: &mut D, bounds: TextBounds) -> Result<Point, D::Error>
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        self.draw_with_bounds(display, Some(bounds))
    }

    /// Draw a one-line label within a fixed width, adding an ellipsis at a
    /// character boundary when it does not fit. Multiline text keeps the
    /// normal drawing path so callers retain their explicit line layout.
    pub fn draw_ellipsized<D>(&self, display: &mut D, max_width: i32) -> Result<Point, D::Error>
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        if self.text.contains('\n') {
            return self.draw(display);
        }
        if max_width <= 0 {
            return Ok(self.baseline);
        }
        if self.style.text_width(self.text) <= max_width {
            return self.draw(display);
        }

        let ellipsis = "…";
        let ellipsis_width = self.style.text_width(ellipsis);
        if ellipsis_width > max_width {
            return Ok(self.baseline);
        }

        let prefix_limit = max_width - ellipsis_width;
        let mut prefix_end = 0;
        let mut prefix_width = 0;
        for (byte_index, character) in self.text.char_indices() {
            let advance = i32::from(self.style.glyph_bitmap(character).glyph.advance);
            if prefix_width + advance > prefix_limit {
                break;
            }
            prefix_width += advance;
            prefix_end = byte_index + character.len_utf8();
        }

        Text::new(&self.text[..prefix_end], self.baseline, self.style).draw(display)?;
        Text::new(
            ellipsis,
            Point::new(self.baseline.x + prefix_width, self.baseline.y),
            self.style,
        )
        .draw(display)
    }

    /// Wrap mixed Chinese and Latin text by rendered glyph width and draw at
    /// most `max_lines`. When content exceeds the viewport, the last visible
    /// line ends with an ellipsis.
    pub fn draw_wrapped<D>(
        &self,
        display: &mut D,
        max_width: i32,
        max_lines: usize,
    ) -> Result<Point, D::Error>
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        const MAX_LAYOUT_LINES: usize = 16;

        let line_limit = max_lines.min(MAX_LAYOUT_LINES);
        if max_width <= 0 || line_limit == 0 {
            return Ok(self.baseline);
        }

        let mut ranges = [(0usize, 0usize); MAX_LAYOUT_LINES];
        let mut line_count = 0;
        let mut line_start = 0;
        let mut line_width = 0;
        let mut truncated = false;

        for (byte_index, character) in self.text.char_indices() {
            if character == '\n' {
                if line_count == line_limit {
                    truncated = true;
                    break;
                }
                ranges[line_count] = (line_start, byte_index);
                line_count += 1;
                line_start = byte_index + character.len_utf8();
                line_width = 0;
                if line_count == line_limit && line_start < self.text.len() {
                    truncated = true;
                    break;
                }
                continue;
            }

            let advance = i32::from(self.style.glyph_bitmap(character).glyph.advance);
            if line_width > 0 && line_width + advance > max_width {
                ranges[line_count] = (line_start, byte_index);
                line_count += 1;
                if line_count == line_limit {
                    truncated = true;
                    break;
                }
                line_start = byte_index;
                line_width = 0;
            }

            if advance > max_width {
                ranges[line_count] = (byte_index, byte_index + character.len_utf8());
                line_count += 1;
                line_start = byte_index + character.len_utf8();
                line_width = 0;
                if line_count == line_limit {
                    truncated = line_start < self.text.len();
                    break;
                }
            } else {
                line_width += advance;
            }
        }

        if !truncated && (line_start < self.text.len() || line_count == 0) {
            if line_count < line_limit {
                ranges[line_count] = (line_start, self.text.len());
                line_count += 1;
            } else {
                truncated = true;
            }
        }
        if line_count == 0 {
            return Ok(self.baseline);
        }

        let line_step = i32::from(self.style.line_height) + 2;
        for (index, (start, end)) in ranges[..line_count].iter().copied().enumerate() {
            let baseline = Point::new(self.baseline.x, self.baseline.y + index as i32 * line_step);
            let bounds = TextBounds::new(
                self.baseline.x,
                baseline.y - i32::from(self.style.glyph_height()),
                self.baseline.x + max_width,
                baseline.y + 1,
            );
            let line = &self.text[start..end];
            if truncated && index + 1 == line_count {
                draw_ellipsized_line(display, line, baseline, self.style, max_width, bounds)?;
            } else {
                Text::new(line, baseline, self.style).draw_clipped(display, bounds)?;
            }
        }

        Ok(Point::new(
            self.baseline.x,
            self.baseline.y + line_count as i32 * line_step,
        ))
    }

    fn draw_with_bounds<D>(
        &self,
        display: &mut D,
        bounds: Option<TextBounds>,
    ) -> Result<Point, D::Error>
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        #[cfg(test)]
        audit::record(self.text, self.baseline, self.style);
        let start_x = self.baseline.x;
        let mut cursor = self.baseline;
        let mut pack_attempted = false;
        let mut pack_reader = None;
        let mut glyph_buffer = [0u8; 200];
        for character in self.text.chars() {
            if character == '\n' {
                cursor.x = start_x;
                cursor.y += i32::from(self.style.line_height);
                continue;
            }
            let glyph = self.style.glyph_bitmap(character);
            match glyph.bitmap {
                GlyphBitmapSource::Static(bitmap) => {
                    draw_glyph(display, cursor, glyph, bitmap, self.style.color, bounds)?;
                }
                GlyphBitmapSource::FontPack {
                    pack,
                    index,
                    pixel_size,
                } => {
                    if !pack_attempted {
                        pack_reader =
                            font_pack::FontPackReader::open(pack.as_str(), pixel_size).ok();
                        pack_attempted = true;
                    }
                    if let Some(reader) = pack_reader.as_mut() {
                        if let Ok(length) = reader.read_glyph(index, &mut glyph_buffer) {
                            let mut packed_glyph = glyph;
                            packed_glyph.source_glyph.offset = 0;
                            draw_glyph(
                                display,
                                cursor,
                                packed_glyph,
                                &glyph_buffer[..length],
                                self.style.color,
                                bounds,
                            )?;
                        } else {
                            let fallback = self.style.with_builtin_cjk().glyph_bitmap(character);
                            if let GlyphBitmapSource::Static(bitmap) = fallback.bitmap {
                                draw_glyph(
                                    display,
                                    cursor,
                                    fallback,
                                    bitmap,
                                    self.style.color,
                                    bounds,
                                )?;
                            }
                        }
                    } else {
                        let fallback = self.style.with_builtin_cjk().glyph_bitmap(character);
                        if let GlyphBitmapSource::Static(bitmap) = fallback.bitmap {
                            draw_glyph(
                                display,
                                cursor,
                                fallback,
                                bitmap,
                                self.style.color,
                                bounds,
                            )?;
                        }
                    }
                }
            }
            cursor.x += i32::from(glyph.glyph.advance);
        }
        Ok(cursor)
    }
}

fn draw_ellipsized_line<D>(
    display: &mut D,
    text: &str,
    baseline: Point,
    style: UiTextStyle,
    max_width: i32,
    bounds: TextBounds,
) -> Result<Point, D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let ellipsis = "…";
    let ellipsis_width = style.text_width(ellipsis);
    if ellipsis_width > max_width {
        return Text::new(text, baseline, style).draw_clipped(display, bounds);
    }

    let prefix_limit = max_width - ellipsis_width;
    let mut prefix_end = 0;
    let mut prefix_width = 0;
    for (byte_index, character) in text.char_indices() {
        let advance = i32::from(style.glyph_bitmap(character).glyph.advance);
        if prefix_width + advance > prefix_limit {
            break;
        }
        prefix_width += advance;
        prefix_end = byte_index + character.len_utf8();
    }

    Text::new(&text[..prefix_end], baseline, style).draw_clipped(display, bounds)?;
    Text::new(
        ellipsis,
        Point::new(baseline.x + prefix_width, baseline.y),
        style,
    )
    .draw_clipped(display, bounds)
}

fn draw_glyph<D>(
    display: &mut D,
    baseline: Point,
    asset: GlyphBitmap,
    bitmap: &[u8],
    color: BinaryColor,
    bounds: Option<TextBounds>,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let source_width = usize::from(asset.source_glyph.width);
    let source_height = usize::from(asset.source_glyph.height);
    let stride = source_width.div_ceil(8);
    let offset = asset.source_glyph.offset as usize;
    for row in 0..usize::from(asset.glyph.height) {
        for column in 0..usize::from(asset.glyph.width) {
            let source_row = row * source_height / usize::from(asset.glyph.height);
            let source_column = column * source_width / usize::from(asset.glyph.width);
            let byte = bitmap[offset + source_row * stride + source_column / 8];
            if byte & (0x80 >> (source_column % 8)) == 0 {
                continue;
            }
            let point = Point::new(
                baseline.x + i32::from(asset.glyph.left) + column as i32,
                baseline.y + i32::from(asset.glyph.top) + row as i32,
            );
            if bounds.is_none_or(|clip| clip.contains(point)) {
                display.draw_iter(core::iter::once(Pixel(point, color)))?;
            }
        }
    }
    Ok(())
}

const fn scale_glyph(mut glyph: Glyph, numerator: u8) -> Glyph {
    if numerator == 4 {
        return glyph;
    }
    glyph.width = scale_unsigned(glyph.width, numerator);
    glyph.height = scale_unsigned(glyph.height, numerator);
    glyph.advance = scale_unsigned(glyph.advance, numerator);
    glyph.left = scale_signed(glyph.left, numerator);
    glyph.top = scale_signed(glyph.top, numerator);
    glyph
}

const fn scale_unsigned(value: u8, numerator: u8) -> u8 {
    (value * numerator).div_ceil(4)
}

const fn scale_signed(value: i8, numerator: u8) -> i8 {
    if value < 0 {
        -(((-value) as u8 * numerator).div_ceil(4) as i8)
    } else {
        ((value as u8 * numerator).div_ceil(4)) as i8
    }
}

/// Resolve a firmware-local bitmap strike for one family, profile and role.
#[must_use]
pub const fn style_for(
    family: UiFontFamily,
    size: UiFontSize,
    role: UiTextRole,
    color: BinaryColor,
) -> UiTextStyle {
    use assets::*;
    use UiFontFamily::{AtkinsonHyperlegible, Inter};
    use UiFontSize::{ExtraLarge, Large, Medium, Small};

    // All interface roles use regular/medium body faces. The Latin bitmap is
    // enlarged slightly in the largest profile; Chinese uses matching 20/26/32
    // pixel advances so size changes are obvious throughout the shell.
    let font = match (family, size) {
        (Inter, Small) => &INTER_STANDARD_BODY,
        (Inter, Medium | Large | ExtraLarge) => &INTER_LARGE_BODY,
        (AtkinsonHyperlegible, Small) => &ATKINSON_STANDARD_BODY,
        (AtkinsonHyperlegible, Medium | Large | ExtraLarge) => &ATKINSON_LARGE_BODY,
    };
    let cjk_size = match (role, size) {
        (UiTextRole::Detail, Small) => 20,
        (UiTextRole::Detail, Medium | Large) => 26,
        (UiTextRole::Detail, ExtraLarge) => 32,
        (_, Small) => 20,
        (_, Medium) => 26,
        (_, Large) => 32,
        (_, ExtraLarge) => 40,
    };
    let latin_scale = match cjk_size {
        20 | 26 => 4,
        32 => 5,
        40 => 7,
        _ => 4,
    };
    UiTextStyle::new(font, color)
        .with_cjk_size(cjk_size)
        .with_latin_scale(latin_scale)
}

impl DisplayPreferences {
    #[must_use]
    pub const fn text_style(self, role: UiTextRole, color: BinaryColor) -> UiTextStyle {
        self.text_style_for(self.font_size, role, color)
    }

    #[must_use]
    pub const fn text_style_for(
        self,
        size: UiFontSize,
        role: UiTextRole,
        color: BinaryColor,
    ) -> UiTextStyle {
        let style = style_for(self.font_family, size, role, color);
        if self.font_pack.is_builtin() {
            style.with_builtin_cjk()
        } else {
            style.with_custom_font_pack(self.font_pack)
        }
    }

    #[must_use]
    pub const fn detail_style(self) -> UiTextStyle {
        self.text_style(UiTextRole::Detail, BinaryColor::On)
    }

    #[must_use]
    pub const fn body_style(self) -> UiTextStyle {
        self.text_style(UiTextRole::Body, BinaryColor::On)
    }

    #[must_use]
    pub const fn heading_style(self) -> UiTextStyle {
        self.text_style(UiTextRole::Heading, BinaryColor::On)
    }

    #[must_use]
    pub const fn large_style(self) -> UiTextStyle {
        self.text_style(UiTextRole::Large, BinaryColor::On)
    }

    #[must_use]
    pub const fn header_title_style(self) -> UiTextStyle {
        self.text_style(UiTextRole::Large, BinaryColor::Off)
    }

    #[must_use]
    pub const fn header_subtitle_style(self) -> UiTextStyle {
        self.shell_detail_style(BinaryColor::Off)
    }

    #[must_use]
    pub const fn status_style(self) -> UiTextStyle {
        self.shell_detail_style(BinaryColor::On)
    }

    #[must_use]
    pub const fn navigation_style(self) -> UiTextStyle {
        self.heading_style()
    }

    #[must_use]
    pub const fn footer_style(self) -> UiTextStyle {
        self.shell_detail_style(BinaryColor::On)
    }

    const fn shell_detail_style(self, color: BinaryColor) -> UiTextStyle {
        use UiFontSize::{ExtraLarge, Large};

        // Keep the shared shell compact so the content viewport stays clear
        // on every profile while the selected title and body size remain
        // visible in the page itself.
        let size = if matches!(self.font_size, ExtraLarge) {
            Large
        } else {
            self.font_size
        };
        self.text_style_for(size, UiTextRole::Detail, color)
    }
}

/// Test-only collector for drawn text runs.
///
/// Rendering tests can assert that no two labels collide at any font profile
/// instead of relying on a screenshot. Enabled only in `cfg(test)` builds.
#[cfg(test)]
pub mod audit {
    use std::sync::Mutex;

    use embedded_graphics::prelude::Point;

    use super::UiTextStyle;

    /// One drawn text run in logical (post-orientation) coordinates.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct TextRun {
        pub text: String,
        pub x: i32,
        pub y: i32,
        pub width: i32,
        pub height: i32,
    }

    impl TextRun {
        /// Half-open intersection test with a small tolerance so adjacent rows
        /// that share a one-pixel boundary are not reported as collisions.
        #[must_use]
        pub fn overlaps(&self, other: &Self) -> bool {
            const TOLERANCE: i32 = 1;
            self.x + TOLERANCE < other.x + other.width
                && other.x + TOLERANCE < self.x + self.width
                && self.y + TOLERANCE < other.y + other.height
                && other.y + TOLERANCE < self.y + self.height
        }
    }

    // Per-thread: cargo runs unit tests in parallel, and a shared buffer would
    // mix one test's labels into another's collision check.
    thread_local! {
        static RUNS: std::cell::RefCell<Vec<TextRun>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    /// Forget every run recorded so far.
    pub fn reset() {
        RUNS.with(|runs| runs.borrow_mut().clear());
    }

    /// Record one draw call.
    pub fn record(text: &str, baseline: Point, style: UiTextStyle) {
        // Whitespace-only runs are layout padding, not visible labels.
        if text.trim().is_empty() {
            return;
        }
        let width = style.text_width(text);
        if width <= 0 {
            return;
        }
        let height = i32::from(style.line_height());
        RUNS.with(|runs| runs.borrow_mut().push(TextRun {
            text: text.to_string(),
            x: baseline.x,
            y: baseline.y - height,
            width,
            height,
        }));
    }

    /// Snapshot of every run recorded since the last reset.
    #[must_use]
    pub fn runs() -> Vec<TextRun> {
        RUNS.with(|runs| runs.borrow().clone())
    }

    /// Pairs of runs that collide.
    #[must_use]
    pub fn collisions() -> Vec<(TextRun, TextRun)> {
        let runs = runs();
        let mut hits = Vec::new();
        for (index, left) in runs.iter().enumerate() {
            for right in &runs[index + 1..] {
                if left.overlaps(right) {
                    hits.push((left.clone(), right.clone()));
                }
            }
        }
        hits
    }
}

#[cfg(test)]
mod tests {
    use embedded_graphics::{mock_display::MockDisplay, pixelcolor::BinaryColor, prelude::Point};

    use super::{GlyphBitmapSource, Text, TextBounds};
    use crate::app::display::{DisplayPreferences, UiFontFamily, UiFontPackName, UiFontSize};

    #[test]
    fn renders_inter_standard_ascii_text() {
        let mut display = MockDisplay::<BinaryColor>::new();
        display.set_allow_overdraw(true);
        let style = DisplayPreferences {
            font_size: UiFontSize::Small,
            ..DisplayPreferences::default()
        }
        .body_style();
        // Keep the representative ASCII sample inside MockDisplay's
        // default 64 × 64 surface after the v0.13.2 readability scaling.
        let cursor = Text::new("RustMix", Point::new(0, 24), style)
            .draw(&mut display)
            .unwrap();
        assert!(cursor.x > 0);
    }

    #[test]
    fn clipped_text_guard_discards_pixels_outside_bounds() {
        let mut display = MockDisplay::<BinaryColor>::new();
        display.set_allow_overdraw(true);
        let style = DisplayPreferences::default().body_style();
        let cursor = Text::new("RustMix", Point::new(0, 24), style)
            .draw_clipped(&mut display, TextBounds::new(0, 0, 10, 64))
            .unwrap();
        assert!(cursor.x > 10);
    }

    #[test]
    fn wrapped_text_respects_width_and_adds_a_bounded_last_line() {
        let mut display = MockDisplay::<BinaryColor>::new();
        display.set_allow_overdraw(true);
        let style = DisplayPreferences {
            font_size: UiFontSize::Small,
            ..DisplayPreferences::default()
        }
        .body_style();
        let cursor = Text::new("这是用于验证换行宽度的中文文本", Point::new(0, 18), style)
            .draw_wrapped(&mut display, 52, 3)
            .unwrap();

        assert_eq!(cursor.y, 18 + 3 * (i32::from(style.line_height()) + 2));
    }

    #[test]
    fn default_profile_uses_large_readable_size() {
        let preferences = DisplayPreferences::default();
        assert!(preferences.detail_style().line_height() >= 26);
        assert!(preferences.body_style().line_height() >= 32);
        assert_eq!(preferences.heading_style().line_height(), 32);
    }

    #[test]
    fn detail_and_row_strikes_fit_the_fixed_nested_page_rhythm() {
        for (size, expected_detail) in [
            (UiFontSize::Small, 20),
            (UiFontSize::Medium, 26),
            (UiFontSize::Large, 26),
            (UiFontSize::ExtraLarge, 32),
        ] {
            let preferences = DisplayPreferences {
                font_size: size,
                ..DisplayPreferences::default()
            };
            let detail = preferences.detail_style();
            let row = preferences.body_style().row_compact();

            assert_eq!(detail.glyph_height(), expected_detail);
            assert!(row.glyph_height() <= 32);
            assert!(detail.text_width("标签") <= i32::from(detail.glyph_height()) * 2);
        }
    }

    #[test]
    fn custom_medium_cjk_uses_its_26_pixel_font_pack_strike() {
        let style = DisplayPreferences {
            font_family: UiFontFamily::Inter,
            font_size: UiFontSize::Medium,
            font_pack: UiFontPackName::parse("test-pack").unwrap(),
            ..DisplayPreferences::default()
        }
        .body_style();
        let glyph = style.glyph_bitmap('月');

        assert_eq!(glyph.source_glyph.width, 26);
        assert_eq!(glyph.source_glyph.height, 26);
        match glyph.bitmap {
            GlyphBitmapSource::FontPack { pixel_size, .. } => assert_eq!(pixel_size, 26),
            GlyphBitmapSource::Static(_) => panic!("custom font must read the SD font pack"),
        }
    }

    #[test]
    fn resolves_hyperlegible_large_profile() {
        let preferences = DisplayPreferences {
            font_family: UiFontFamily::AtkinsonHyperlegible,
            font_size: UiFontSize::Large,
            ..DisplayPreferences::default()
        };
        assert!(
            preferences.heading_style().line_height() >= preferences.body_style().line_height()
        );
    }

    #[test]
    fn measures_and_draws_chinese_with_punctuation_and_latin_mixed_in() {
        let mut display = MockDisplay::<BinaryColor>::new();
        display.set_allow_overdraw(true);
        let style = DisplayPreferences {
            font_size: UiFontSize::Medium,
            ..DisplayPreferences::default()
        }
        .body_style();
        let cursor = Text::new("月见\n：AI！", Point::new(0, 24), style)
            .draw(&mut display)
            .unwrap();

        assert_eq!(style.text_width("月见"), 52);
        assert_eq!(style.text_width("："), 26);
        assert_eq!(cursor.x, style.text_width("：AI！"));
        assert_eq!(style.text_width("🙂"), style.text_width("?"));
    }

    #[test]
    fn large_profile_keeps_shell_detail_compact() {
        let preferences = DisplayPreferences {
            font_size: UiFontSize::Large,
            ..DisplayPreferences::default()
        };
        let style = preferences.large_style();

        assert_eq!(style.text_width("月见"), 64);
        assert_eq!(style.text_width("："), 32);
        assert!(style.line_height() >= 32);
        assert_eq!(preferences.detail_style().text_width("月"), 26);
        assert_eq!(preferences.status_style().text_width("月"), 26);
        assert_eq!(preferences.footer_style().text_width("月"), 26);
        assert_eq!(preferences.header_subtitle_style().text_width("月"), 26);
    }

    #[test]
    fn extra_large_profile_keeps_shell_detail_compact() {
        let preferences = DisplayPreferences {
            font_size: UiFontSize::ExtraLarge,
            ..DisplayPreferences::default()
        };
        let style = preferences.large_style();

        assert_eq!(style.text_width("月见"), 80);
        assert_eq!(style.text_width("："), 40);
        assert!(style.line_height() >= 40);
        assert_eq!(preferences.detail_style().text_width("月"), 32);
        assert_eq!(preferences.status_style().text_width("月"), 26);
        assert_eq!(preferences.footer_style().text_width("月"), 26);
        assert_eq!(preferences.header_subtitle_style().text_width("月"), 26);
    }

    #[test]
    fn small_medium_and_large_profiles_have_distinct_chinese_metrics() {
        let small = DisplayPreferences {
            font_size: UiFontSize::Small,
            ..DisplayPreferences::default()
        }
        .body_style();
        let medium = DisplayPreferences {
            font_size: UiFontSize::Medium,
            ..DisplayPreferences::default()
        }
        .body_style();
        let large = DisplayPreferences {
            font_size: UiFontSize::Large,
            ..DisplayPreferences::default()
        }
        .body_style();

        assert_eq!(small.text_width("中"), 20);
        assert_eq!(medium.text_width("中"), 26);
        assert_eq!(large.text_width("中"), 32);
        assert_eq!(
            (
                small.line_height(),
                medium.line_height(),
                large.line_height()
            ),
            (20, 26, 32)
        );
    }

    #[test]
    fn all_ui_roles_use_the_same_regular_face() {
        use super::{style_for, UiTextRole};

        let body = style_for(
            UiFontFamily::Inter,
            UiFontSize::Medium,
            UiTextRole::Body,
            BinaryColor::On,
        );
        for role in [UiTextRole::Detail, UiTextRole::Heading, UiTextRole::Large] {
            let style = style_for(
                UiFontFamily::Inter,
                UiFontSize::Medium,
                role,
                BinaryColor::On,
            );
            assert_eq!(
                style.text_width("Moonlight 123"),
                body.text_width("Moonlight 123")
            );
        }
    }

    #[test]
    fn ellipsized_text_stays_inside_width_and_does_not_split_utf8_glyphs() {
        let mut display = MockDisplay::<BinaryColor>::new();
        display.set_allow_overdraw(true);
        let style = DisplayPreferences {
            font_size: UiFontSize::Large,
            ..DisplayPreferences::default()
        }
        .large_style();
        let cursor = Text::new("月见中文排版", Point::new(0, 40), style)
            .draw_ellipsized(&mut display, 64)
            .unwrap();

        assert_eq!(cursor.x, 64);
    }

    #[test]
    fn ellipsized_text_keeps_fitting_medium_labels_unchanged() {
        let mut display = MockDisplay::<BinaryColor>::new();
        display.set_allow_overdraw(true);
        let style = DisplayPreferences {
            font_size: UiFontSize::Medium,
            ..DisplayPreferences::default()
        }
        .body_style();
        let cursor = Text::new("月见", Point::new(0, 24), style)
            .draw_ellipsized(&mut display, 60)
            .unwrap();

        assert_eq!(cursor.x, 52);
    }

    #[test]
    fn generated_cjk_assets_have_sorted_codepoints_and_visible_glyphs() {
        use super::cjk_assets::{BITMAP_32, BITMAP_40, CODEPOINTS, GLYPH_COUNT};

        assert_eq!(CODEPOINTS.len(), GLYPH_COUNT);
        assert!(CODEPOINTS.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(BITMAP_32.len(), GLYPH_COUNT * 128);
        assert_eq!(BITMAP_40.len(), GLYPH_COUNT * 200);

        let moon_index = CODEPOINTS.binary_search(&('月' as u32)).unwrap();
        assert!(BITMAP_32[moon_index * 128..(moon_index + 1) * 128]
            .iter()
            .any(|byte| *byte != 0));
        assert!(BITMAP_40[moon_index * 200..(moon_index + 1) * 200]
            .iter()
            .any(|byte| *byte != 0));

        // Keep the representative Chinese glyph on the regular-weight atlas.
        // A bold or doubled-stroke raster should fail this ink-density guard.
        let middle_index = CODEPOINTS.binary_search(&('中' as u32)).unwrap();
        let ink_32 = BITMAP_32[middle_index * 128..(middle_index + 1) * 128]
            .iter()
            .map(|byte| byte.count_ones())
            .sum::<u32>();
        let ink_40 = BITMAP_40[middle_index * 200..(middle_index + 1) * 200]
            .iter()
            .map(|byte| byte.count_ones())
            .sum::<u32>();
        assert!(
            (220..=260).contains(&ink_32),
            "32 px 中 glyph has {ink_32} ink pixels"
        );
        assert!(
            (370..=430).contains(&ink_40),
            "40 px 中 glyph has {ink_40} ink pixels"
        );
    }
}
