//! Virtualized / windowed list layout.
//!
//! A list with 10,000 items should NOT create 10,000 layout nodes.
//! Laffy's virtualization model:
//!
//! 1. The host tells us the **total item count** and an **estimated item height**.
//! 2. Given a viewport + scroll offset, we compute which index range is visible
//!    (plus a configurable overscan buffer).
//! 3. Only those items get real layout nodes. The host creates/recycles native
//!    views for just the visible window.
//!
//! The layout engine doesn't own the data — it just tells the host:
//! "render items 42..68, here are their frames."

use crate::geometry::Size;

/// Configuration for a virtualized list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VirtualList {
    /// Total number of items in the list.
    pub item_count: usize,
    /// Estimated height (or width, for horizontal lists) of each item.
    pub estimated_item_size: f32,
    /// Number of extra items to render outside the visible window (each side).
    pub overscan: usize,
}

/// The computed visible range and total content size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VisibleRange {
    /// First visible item index (inclusive).
    pub start: usize,
    /// Last visible item index (exclusive).
    pub end: usize,
}

impl VisibleRange {
    /// Number of items in the range.
    pub fn count(&self) -> usize {
        self.end.saturating_sub(self.start)
    }
}

/// Compute which items are visible given viewport size and scroll offset.
pub fn compute_visible_range(
    list: &VirtualList,
    viewport: Size,
    scroll_offset: f32,
) -> VisibleRange {
    if list.item_count == 0 || list.estimated_item_size <= 0.0 {
        return VisibleRange { start: 0, end: 0 };
    }

    let viewport_main = viewport.height; // assume vertical for now
    let first_visible = (scroll_offset / list.estimated_item_size).floor() as isize;
    let last_visible = ((scroll_offset + viewport_main) / list.estimated_item_size).ceil() as isize;

    let start = (first_visible - list.overscan as isize).max(0) as usize;
    let end = ((last_visible + list.overscan as isize) as usize).min(list.item_count);

    VisibleRange { start, end }
}

/// Compute the total estimated content size for the list.
pub fn estimated_content_size(list: &VirtualList) -> f32 {
    list.item_count as f32 * list.estimated_item_size
}

/// Compute the y-offset for a given item index.
pub fn item_offset(list: &VirtualList, index: usize) -> f32 {
    index as f32 * list.estimated_item_size
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_range_basic() {
        let list = VirtualList {
            item_count: 1000,
            estimated_item_size: 44.0,
            overscan: 3,
        };
        let viewport = Size { width: 400.0, height: 800.0 };

        // At top
        let r = compute_visible_range(&list, viewport, 0.0);
        assert_eq!(r.start, 0);
        // ceil(800/44) = 19, + 3 overscan = 22
        assert_eq!(r.end, 22);

        // Scrolled down 440px (10 items)
        let r = compute_visible_range(&list, viewport, 440.0);
        assert_eq!(r.start, 7); // 10 - 3
        assert_eq!(r.end, 32); // ceil((440+800)/44) + 3 = 29 + 3
    }

    #[test]
    fn visible_range_clamped() {
        let list = VirtualList {
            item_count: 5,
            estimated_item_size: 44.0,
            overscan: 10,
        };
        let viewport = Size { width: 400.0, height: 800.0 };
        let r = compute_visible_range(&list, viewport, 0.0);
        assert_eq!(r.start, 0);
        assert_eq!(r.end, 5); // clamped to item_count
    }

    #[test]
    fn content_size_and_offset() {
        let list = VirtualList {
            item_count: 100,
            estimated_item_size: 44.0,
            overscan: 0,
        };
        assert_eq!(estimated_content_size(&list), 4400.0);
        assert_eq!(item_offset(&list, 10), 440.0);
    }
}
