//! Layout animation interpolation.
//!
//! Taffy computes one snapshot. For layout animations (a view moving from
//! position A to position B), you need two layout passes and interpolation.
//!
//! Laffy supports this natively: capture a [`Snapshot`], mutate styles,
//! compute again, then interpolate between the two snapshots at any `t`.

use crate::geometry::Rect;
use crate::node::NodeId;

/// A captured frame for one node.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// The node this frame belongs to.
    pub node: NodeId,
    /// The computed rectangle.
    pub rect: Rect,
}

/// A snapshot of all computed frames at a point in time.
#[derive(Debug, Clone)]
pub struct Snapshot {
    /// Frames indexed by arena slot (same order as `Arena::nodes`).
    pub frames: Vec<Option<Rect>>,
}

impl Snapshot {
    /// Capture the current layout state from a tree.
    pub fn capture(tree: &crate::tree::LayoutTree) -> Self {
        let frames = tree.arena.nodes.iter().map(|slot| {
            slot.as_ref().map(|d| d.frame)
        }).collect();
        Snapshot { frames }
    }

    /// Get the frame for a specific node.
    pub fn frame(&self, node: NodeId) -> Option<Rect> {
        self.frames.get(node.0).copied().flatten()
    }

    /// Linearly interpolate between two snapshots.
    ///
    /// `t = 0.0` → returns `self`, `t = 1.0` → returns `other`.
    /// Nodes that exist in only one snapshot use that snapshot's value.
    pub fn lerp(&self, other: &Snapshot, t: f32) -> Snapshot {
        let len = self.frames.len().max(other.frames.len());
        let mut out = Vec::with_capacity(len);

        for i in 0..len {
            let a = self.frames.get(i).copied().flatten();
            let b = other.frames.get(i).copied().flatten();
            let interpolated = match (a, b) {
                (Some(a), Some(b)) => Some(a.lerp(b, t)),
                (Some(a), None) => Some(a),
                (None, Some(b)) => Some(b),
                (None, None) => None,
            };
            out.push(interpolated);
        }

        Snapshot { frames: out }
    }
}

/// Extension methods on [`crate::tree::LayoutTree`] for animation.
impl crate::tree::LayoutTree {
    /// Capture a snapshot of the current layout for later interpolation.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot::capture(self)
    }
}

#[cfg(test)]
mod tests {
    use crate::geometry::Size;
    use crate::style::*;
    use crate::tree::LayoutTree;

    #[test]
    fn snapshot_lerp() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle::default());
        let child = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(50.0) },
            ..Default::default()
        });
        tree.append_child(root, child);

        // Layout pass 1
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });
        let snap_a = tree.snapshot();

        // Change style and layout pass 2
        tree.set_style(child, LayoutStyle {
            size: Size { width: SizeRule::Fixed(200.0), height: SizeRule::Fixed(100.0) },
            ..Default::default()
        });
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });
        let snap_b = tree.snapshot();

        // Interpolate at t=0.5
        let mid = snap_a.lerp(&snap_b, 0.5);
        let child_frame = mid.frame(child).unwrap();
        assert_eq!(child_frame.size.width, 150.0); // lerp(100, 200, 0.5)
        assert_eq!(child_frame.size.height, 75.0);  // lerp(50, 100, 0.5)
    }
}
