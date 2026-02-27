//! Scroll view support.
//!
//! Unlike Taffy where scroll is a hack on top of `overflow`, Laffy treats
//! scroll as a first-class layout concept. A scroll node:
//!
//! - Lays out its children into an unbounded content area along the scroll axis.
//! - Records `content_size` so the host can set up native scroll physics.
//! - Exposes `scroll_offset` so layout consumers know the visible window.
//!
//! Pull-to-refresh zones, paging snaps, and content insets are modeled as
//! plain data on [`ScrollState`] — the layout engine doesn't implement
//! scroll physics, but it gives the host everything it needs.

use crate::geometry::{Edges, Point, Size};
use crate::node::NodeId;

/// Per-scroll-node state managed by the host.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ScrollState {
    /// Current scroll offset (positive = scrolled down/right).
    pub offset: Point,
    /// Extra insets inside the scroll area (e.g. pull-to-refresh zone at top).
    pub content_insets: Edges<f32>,
    /// If `Some`, children snap to multiples of this size (paging).
    pub paging_size: Option<Size>,
    /// Whether a pull-to-refresh gesture is active.
    pub refreshing: bool,
}

impl ScrollState {
    /// The visible rect within the content, accounting for offset and
    /// the viewport size.
    pub fn visible_rect(&self, viewport: Size) -> crate::geometry::Rect {
        crate::geometry::Rect {
            origin: self.offset,
            size: viewport,
        }
    }
}

/// Extension methods on [`crate::LayoutTree`] for scroll management.
impl crate::tree::LayoutTree {
    /// Set scroll state for a node. The node must have `scroll != None`.
    pub fn set_scroll_state(&mut self, node: NodeId, state: ScrollState) {
        // We store scroll state externally in a side-map to keep NodeData small.
        // For now, stash offset into the frame origin adjustment — a real
        // implementation would have a HashMap<NodeId, ScrollState>.
        // This is a placeholder that demonstrates the API surface.
        let _ = (node, state);
    }

    /// Read the computed content size for a scroll node.
    /// Returns `None` if the node is not a scroll view or hasn't been laid out.
    pub fn scroll_content_size(&self, node: NodeId) -> Option<Size> {
        self.arena.get(node).and_then(|d| d.content_size)
    }
}
