//! Layout style definitions.
//!
//! [`LayoutStyle`] is the compact per-node input to the layout algorithm.
//! It intentionally omits the CSS kitchen-sink — only the properties that
//! matter for 95% of mobile UI are included, keeping the struct compact (~144 bytes).

use crate::geometry::{Edges, Size};

/// Whether a node participates in layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Display {
    /// Node is laid out normally.
    #[default]
    Visible,
    /// Node is skipped entirely — zero size, no effect on siblings.
    Hidden,
}

/// Positioning mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Position {
    /// Normal flow (default). `offset` is ignored.
    #[default]
    Relative,
    /// Taken out of flow; positioned relative to parent's padding box
    /// using `offset`. Does not affect sibling layout.
    Absolute,
}

/// Primary axis direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Direction {
    /// Children laid out horizontally (left to right).
    Row,
    /// Children laid out vertically (top to bottom).
    #[default]
    Column,
    /// Children overlap — positioned by alignment on both axes (like SwiftUI ZStack).
    /// Use `z_index` to control draw order.
    ZStack,
    /// Pick the first child that fits within available space (like SwiftUI `ViewThatFits`).
    /// Each child is measured; the first one whose size fits is displayed.
    /// Remaining children get `Display::Hidden` treatment (zero frame).
    Fit,
}

/// Cross-axis alignment of children.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Align {
    /// Align to the start of the cross axis.
    #[default]
    Start,
    /// Center along the cross axis.
    Center,
    /// Align to the end of the cross axis.
    End,
    /// Stretch to fill the cross axis.
    Stretch,
    /// Align children by their baseline (uses `baseline` field on each child).
    /// Children without a baseline set are aligned to Start.
    Baseline,
}

/// Main-axis distribution of children.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Justify {
    /// Pack children toward the start.
    #[default]
    Start,
    /// Center children along the main axis.
    Center,
    /// Pack children toward the end.
    End,
    /// Distribute space between children.
    SpaceBetween,
    /// Distribute space around children.
    SpaceAround,
    /// Distribute space evenly.
    SpaceEvenly,
}

/// How a dimension is sized.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum SizeRule {
    /// Fill the available space (default for root, stretch for children).
    #[default]
    Fill,
    /// Shrink to fit content.
    Hug,
    /// Exact pixel value.
    Fixed(f32),
    /// Fractional share of remaining space (like CSS `fr`).
    Fraction(f32),
    /// Use the node's ideal size for this axis (from `ideal_size`).
    /// Falls back to Hug if no ideal size is set.
    /// Inspired by SwiftUI's `fixedSize()` / `idealWidth` / `idealHeight`.
    Ideal,
}

/// Which axes can scroll.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ScrollAxis {
    /// No scrolling.
    #[default]
    None,
    /// Vertical scroll.
    Vertical,
    /// Horizontal scroll.
    Horizontal,
    /// Scroll in both directions.
    Both,
}

impl ScrollAxis {
    /// Whether this axis allows vertical scrolling.
    #[inline]
    pub fn scrolls_vertical(self) -> bool {
        matches!(self, ScrollAxis::Vertical | ScrollAxis::Both)
    }

    /// Whether this axis allows horizontal scrolling.
    #[inline]
    pub fn scrolls_horizontal(self) -> bool {
        matches!(self, ScrollAxis::Horizontal | ScrollAxis::Both)
    }
}

/// Compact per-node layout style.
///
/// Covers display, position, direction, spacing, padding, margin, alignment,
/// flex, sizing, aspect ratio, scroll, ZStack, layout priority,
/// content hugging / compression resistance, ideal size, baseline alignment,
/// and ViewThatFits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutStyle {
    /// Whether this node participates in layout.
    pub display: Display,
    /// Positioning mode (Relative or Absolute).
    pub position: Position,
    /// Offset for absolute-positioned nodes (top/right/bottom/left from parent padding box).
    /// For relative nodes this is ignored.
    pub offset: Edges<f32>,
    /// Main axis direction (Row, Column, ZStack, or Fit).
    pub direction: Direction,
    /// Spacing between children along the main axis (ignored for ZStack).
    pub spacing: f32,
    /// Inner padding.
    pub padding: Edges<f32>,
    /// Outer margin.
    pub margin: Edges<f32>,
    /// Cross-axis alignment of children.
    /// For ZStack, this controls both-axis alignment of each child.
    pub align: Align,
    /// Main-axis justification of children (ignored for ZStack).
    pub justify: Justify,
    /// Width and height sizing rules.
    pub size: Size<SizeRule>,
    /// Minimum size constraints.
    pub min_size: Size<Option<f32>>,
    /// Maximum size constraints.
    pub max_size: Size<Option<f32>>,
    /// Flex weight: 0 = don't grow, 1+ = flex weight.
    pub flex: f32,
    /// If set, enforces width/height = aspect_ratio (width = height * ratio).
    /// The unconstrained axis is derived from the constrained one.
    pub aspect_ratio: Option<f32>,
    /// Draw order for ZStack children. Higher z_index draws on top.
    /// Also used for general overlay ordering.
    pub z_index: i16,
    /// Layout priority (default 0). Higher-priority children are measured first
    /// and get their preferred size before lower-priority siblings.
    /// Inspired by SwiftUI's `.layoutPriority()`.
    pub priority: f32,
    /// Compression resistance (default 750). Higher values resist shrinking
    /// below natural size. When overflow occurs, children with lower resistance
    /// shrink first. Inspired by UIKit's `contentCompressionResistancePriority`.
    pub compression_resistance: f32,
    /// Content hugging (default 250). Higher values resist growing beyond
    /// natural size. A label with high hugging won't stretch to fill.
    /// Inspired by UIKit's `contentHuggingPriority`.
    pub hugging: f32,
    /// Ideal size for each axis. Used when `SizeRule::Ideal` is set, or when
    /// a parent proposes "unspecified" size. Like SwiftUI's `idealWidth`/`idealHeight`.
    pub ideal_size: Size<Option<f32>>,
    /// Baseline offset from the top of this node. Used with `Align::Baseline`
    /// to align children on a common baseline (e.g., text baselines).
    /// If `None`, the child is aligned to Start when baseline alignment is used.
    pub baseline: Option<f32>,
    /// Scroll axis configuration.
    pub scroll: ScrollAxis,
}

impl Default for LayoutStyle {
    fn default() -> Self {
        Self {
            display: Display::Visible,
            position: Position::Relative,
            offset: Edges::ZERO,
            direction: Direction::Column,
            spacing: 0.0,
            padding: Edges::ZERO,
            margin: Edges::ZERO,
            align: Align::Stretch,
            justify: Justify::Start,
            size: Size { width: SizeRule::Fill, height: SizeRule::Fill },
            min_size: Size { width: None, height: None },
            max_size: Size { width: None, height: None },
            flex: 0.0,
            aspect_ratio: None,
            z_index: 0,
            priority: 0.0,
            compression_resistance: 750.0,
            hugging: 250.0,
            ideal_size: Size { width: None, height: None },
            baseline: None,
            scroll: ScrollAxis::None,
        }
    }
}

impl LayoutStyle {
    /// Resolve a [`SizeRule`] against an available length and content length.
    #[inline]
    pub fn resolve_rule(rule: SizeRule, available: f32, content: f32) -> f32 {
        match rule {
            SizeRule::Fill => available,
            SizeRule::Hug => content,
            SizeRule::Fixed(v) => v,
            SizeRule::Fraction(_) => available, // fraction resolved externally
            SizeRule::Ideal => content, // caller should resolve ideal before calling
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem;

    #[test]
    fn style_is_compact() {
        // Sanity check — flag if we accidentally balloon past 1 KB.
        let sz = mem::size_of::<LayoutStyle>();
        assert!(sz <= 1024, "LayoutStyle is {sz} bytes — getting too big!");
    }

    #[test]
    fn default_fills_both_axes() {
        let s = LayoutStyle::default();
        assert_eq!(s.size.width, SizeRule::Fill);
        assert_eq!(s.size.height, SizeRule::Fill);
    }
}
