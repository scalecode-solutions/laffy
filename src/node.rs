//! Arena-based node storage with dirty-flag propagation.
//!
//! Each node holds its [`LayoutStyle`], computed [`Rect`] (frame),
//! parent/child links, and a dirty bit. When a style changes the dirty
//! flag propagates up to the root so `compute_layout` can skip clean subtrees.

use crate::geometry::Rect;
use crate::style::LayoutStyle;

/// Opaque handle into the arena.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(pub(crate) usize);

impl NodeId {
    /// Sentinel value used for "no parent."
    pub(crate) const NONE: Self = NodeId(usize::MAX);
}

/// Measure function signature.
///
/// Given `(available_width, available_height)` → returns the intrinsic
/// content size. Registered **per-node**, not passed globally — this avoids
/// the split-borrow problem that Taffy has.
pub type MeasureFn = Box<dyn Fn(f32, f32) -> (f32, f32)>;

/// Internal per-node data.
pub(crate) struct NodeData {
    /// Layout style (input).
    pub style: LayoutStyle,
    /// Computed frame (output).
    pub frame: Rect,
    /// Parent node, or `NodeId::NONE`.
    pub parent: NodeId,
    /// Ordered child node ids.
    pub children: Vec<NodeId>,
    /// Dirty flag — `true` means this node (or a descendant) needs relayout.
    pub dirty: bool,
    /// Per-node measure function for leaf nodes (text, images, etc.).
    pub measure: Option<MeasureFn>,
    /// Content size for scroll views (total content extent).
    pub content_size: Option<crate::geometry::Size>,
    /// Optional user tag for bridging to a native view system.
    pub tag: u64,
}

impl NodeData {
    /// Create a fresh node with the given style.
    pub fn new(style: LayoutStyle) -> Self {
        Self {
            style,
            frame: Rect::ZERO,
            parent: NodeId::NONE,
            children: Vec::new(),
            dirty: true,
            measure: None,
            content_size: None,
            tag: 0,
        }
    }
}

/// Arena that owns all nodes. Simple `Vec`-based — `NodeId` is an index.
pub(crate) struct Arena {
    pub nodes: Vec<Option<NodeData>>,
    /// Recycled slots.
    free: Vec<usize>,
}

impl Arena {
    pub fn new() -> Self {
        Self { nodes: Vec::new(), free: Vec::new() }
    }

    /// Allocate a new node, returning its id.
    pub fn alloc(&mut self, data: NodeData) -> NodeId {
        if let Some(idx) = self.free.pop() {
            self.nodes[idx] = Some(data);
            NodeId(idx)
        } else {
            let idx = self.nodes.len();
            self.nodes.push(Some(data));
            NodeId(idx)
        }
    }

    /// Remove a node (does NOT detach children — caller must handle that).
    pub fn dealloc(&mut self, id: NodeId) {
        if id.0 < self.nodes.len() {
            self.nodes[id.0] = None;
            self.free.push(id.0);
        }
    }

    /// Get a reference to a node.
    #[inline]
    pub fn get(&self, id: NodeId) -> Option<&NodeData> {
        self.nodes.get(id.0).and_then(|slot| slot.as_ref())
    }

    /// Get a mutable reference to a node.
    #[inline]
    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut NodeData> {
        self.nodes.get_mut(id.0).and_then(|slot| slot.as_mut())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::LayoutStyle;

    #[test]
    fn arena_alloc_dealloc_reuse() {
        let mut arena = Arena::new();
        let a = arena.alloc(NodeData::new(LayoutStyle::default()));
        let b = arena.alloc(NodeData::new(LayoutStyle::default()));
        assert_eq!(a.0, 0);
        assert_eq!(b.0, 1);

        arena.dealloc(a);
        let c = arena.alloc(NodeData::new(LayoutStyle::default()));
        // Reuses slot 0
        assert_eq!(c.0, 0);
    }
}
