//! Safe area inset propagation.
//!
//! On mobile devices the "safe area" excludes the notch, home indicator,
//! status bar, etc. Taffy has no concept of this — you bolt it on from
//! the outside by repositioning the root and recomputing.
//!
//! Laffy propagates safe area insets **down the tree**. Any node can query
//! the remaining safe area insets at its position, allowing views deep in
//! the hierarchy to respond (e.g. a tab bar that hugs the bottom safe area).

use crate::geometry::Edges;
use crate::node::NodeId;

/// Compute the effective safe area insets at a given node, taking into
/// account how much padding/offset ancestors have already consumed.
///
/// For example, if the device has `top: 47` safe area and the root has
/// `padding.top: 47`, then children of root see `top: 0` — the inset
/// has been consumed.
pub fn remaining_safe_area(tree: &crate::tree::LayoutTree, node: NodeId) -> Edges<f32> {
    let global = tree.safe_area;

    // Walk up from node to root, summing consumed insets (padding + origin offset)
    let mut consumed = Edges::ZERO;
    let mut current = node;

    loop {
        let parent_id = match tree.arena.get(current) {
            Some(d) if d.parent != NodeId::NONE => d.parent,
            _ => break,
        };

        if let Some(parent_data) = tree.arena.get(parent_id) {
            consumed.top += parent_data.style.padding.top;
            consumed.bottom += parent_data.style.padding.bottom;
            consumed.left += parent_data.style.padding.left;
            consumed.right += parent_data.style.padding.right;
        }

        current = parent_id;
    }

    Edges {
        top: (global.top - consumed.top).max(0.0),
        right: (global.right - consumed.right).max(0.0),
        bottom: (global.bottom - consumed.bottom).max(0.0),
        left: (global.left - consumed.left).max(0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Size;
    use crate::style::*;
    use crate::tree::LayoutTree;

    #[test]
    fn safe_area_consumed_by_padding() {
        let mut tree = LayoutTree::new();
        tree.set_safe_area(Edges { top: 47.0, right: 0.0, bottom: 34.0, left: 0.0 });

        let root = tree.new_node(LayoutStyle {
            padding: Edges { top: 47.0, right: 0.0, bottom: 34.0, left: 0.0 },
            ..Default::default()
        });
        let child = tree.new_node(LayoutStyle::default());
        tree.append_child(root, child);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let remaining = remaining_safe_area(&tree, child);
        assert_eq!(remaining.top, 0.0);
        assert_eq!(remaining.bottom, 0.0);
    }

    #[test]
    fn safe_area_partially_consumed() {
        let mut tree = LayoutTree::new();
        tree.set_safe_area(Edges { top: 47.0, right: 0.0, bottom: 34.0, left: 0.0 });

        let root = tree.new_node(LayoutStyle {
            padding: Edges { top: 20.0, ..Edges::ZERO },
            ..Default::default()
        });
        let child = tree.new_node(LayoutStyle::default());
        tree.append_child(root, child);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let remaining = remaining_safe_area(&tree, child);
        assert_eq!(remaining.top, 27.0); // 47 - 20
        assert_eq!(remaining.bottom, 34.0); // unconsumed
    }
}
