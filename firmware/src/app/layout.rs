//! Shared page geometry for the product shell.
//!
//! Every screen currently places text at literal coordinates (`Point::new(22, 540)`).
//! That works only while the font size never changes: the glyph height follows the
//! display profile, the row baselines do not, so a larger profile pushes one row
//! into the next. This module makes the geometry a function of the active font's
//! line height instead of a constant.
//!
//! The model is the one CrossPoint / CrossMux / Dogz Reader use (MIT): a safe area
//! is split into header, content and footer bands by a small set of theme metrics,
//! and content is laid out inside the remaining rectangle. Screens describe *what*
//! they show; this module decides *where*.
//!
//! Deliberately allocation-free: callers pass a fixed slice for rows, matching the
//! rest of the shell.

/// Panel rectangle in logical (post-orientation) pixels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    #[must_use]
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    #[must_use]
    pub const fn bottom(self) -> i32 {
        self.y + self.height
    }

    #[must_use]
    pub const fn right(self) -> i32 {
        self.x + self.width
    }

    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.width <= 0 || self.height <= 0
    }

    /// Shrink by `inset` on every side, clamped so no side goes negative.
    #[must_use]
    pub fn inset(self, inset: i32) -> Self {
        let inset = inset.clamp(0, self.width.min(self.height) / 2);
        Self::new(
            self.x + inset,
            self.y + inset,
            self.width - inset * 2,
            self.height - inset * 2,
        )
    }
}

/// Theme tokens derived from the active font profile.
///
/// Values come from the body font's line height, so switching 26 -> 32 -> 40 px
/// rescales the whole page instead of only the glyphs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ThemeMetrics {
    /// Gap above the header band.
    pub top_padding: i32,
    /// Header band height.
    pub header_height: i32,
    /// Tab bar height when a page shows a sub-header.
    pub tab_bar_height: i32,
    /// Vertical gap between sections.
    pub vertical_spacing: i32,
    /// Height of one key/value row.
    pub row_height: i32,
    /// Left and right content margin.
    pub gutter: i32,
    /// Height reserved at the bottom for the footer band.
    pub footer_height: i32,
}

impl ThemeMetrics {
    /// Derive the token set from a body line height and the logical panel height.
    ///
    /// The chrome budget is capped at 40% of the panel so a 40 px profile still
    /// leaves usable content on the 480 px portrait side.
    #[must_use]
    pub fn from_line_height(line_height: i32, panel_height: i32) -> Self {
        let line_height = line_height.max(8);
        let spacing = (line_height / 4).max(4);
        let gutter = (line_height / 2).max(8);
        let chrome_budget = (panel_height * 2 / 5).max(0);
        let header = (line_height + spacing * 2).min(chrome_budget / 2);
        let footer = (line_height + spacing).min(chrome_budget / 3);
        Self {
            top_padding: spacing,
            header_height: header,
            tab_bar_height: header,
            vertical_spacing: spacing,
            row_height: line_height + spacing,
            gutter,
            footer_height: footer,
        }
    }

    /// Gap between rows that belong together.
    #[must_use]
    pub const fn related_gap(self) -> i32 {
        if self.vertical_spacing / 2 > 4 {
            self.vertical_spacing / 2
        } else {
            4
        }
    }

    /// Gap between sections.
    #[must_use]
    pub const fn section_gap(self) -> i32 {
        if self.vertical_spacing > 12 {
            self.vertical_spacing
        } else {
            12
        }
    }
}

/// Header, content and footer bands of one page.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PageBands {
    pub header: Rect,
    pub content: Rect,
    pub footer: Rect,
}

/// Split the safe area into the three bands every sub-page shares.
///
/// `has_sub_header` reserves a tab/segment bar under the title. The footer band is
/// always reserved so pages do not jump when a hint line appears or disappears.
#[must_use]
pub fn page_bands(safe: Rect, metrics: ThemeMetrics, has_sub_header: bool) -> PageBands {
    let top = metrics.top_padding.clamp(0, safe.height.max(0));
    let header_height = metrics.header_height.clamp(0, (safe.height - top).max(0));
    let header = Rect::new(safe.x, safe.y + top, safe.width, header_height);

    let tab_height = if has_sub_header {
        metrics
            .tab_bar_height
            .clamp(0, (safe.height - top - header_height).max(0))
    } else {
        0
    };

    let chrome = top + header_height + tab_height;
    let footer_height = metrics
        .footer_height
        .clamp(0, (safe.height - chrome).max(0));
    let content_top = safe.y + chrome;
    let content_height = (safe.height - chrome - footer_height).max(0);

    PageBands {
        header,
        content: Rect::new(safe.x, content_top, safe.width, content_height),
        footer: Rect::new(
            safe.x,
            safe.y + chrome + content_height,
            safe.width,
            footer_height,
        ),
    }
}

/// Content rectangle with the horizontal gutter already applied.
#[must_use]
pub fn content_rect(safe: Rect, metrics: ThemeMetrics, has_sub_header: bool) -> Rect {
    let content = page_bands(safe, metrics, has_sub_header).content;
    Rect::new(
        content.x + metrics.gutter,
        content.y,
        (content.width - metrics.gutter * 2).max(0),
        content.height,
    )
}

/// One key/value row: label column on the left, value column on the right.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyValueRow {
    pub bounds: Rect,
    pub label: Rect,
    pub value: Rect,
}

/// Outcome of laying rows into a fixed slice.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RowStack {
    /// Rows written to the caller's slice.
    pub visible: usize,
    /// Rows that did not fit and need a scroll affordance.
    pub hidden: usize,
}

/// Fill `out` with stacked key/value rows inside `area`.
///
/// Returns how many rows were written and how many were left over. Callers draw
/// a scroll hint when `hidden > 0` instead of drawing past the bottom edge.
#[must_use]
pub fn stack_rows(
    area: Rect,
    metrics: ThemeMetrics,
    count: usize,
    out: &mut [KeyValueRow],
) -> RowStack {
    let gap = metrics.related_gap();
    let row_height = metrics.row_height.max(1);
    let capacity = ((area.height + gap) / (row_height + gap)).max(0) as usize;
    let visible = count.min(capacity).min(out.len());
    for (index, slot) in out.iter_mut().take(visible).enumerate() {
        let y = area.y + (index as i32) * (row_height + gap);
        let bounds = Rect::new(area.x, y, area.width, row_height);
        *slot = split_key_value(bounds, metrics);
    }
    RowStack {
        visible,
        hidden: count.saturating_sub(visible),
    }
}

fn split_key_value(bounds: Rect, metrics: ThemeMetrics) -> KeyValueRow {
    let label_width = (bounds.width * 2 / 5).max(0);
    let value_width = (bounds.width - label_width - metrics.gutter).max(0);
    KeyValueRow {
        bounds,
        label: Rect::new(bounds.x, bounds.y, label_width, bounds.height),
        value: Rect::new(
            bounds.x + label_width + metrics.gutter,
            bounds.y,
            value_width,
            bounds.height,
        ),
    }
}

/// Vertically centre `content_height` inside `area`.
#[must_use]
pub fn centered_top(area: Rect, content_height: i32) -> i32 {
    area.y + ((area.height - content_height.max(0)) / 2).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Portrait logical canvas (480 x 800) and landscape (800 x 480).
    const PORTRAIT: Rect = Rect::new(0, 0, 480, 800);
    const LANDSCAPE: Rect = Rect::new(0, 0, 800, 480);

    fn metrics_for(line_height: i32, panel_height: i32) -> ThemeMetrics {
        ThemeMetrics::from_line_height(line_height, panel_height)
    }

    #[test]
    fn bands_stay_inside_both_orientations_at_every_font_size() {
        for safe in [PORTRAIT, LANDSCAPE] {
            for line_height in [20, 26, 32, 40, 56] {
                let metrics = metrics_for(line_height, safe.height);
                let bands = page_bands(safe, metrics, true);
                assert!(bands.header.height >= 0);
                assert!(bands.content.height >= 0);
                assert!(bands.footer.height >= 0);
                assert_eq!(
                    bands.content.bottom() + bands.footer.height,
                    safe.bottom(),
                    "line {line_height} on {safe:?}"
                );
                assert!(
                    bands.content.height > safe.height / 3,
                    "content collapsed at line {line_height} on {safe:?}"
                );
            }
        }
    }

    #[test]
    fn rows_never_overlap_or_leave_the_content_area() {
        for safe in [PORTRAIT, LANDSCAPE] {
            for line_height in [20, 26, 32, 40] {
                let metrics = metrics_for(line_height, safe.height);
                let content = content_rect(safe, metrics, false);
                let mut slots = [KeyValueRow {
                    bounds: Rect::new(0, 0, 0, 0),
                    label: Rect::new(0, 0, 0, 0),
                    value: Rect::new(0, 0, 0, 0),
                }; 12];
                let stack = stack_rows(content, metrics, 12, &mut slots);
                assert!(stack.visible > 0, "no rows at line {line_height}");
                let rows = &slots[..stack.visible];
                for pair in rows.windows(2) {
                    assert!(
                        pair[0].bounds.bottom() <= pair[1].bounds.y,
                        "rows overlap at line {line_height} on {safe:?}"
                    );
                }
                let last = rows.last().expect("at least one row");
                assert!(
                    last.bounds.bottom() <= content.bottom(),
                    "row past the bottom at line {line_height} on {safe:?}"
                );
            }
        }
    }

    #[test]
    fn oversized_font_reports_hidden_rows_instead_of_overflowing() {
        let metrics = metrics_for(40, PORTRAIT.height);
        let content = content_rect(PORTRAIT, metrics, true);
        let mut slots = [KeyValueRow {
            bounds: Rect::new(0, 0, 0, 0),
            label: Rect::new(0, 0, 0, 0),
            value: Rect::new(0, 0, 0, 0),
        }; 20];
        let stack = stack_rows(content, metrics, 20, &mut slots);
        assert!(stack.visible < 20);
        assert_eq!(stack.visible + stack.hidden, 20);
    }

    #[test]
    fn key_value_columns_share_the_row_without_overlap() {
        let metrics = metrics_for(32, PORTRAIT.height);
        let content = content_rect(PORTRAIT, metrics, false);
        let mut slots = [KeyValueRow {
            bounds: Rect::new(0, 0, 0, 0),
            label: Rect::new(0, 0, 0, 0),
            value: Rect::new(0, 0, 0, 0),
        }; 4];
        let stack = stack_rows(content, metrics, 4, &mut slots);
        for row in &slots[..stack.visible] {
            assert!(row.label.right() <= row.value.x);
            assert!(row.value.right() <= row.bounds.right());
        }
    }

    #[test]
    fn empty_area_yields_no_rows_and_no_panic() {
        let metrics = metrics_for(26, PORTRAIT.height);
        let empty = Rect::new(0, 0, 480, 0);
        let bands = page_bands(empty, metrics, true);
        assert_eq!(bands.content.height, 0);
        let mut slots = [KeyValueRow {
            bounds: Rect::new(0, 0, 0, 0),
            label: Rect::new(0, 0, 0, 0),
            value: Rect::new(0, 0, 0, 0),
        }; 3];
        let stack = stack_rows(bands.content, metrics, 3, &mut slots);
        assert_eq!(stack.visible, 0);
        assert_eq!(stack.hidden, 3);
    }

    #[test]
    fn inset_is_clamped_to_half_the_smaller_side() {
        let rect = Rect::new(10, 10, 40, 20);
        let inset = rect.inset(100);
        assert_eq!(inset.x, 20);
        assert_eq!(inset.width, 20);
        assert_eq!(inset.height, 0);
    }

    #[test]
    fn centering_never_returns_a_top_above_the_area() {
        let area = Rect::new(0, 100, 800, 200);
        assert_eq!(centered_top(area, 50), 175);
        assert_eq!(centered_top(area, 400), 100);
    }
}
