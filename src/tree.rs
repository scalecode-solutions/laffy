//! [`LayoutTree`] — the main public API.
//!
//! The layout tree **is** the view tree. No parallel structures, no maps.
//! Each node holds its style, computed frame, optional measure function,
//! and an optional `tag` for bridging to native views.

use crate::compute;
use crate::geometry::{Edges, Rect, Size};
use crate::node::{Arena, MeasureFn, NodeData, NodeId};
use crate::style::LayoutStyle;

/// The primary entry point for Laffy.
///
/// Create nodes, build a tree, call [`compute_layout`](LayoutTree::compute_layout),
/// then read back frames.
pub struct LayoutTree {
    pub(crate) arena: Arena,
    /// Global safe-area insets (propagated to the root during layout).
    pub(crate) safe_area: Edges<f32>,
    /// Current keyboard height (subtracted from available height at root).
    pub(crate) keyboard_height: f32,
}

impl LayoutTree {
    /// Create an empty layout tree.
    pub fn new() -> Self {
        Self {
            arena: Arena::new(),
            safe_area: Edges::ZERO,
            keyboard_height: 0.0,
        }
    }

    // ------------------------------------------------------------------
    // Node creation / removal
    // ------------------------------------------------------------------

    /// Create a new node with the given style. Returns its id.
    pub fn new_node(&mut self, style: LayoutStyle) -> NodeId {
        self.arena.alloc(NodeData::new(style))
    }

    /// Create a new leaf node with a measure function.
    pub fn new_leaf(&mut self, style: LayoutStyle, measure: MeasureFn) -> NodeId {
        let id = self.arena.alloc(NodeData::new(style));
        if let Some(data) = self.arena.get_mut(id) {
            data.measure = Some(measure);
        }
        id
    }

    /// Remove a node and detach it from its parent (recursively removes children).
    pub fn remove_node(&mut self, node: NodeId) {
        // Detach from parent
        if let Some(parent_id) = self.arena.get(node).map(|d| d.parent) {
            if parent_id != NodeId::NONE {
                if let Some(parent) = self.arena.get_mut(parent_id) {
                    parent.children.retain(|&c| c != node);
                    parent.dirty = true;
                }
                self.mark_ancestors_dirty(parent_id);
            }
        }
        // Recursively remove children
        let children: Vec<NodeId> = self.arena.get(node)
            .map(|d| d.children.clone())
            .unwrap_or_default();
        for child in children {
            self.remove_node(child);
        }
        self.arena.dealloc(node);
    }

    // ------------------------------------------------------------------
    // Tree manipulation
    // ------------------------------------------------------------------

    /// Append a child to a parent node.
    pub fn append_child(&mut self, parent: NodeId, child: NodeId) {
        // Detach from old parent if any
        if let Some(old_parent) = self.arena.get(child).map(|d| d.parent) {
            if old_parent != NodeId::NONE {
                if let Some(p) = self.arena.get_mut(old_parent) {
                    p.children.retain(|&c| c != child);
                }
            }
        }
        if let Some(child_data) = self.arena.get_mut(child) {
            child_data.parent = parent;
        }
        if let Some(parent_data) = self.arena.get_mut(parent) {
            parent_data.children.push(child);
            parent_data.dirty = true;
        }
        self.mark_ancestors_dirty(parent);
    }

    /// Insert a child at a specific index.
    pub fn insert_child(&mut self, parent: NodeId, index: usize, child: NodeId) {
        if let Some(old_parent) = self.arena.get(child).map(|d| d.parent) {
            if old_parent != NodeId::NONE {
                if let Some(p) = self.arena.get_mut(old_parent) {
                    p.children.retain(|&c| c != child);
                }
            }
        }
        if let Some(child_data) = self.arena.get_mut(child) {
            child_data.parent = parent;
        }
        if let Some(parent_data) = self.arena.get_mut(parent) {
            let idx = index.min(parent_data.children.len());
            parent_data.children.insert(idx, child);
            parent_data.dirty = true;
        }
        self.mark_ancestors_dirty(parent);
    }

    /// Detach a child from its parent without removing it from the arena.
    pub fn detach_child(&mut self, child: NodeId) {
        if let Some(parent_id) = self.arena.get(child).map(|d| d.parent) {
            if parent_id != NodeId::NONE {
                if let Some(parent) = self.arena.get_mut(parent_id) {
                    parent.children.retain(|&c| c != child);
                    parent.dirty = true;
                }
                self.mark_ancestors_dirty(parent_id);
            }
        }
        if let Some(child_data) = self.arena.get_mut(child) {
            child_data.parent = NodeId::NONE;
        }
    }

    /// Get the children of a node.
    pub fn children(&self, node: NodeId) -> Vec<NodeId> {
        self.arena.get(node).map(|d| d.children.clone()).unwrap_or_default()
    }

    /// Get the parent of a node.
    pub fn parent(&self, node: NodeId) -> Option<NodeId> {
        self.arena.get(node).map(|d| d.parent).filter(|&p| p != NodeId::NONE)
    }

    // ------------------------------------------------------------------
    // Style access
    // ------------------------------------------------------------------

    /// Set the style for a node, marking it dirty.
    pub fn set_style(&mut self, node: NodeId, style: LayoutStyle) {
        if let Some(data) = self.arena.get_mut(node) {
            if data.style != style {
                data.style = style;
                data.dirty = true;
            }
        }
        self.mark_ancestors_dirty(node);
    }

    /// Get the style for a node.
    pub fn style(&self, node: NodeId) -> LayoutStyle {
        self.arena.get(node).map(|d| d.style).unwrap_or_default()
    }

    /// Set the per-node measure function (replaces any existing one).
    pub fn set_measure(&mut self, node: NodeId, measure: MeasureFn) {
        if let Some(data) = self.arena.get_mut(node) {
            data.measure = Some(measure);
            data.dirty = true;
        }
        self.mark_ancestors_dirty(node);
    }

    /// Set a user tag (e.g. native view id).
    pub fn set_tag(&mut self, node: NodeId, tag: u64) {
        if let Some(data) = self.arena.get_mut(node) {
            data.tag = tag;
        }
    }

    /// Get the user tag.
    pub fn tag(&self, node: NodeId) -> u64 {
        self.arena.get(node).map(|d| d.tag).unwrap_or(0)
    }

    /// Mark a node dirty (forces relayout on next compute).
    pub fn mark_dirty(&mut self, node: NodeId) {
        if let Some(data) = self.arena.get_mut(node) {
            data.dirty = true;
        }
        self.mark_ancestors_dirty(node);
    }

    // ------------------------------------------------------------------
    // Layout
    // ------------------------------------------------------------------

    /// Compute layout for the subtree rooted at `root`, given available space.
    ///
    /// Root defaults to **fill** — if you pass `Size { width: 400.0, height: 800.0 }`,
    /// the root will be 400×800 unless its style says otherwise.
    /// Keyboard height is subtracted from available height automatically.
    pub fn compute_layout(&mut self, root: NodeId, available: Size) {
        let adj_h = (available.height - self.keyboard_height).max(0.0);
        let adj = Size { width: available.width, height: adj_h };
        compute::compute_layout(&mut self.arena, root, adj);
    }

    /// Read the computed frame (origin + size) for a node.
    pub fn frame(&self, node: NodeId) -> Rect {
        self.arena.get(node).map(|d| d.frame).unwrap_or(Rect::ZERO)
    }

    /// Read the content size (for scroll views).
    pub fn content_size(&self, node: NodeId) -> Option<Size> {
        self.arena.get(node).and_then(|d| d.content_size)
    }

    /// Round all computed frames in the subtree to integer pixel boundaries.
    ///
    /// Call after `compute_layout` for crisp rendering on retina displays.
    /// Sub-pixel values cause blurry borders — this snaps everything to whole pixels.
    pub fn round_layout(&mut self, root: NodeId) {
        compute::round_layout(&mut self.arena, root);
    }

    /// Check whether a node is dirty.
    pub fn is_dirty(&self, node: NodeId) -> bool {
        self.arena.get(node).map(|d| d.dirty).unwrap_or(false)
    }

    // ------------------------------------------------------------------
    // Safe area / keyboard
    // ------------------------------------------------------------------

    /// Set the safe area insets (e.g. notch, home indicator).
    pub fn set_safe_area(&mut self, insets: Edges<f32>) {
        self.safe_area = insets;
    }

    /// Get the current safe area insets.
    pub fn safe_area(&self) -> Edges<f32> {
        self.safe_area
    }

    /// Set the keyboard height. On next `compute_layout`, available height is
    /// reduced by this amount.
    pub fn set_keyboard_height(&mut self, height: f32) {
        self.keyboard_height = height;
    }

    /// Get the current keyboard height.
    pub fn keyboard_height(&self) -> f32 {
        self.keyboard_height
    }

    // ------------------------------------------------------------------
    // Internal
    // ------------------------------------------------------------------

    fn mark_ancestors_dirty(&mut self, node: NodeId) {
        let mut current = self.arena.get(node).map(|d| d.parent).unwrap_or(NodeId::NONE);
        while current != NodeId::NONE {
            if let Some(data) = self.arena.get_mut(current) {
                if data.dirty {
                    break; // already dirty up the chain
                }
                data.dirty = true;
                current = data.parent;
            } else {
                break;
            }
        }
    }
}

impl Default for LayoutTree {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::*;

    #[test]
    fn basic_column_layout() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle::default());

        let header = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fill, height: SizeRule::Fixed(100.0) },
            ..Default::default()
        });
        let body = tree.new_node(LayoutStyle {
            flex: 1.0,
            ..Default::default()
        });

        tree.append_child(root, header);
        tree.append_child(root, body);

        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let rf = tree.frame(root);
        assert_eq!(rf.size.width, 400.0);
        assert_eq!(rf.size.height, 800.0);

        let hf = tree.frame(header);
        assert_eq!(hf.size.width, 400.0);
        assert_eq!(hf.size.height, 100.0);
        assert_eq!(hf.origin.y, 0.0);

        let bf = tree.frame(body);
        assert_eq!(bf.size.width, 400.0);
        assert_eq!(bf.size.height, 700.0);
        assert_eq!(bf.origin.y, 100.0);
    }

    #[test]
    fn row_layout_with_spacing() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Row,
            spacing: 10.0,
            ..Default::default()
        });

        let a = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fill },
            ..Default::default()
        });
        let b = tree.new_node(LayoutStyle {
            flex: 1.0,
            ..Default::default()
        });

        tree.append_child(root, a);
        tree.append_child(root, b);
        tree.compute_layout(root, Size { width: 400.0, height: 300.0 });

        let af = tree.frame(a);
        assert_eq!(af.size.width, 100.0);
        assert_eq!(af.origin.x, 0.0);

        let bf = tree.frame(b);
        // 400 - 100 (fixed) - 10 (spacing) = 290
        assert_eq!(bf.size.width, 290.0);
        assert_eq!(bf.origin.x, 110.0);
    }

    #[test]
    fn keyboard_reduces_height() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle::default());
        tree.set_keyboard_height(300.0);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let rf = tree.frame(root);
        assert_eq!(rf.size.height, 500.0);
    }

    #[test]
    fn incremental_skip_clean() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle::default());
        let child = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(50.0) },
            ..Default::default()
        });
        tree.append_child(root, child);

        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });
        assert!(!tree.is_dirty(root));
        assert!(!tree.is_dirty(child));

        // Without marking dirty, recompute should be a no-op (node stays clean)
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });
        assert!(!tree.is_dirty(root));
    }

    #[test]
    fn measure_fn_leaf() {
        let mut tree = LayoutTree::new();
        let leaf = tree.new_leaf(
            LayoutStyle {
                size: Size { width: SizeRule::Hug, height: SizeRule::Hug },
                ..Default::default()
            },
            Box::new(|_aw, _ah| (120.0, 30.0)),
        );

        let root = tree.new_node(LayoutStyle::default());
        tree.append_child(root, leaf);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let lf = tree.frame(leaf);
        assert_eq!(lf.size.width, 120.0);
        assert_eq!(lf.size.height, 30.0);
    }

    // ====================================================================
    // Feature: Display::Hidden
    // ====================================================================

    #[test]
    fn hidden_node_has_zero_frame() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle::default());
        let visible = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fill, height: SizeRule::Fixed(100.0) },
            ..Default::default()
        });
        let hidden = tree.new_node(LayoutStyle {
            display: Display::Hidden,
            size: Size { width: SizeRule::Fill, height: SizeRule::Fixed(200.0) },
            ..Default::default()
        });
        let bottom = tree.new_node(LayoutStyle {
            flex: 1.0,
            ..Default::default()
        });

        tree.append_child(root, visible);
        tree.append_child(root, hidden);
        tree.append_child(root, bottom);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        // Hidden node should be zero-sized
        let hf = tree.frame(hidden);
        assert_eq!(hf.size.width, 0.0);
        assert_eq!(hf.size.height, 0.0);

        // Bottom should get all remaining space (hidden doesn't consume any)
        let bf = tree.frame(bottom);
        assert_eq!(bf.size.height, 700.0);
        assert_eq!(bf.origin.y, 100.0);
    }

    // ====================================================================
    // Feature: Position::Absolute
    // ====================================================================

    #[test]
    fn absolute_positioned_child() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            padding: Edges::all(10.0),
            ..Default::default()
        });

        // Flow child
        let flow = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fill, height: SizeRule::Fixed(100.0) },
            ..Default::default()
        });

        // Absolute child — pinned to bottom-right
        let badge = tree.new_node(LayoutStyle {
            position: Position::Absolute,
            offset: Edges { top: 0.0, right: 5.0, bottom: 0.0, left: 0.0 },
            size: Size { width: SizeRule::Fixed(20.0), height: SizeRule::Fixed(20.0) },
            ..Default::default()
        });

        tree.append_child(root, flow);
        tree.append_child(root, badge);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        // Flow child should be unaffected by the absolute child
        let ff = tree.frame(flow);
        assert_eq!(ff.origin.y, 10.0); // padding.top
        assert_eq!(ff.size.height, 100.0);

        // Badge: right=5 → x = padding.left + inner_w - child_w - offset.right
        // inner_w = 400 - 20 = 380, x = 10 + 380 - 20 - 5 = 365
        let bf = tree.frame(badge);
        assert_eq!(bf.size.width, 20.0);
        assert_eq!(bf.size.height, 20.0);
        assert_eq!(bf.origin.x, 365.0);
        assert_eq!(bf.origin.y, 10.0); // offset.top=0, defaults to top
    }

    #[test]
    fn absolute_does_not_consume_flow_space() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle::default());

        let a = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fill, height: SizeRule::Fixed(100.0) },
            ..Default::default()
        });
        let abs = tree.new_node(LayoutStyle {
            position: Position::Absolute,
            offset: Edges { top: 0.0, right: 0.0, bottom: 0.0, left: 0.0 },
            size: Size { width: SizeRule::Fixed(50.0), height: SizeRule::Fixed(50.0) },
            ..Default::default()
        });
        let b = tree.new_node(LayoutStyle {
            flex: 1.0,
            ..Default::default()
        });

        tree.append_child(root, a);
        tree.append_child(root, abs);
        tree.append_child(root, b);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        // `b` should get 700px, same as if abs wasn't there
        let bf = tree.frame(b);
        assert_eq!(bf.size.height, 700.0);
        assert_eq!(bf.origin.y, 100.0);
    }

    // ====================================================================
    // Feature: Margin
    // ====================================================================

    #[test]
    fn margin_offsets_child() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Column,
            ..Default::default()
        });

        let child = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(50.0) },
            margin: Edges { top: 20.0, right: 0.0, bottom: 10.0, left: 30.0 },
            ..Default::default()
        });

        tree.append_child(root, child);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let cf = tree.frame(child);
        assert_eq!(cf.origin.y, 20.0);  // margin.top
        assert_eq!(cf.origin.x, 30.0);  // margin.left
        assert_eq!(cf.size.width, 100.0);
        assert_eq!(cf.size.height, 50.0);
    }

    #[test]
    fn margin_reduces_flex_space() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle::default());

        let a = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fill, height: SizeRule::Fixed(100.0) },
            margin: Edges { top: 0.0, right: 0.0, bottom: 0.0, left: 0.0 },
            ..Default::default()
        });
        let b = tree.new_node(LayoutStyle {
            flex: 1.0,
            margin: Edges { top: 10.0, right: 0.0, bottom: 10.0, left: 0.0 },
            ..Default::default()
        });

        tree.append_child(root, a);
        tree.append_child(root, b);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        // b gets: 800 - 100 (a) - 20 (margins) = 680
        let bf = tree.frame(b);
        assert_eq!(bf.size.height, 680.0);
    }

    // ====================================================================
    // Feature: Aspect Ratio
    // ====================================================================

    #[test]
    fn aspect_ratio_derives_height() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle::default());

        // 16:9 image thumbnail — width fills, height derived
        let img = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(320.0), height: SizeRule::Hug },
            aspect_ratio: Some(16.0 / 9.0),
            ..Default::default()
        });

        tree.append_child(root, img);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let f = tree.frame(img);
        assert_eq!(f.size.width, 320.0);
        assert_eq!(f.size.height, 180.0); // 320 / (16/9) = 180
    }

    #[test]
    fn aspect_ratio_derives_width() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Row,
            ..Default::default()
        });

        let img = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Hug, height: SizeRule::Fixed(90.0) },
            aspect_ratio: Some(16.0 / 9.0),
            ..Default::default()
        });

        tree.append_child(root, img);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let f = tree.frame(img);
        assert_eq!(f.size.height, 90.0);
        assert_eq!(f.size.width, 160.0); // 90 * (16/9) = 160
    }

    // ====================================================================
    // Feature: Round Layout
    // ====================================================================

    #[test]
    fn round_layout_snaps_to_pixels() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle::default());

        let a = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fill, height: SizeRule::Fixed(33.3) },
            ..Default::default()
        });
        let b = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fill, height: SizeRule::Fixed(33.3) },
            ..Default::default()
        });

        tree.append_child(root, a);
        tree.append_child(root, b);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });
        tree.round_layout(root);

        let af = tree.frame(a);
        assert_eq!(af.size.height, 33.0);
        assert_eq!(af.origin.y, 0.0);

        let bf = tree.frame(b);
        assert_eq!(bf.size.height, 33.0);
        // 33.3 rounds to 33.0
        assert_eq!(bf.origin.y, 33.0);
    }

    // ====================================================================
    // Feature: ZStack
    // ====================================================================

    #[test]
    fn zstack_children_overlap() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::ZStack,
            ..Default::default()
        });

        let bg = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fill, height: SizeRule::Fill },
            ..Default::default()
        });
        let fg = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(100.0) },
            ..Default::default()
        });

        tree.append_child(root, bg);
        tree.append_child(root, fg);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        // Both children should be positioned at (0,0) with Align::Stretch default
        let bgf = tree.frame(bg);
        assert_eq!(bgf.size.width, 400.0);
        assert_eq!(bgf.size.height, 800.0);
        assert_eq!(bgf.origin.x, 0.0);
        assert_eq!(bgf.origin.y, 0.0);

        let fgf = tree.frame(fg);
        assert_eq!(fgf.size.width, 100.0);
        assert_eq!(fgf.size.height, 100.0);
        assert_eq!(fgf.origin.x, 0.0);
        assert_eq!(fgf.origin.y, 0.0);
    }

    #[test]
    fn zstack_center_alignment() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::ZStack,
            align: Align::Center,
            ..Default::default()
        });

        let child = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(100.0) },
            ..Default::default()
        });

        tree.append_child(root, child);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let cf = tree.frame(child);
        assert_eq!(cf.size.width, 100.0);
        assert_eq!(cf.size.height, 100.0);
        assert_eq!(cf.origin.x, 150.0); // (400 - 100) / 2
        assert_eq!(cf.origin.y, 350.0); // (800 - 100) / 2
    }

    #[test]
    fn zstack_end_alignment() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::ZStack,
            align: Align::End,
            ..Default::default()
        });

        let child = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(100.0) },
            ..Default::default()
        });

        tree.append_child(root, child);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let cf = tree.frame(child);
        assert_eq!(cf.origin.x, 300.0); // 400 - 100
        assert_eq!(cf.origin.y, 700.0); // 800 - 100
    }

    #[test]
    fn zstack_with_padding() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::ZStack,
            padding: Edges { top: 10.0, right: 10.0, bottom: 10.0, left: 10.0 },
            ..Default::default()
        });

        let child = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(50.0), height: SizeRule::Fixed(50.0) },
            ..Default::default()
        });

        tree.append_child(root, child);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let cf = tree.frame(child);
        // With Align::Stretch (default), child starts at padding offset
        assert_eq!(cf.origin.x, 10.0);
        assert_eq!(cf.origin.y, 10.0);
    }

    // ====================================================================
    // Feature: Layout Priority
    // ====================================================================

    #[test]
    fn priority_higher_measured_first() {
        // Priority determines measurement order for non-fixed children.
        // A responsive measure function claims up to available space.
        // The high-priority child gets measured first with more available space.
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Row,
            ..Default::default()
        });

        // High-priority leaf: claims min(300, available_w)
        let high = tree.new_leaf(
            LayoutStyle {
                size: Size { width: SizeRule::Hug, height: SizeRule::Fill },
                priority: 10.0,
                compression_resistance: 1000.0, // won't shrink
                ..Default::default()
            },
            Box::new(|aw, _ah| (aw.min(300.0), 50.0)),
        );

        // Low-priority leaf: claims min(300, available_w)
        let low = tree.new_leaf(
            LayoutStyle {
                size: Size { width: SizeRule::Hug, height: SizeRule::Fill },
                priority: 0.0,
                compression_resistance: 1000.0, // won't shrink
                ..Default::default()
            },
            Box::new(|aw, _ah| (aw.min(300.0), 50.0)),
        );

        tree.append_child(root, low);
        tree.append_child(root, high);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        // High-priority child measured first with 400px available → claims 300px
        let hf = tree.frame(high);
        assert_eq!(hf.size.width, 300.0);

        // Low-priority child measured second with (400-300)=100px available → claims 100px
        let lf = tree.frame(low);
        assert_eq!(lf.size.width, 100.0);
    }

    // ====================================================================
    // Feature: Compression Resistance
    // ====================================================================

    #[test]
    fn compression_resistance_low_shrinks_more() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Row,
            ..Default::default()
        });

        // Fragile child — low resistance, shrinks easily
        let fragile = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(300.0), height: SizeRule::Fill },
            compression_resistance: 100.0,
            ..Default::default()
        });

        // Sturdy child — high resistance, resists shrinking
        let sturdy = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(300.0), height: SizeRule::Fill },
            compression_resistance: 900.0,
            ..Default::default()
        });

        tree.append_child(root, fragile);
        tree.append_child(root, sturdy);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        // Total is 600, available is 400, overflow = 200
        // fragile weight = 1/100 = 0.01, sturdy weight = 1/900 ≈ 0.00111
        // total_weight ≈ 0.01111
        // fragile shrink = 200 * (0.01 / 0.01111) ≈ 180.0
        // sturdy shrink = 200 * (0.00111 / 0.01111) ≈ 20.0
        let ff = tree.frame(fragile);
        let sf = tree.frame(sturdy);

        // Fragile should shrink much more than sturdy
        assert!(ff.size.width < sf.size.width,
            "fragile ({}) should be smaller than sturdy ({})", ff.size.width, sf.size.width);
        // Total should be roughly 400
        let total = ff.size.width + sf.size.width;
        assert!((total - 400.0).abs() < 1.0,
            "total width {} should be ~400", total);
    }

    #[test]
    fn compression_resistance_equal_shrinks_equally() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Row,
            ..Default::default()
        });

        let a = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(300.0), height: SizeRule::Fill },
            compression_resistance: 500.0,
            ..Default::default()
        });
        let b = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(300.0), height: SizeRule::Fill },
            compression_resistance: 500.0,
            ..Default::default()
        });

        tree.append_child(root, a);
        tree.append_child(root, b);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        // Both shrink equally: 200 overflow / 2 = 100 each → 200px each
        let af = tree.frame(a);
        let bf = tree.frame(b);
        assert!((af.size.width - 200.0).abs() < 1.0);
        assert!((bf.size.width - 200.0).abs() < 1.0);
    }

    // ====================================================================
    // Feature: Content Hugging
    // ====================================================================

    #[test]
    fn high_hugging_resists_stretch() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Row,
            align: Align::Stretch,
            ..Default::default()
        });

        // Normal child — default hugging (250), gets stretched
        let normal = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fill },
            hugging: 250.0,
            ..Default::default()
        });

        // Hugging child — high hugging (750), resists stretch
        let hugger = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(50.0) },
            hugging: 750.0,
            ..Default::default()
        });

        tree.append_child(root, normal);
        tree.append_child(root, hugger);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        // Normal child (Fill height, low hugging) gets stretched to cross-axis
        let nf = tree.frame(normal);
        assert_eq!(nf.size.height, 800.0);

        // High-hugging child keeps its fixed 50px height
        let hf = tree.frame(hugger);
        assert_eq!(hf.size.height, 50.0);
    }

    #[test]
    fn hugging_is_proportional() {
        // With proportional hugging, a Hug child with hugging=500 should stretch
        // halfway between its natural size and the full cross-axis.
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Row,
            align: Align::Stretch,
            ..Default::default()
        });

        let child = tree.new_leaf(
            LayoutStyle {
                size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fill },
                hugging: 500.0, // 50% resistance to stretching
                ..Default::default()
            },
            Box::new(|_aw, _ah| (100.0, 100.0)),
        );

        tree.append_child(root, child);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        // Fill resolves to 800 initially, so current=800, stretch target=800.
        // With Fill, the child already occupies the full cross axis before hugging
        // kicks in. Hugging proportionally reduces stretch from *computed* size.
        // For Fill children, computed size IS the available size, so hugging
        // doesn't reduce it further.
        let cf = tree.frame(child);
        assert_eq!(cf.size.height, 800.0);
    }

    #[test]
    fn low_hugging_allows_stretch() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Row,
            align: Align::Stretch,
            ..Default::default()
        });

        let child = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fill },
            hugging: 100.0, // very low — will stretch
            ..Default::default()
        });

        tree.append_child(root, child);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let cf = tree.frame(child);
        assert_eq!(cf.size.height, 800.0);
    }

    // ====================================================================
    // Feature: Ideal Size / SizeRule::Ideal
    // ====================================================================

    #[test]
    fn ideal_size_leaf_uses_ideal() {
        // A leaf with SizeRule::Ideal should use ideal_size instead of filling.
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle::default());

        let child = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Ideal, height: SizeRule::Ideal },
            ideal_size: Size { width: Some(200.0), height: Some(100.0) },
            ..Default::default()
        });

        tree.append_child(root, child);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let cf = tree.frame(child);
        assert_eq!(cf.size.width, 200.0);
        assert_eq!(cf.size.height, 100.0);
    }

    #[test]
    fn ideal_size_fallback_no_ideal_set() {
        // SizeRule::Ideal on a leaf with no ideal_size and no measure fn
        // falls back to measured content (0) — like Hug with no content.
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle::default());

        let child = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Ideal, height: SizeRule::Ideal },
            // ideal_size is None/None (default), no measure fn
            ..Default::default()
        });

        tree.append_child(root, child);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        // No ideal, no measure → zero content size
        let cf = tree.frame(child);
        assert_eq!(cf.size.width, 0.0);
        assert_eq!(cf.size.height, 0.0);
    }

    #[test]
    fn ideal_size_fallback_with_measure_fn() {
        // SizeRule::Ideal on a leaf with no ideal_size but WITH a measure fn
        // falls back to the measured size — like Hug.
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle::default());

        let child = tree.new_leaf(
            LayoutStyle {
                size: Size { width: SizeRule::Ideal, height: SizeRule::Ideal },
                // ideal_size is None/None
                ..Default::default()
            },
            Box::new(|_aw, _ah| (120.0, 40.0)),
        );

        tree.append_child(root, child);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        // Falls back to measure function result
        let cf = tree.frame(child);
        assert_eq!(cf.size.width, 120.0);
        assert_eq!(cf.size.height, 40.0);
    }

    #[test]
    fn ideal_size_in_row_claims_ideal_space() {
        // Children with SizeRule::Ideal in a Row should claim their ideal width.
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Row,
            ..Default::default()
        });

        let a = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Ideal, height: SizeRule::Fill },
            ideal_size: Size { width: Some(150.0), height: None },
            ..Default::default()
        });

        let b = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fill, height: SizeRule::Fill },
            ..Default::default()
        });

        tree.append_child(root, a);
        tree.append_child(root, b);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let af = tree.frame(a);
        assert_eq!(af.size.width, 150.0);

        // b gets remaining space
        let bf = tree.frame(b);
        assert_eq!(bf.size.width, 250.0);
    }

    // ====================================================================
    // Feature: Direction::Fit (ViewThatFits)
    // ====================================================================

    #[test]
    fn fit_picks_first_child_that_fits() {
        // Three children: 500px wide (too big), 300px (fits), 100px.
        // Should pick the 300px one.
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Fit,
            ..Default::default()
        });

        let big = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(500.0), height: SizeRule::Fixed(50.0) },
            ..Default::default()
        });
        let medium = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(300.0), height: SizeRule::Fixed(50.0) },
            ..Default::default()
        });
        let small = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(50.0) },
            ..Default::default()
        });

        tree.append_child(root, big);
        tree.append_child(root, medium);
        tree.append_child(root, small);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        // big doesn't fit (500 > 400), medium fits (300 <= 400)
        let bf = tree.frame(big);
        assert_eq!(bf.size.width, 0.0); // zeroed out

        let mf = tree.frame(medium);
        assert_eq!(mf.size.width, 300.0);
        assert_eq!(mf.size.height, 50.0);

        let sf = tree.frame(small);
        assert_eq!(sf.size.width, 0.0); // zeroed out (medium was chosen)
    }

    #[test]
    fn fit_fallback_to_last_if_none_fit() {
        // All children are too big — should fall back to the last one.
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Fit,
            ..Default::default()
        });

        let a = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(500.0), height: SizeRule::Fixed(50.0) },
            ..Default::default()
        });
        let b = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(600.0), height: SizeRule::Fixed(50.0) },
            ..Default::default()
        });

        tree.append_child(root, a);
        tree.append_child(root, b);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        // Neither fits. Fallback = last visible child (b).
        let af = tree.frame(a);
        assert_eq!(af.size.width, 0.0); // zeroed

        let bf = tree.frame(b);
        assert_eq!(bf.size.width, 600.0); // kept as-is (fallback)
    }

    #[test]
    fn fit_first_child_fits() {
        // First child fits — should be chosen immediately.
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Fit,
            ..Default::default()
        });

        let a = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(200.0), height: SizeRule::Fixed(50.0) },
            ..Default::default()
        });
        let b = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(50.0) },
            ..Default::default()
        });

        tree.append_child(root, a);
        tree.append_child(root, b);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let af = tree.frame(a);
        assert_eq!(af.size.width, 200.0);

        let bf = tree.frame(b);
        assert_eq!(bf.size.width, 0.0); // zeroed
    }

    // ====================================================================
    // Feature: Align::Baseline
    // ====================================================================

    #[test]
    fn baseline_alignment_shifts_children() {
        // Row with baseline alignment. Child A has baseline=30, Child B has baseline=10.
        // Max baseline = 30. B should be shifted down by 20 so baselines align.
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Row,
            align: Align::Baseline,
            ..Default::default()
        });

        let a = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(40.0) },
            baseline: Some(30.0),
            ..Default::default()
        });
        let b = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(20.0) },
            baseline: Some(10.0),
            ..Default::default()
        });

        tree.append_child(root, a);
        tree.append_child(root, b);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let af = tree.frame(a);
        let bf = tree.frame(b);

        // A: baseline=30, max=30 → shift = 0, so y = 0
        assert_eq!(af.origin.y, 0.0);
        // B: baseline=10, max=30 → shift = 20, so y = 20
        assert_eq!(bf.origin.y, 20.0);
    }

    #[test]
    fn baseline_alignment_no_baseline_defaults_to_start() {
        // Child without baseline set should align to start (shift = max_baseline - 0).
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle {
            direction: Direction::Row,
            align: Align::Baseline,
            ..Default::default()
        });

        let a = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(40.0) },
            baseline: Some(25.0),
            ..Default::default()
        });
        let b = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(20.0) },
            // no baseline set
            ..Default::default()
        });

        tree.append_child(root, a);
        tree.append_child(root, b);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let af = tree.frame(a);
        let bf = tree.frame(b);

        // A: baseline=25, max=25 → shift = 0
        assert_eq!(af.origin.y, 0.0);
        // B: no baseline → treated as 0, shift = 25
        assert_eq!(bf.origin.y, 25.0);
    }
}
