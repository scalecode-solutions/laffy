//! Pretty-print a layout tree to the terminal for debugging.
//!
//! ```text
//! [Column 400×800 @ (0,0)]
//!   [Column 400×100 @ (0,0)]          ← header
//!   [Column 400×700 @ (0,100) flex=1]  ← body
//!     [Row 390×50 @ (5,105)]           ← row inside body
//! ```

use crate::node::NodeId;
use crate::style::{Direction, SizeRule, ScrollAxis};
use crate::tree::LayoutTree;
use std::fmt::Write;

/// Format a layout tree as a human-readable string.
pub fn fmt_tree(tree: &LayoutTree, root: NodeId) -> String {
    let mut buf = String::new();
    fmt_node(tree, root, 0, &mut buf);
    buf
}

/// Print a layout tree to stdout.
pub fn print_tree(tree: &LayoutTree, root: NodeId) {
    print!("{}", fmt_tree(tree, root));
}

fn fmt_node(tree: &LayoutTree, node: NodeId, depth: usize, buf: &mut String) {
    let indent = "  ".repeat(depth);
    let data = match tree.arena.get(node) {
        Some(d) => d,
        None => {
            let _ = writeln!(buf, "{indent}[INVALID NODE {:?}]", node);
            return;
        }
    };

    let frame = data.frame;
    let style = data.style;
    let dir_str = match style.direction {
        Direction::Row => "Row",
        Direction::Column => "Col",
        Direction::ZStack => "Z",
        Direction::Fit => "Fit",
    };

    let _ = write!(
        buf,
        "{indent}[{dir_str} {w:.0}x{h:.0} @ ({x:.0},{y:.0})",
        w = frame.size.width,
        h = frame.size.height,
        x = frame.origin.x,
        y = frame.origin.y,
    );

    if style.flex > 0.0 {
        let _ = write!(buf, " flex={:.0}", style.flex);
    }

    if style.spacing > 0.0 {
        let _ = write!(buf, " gap={:.0}", style.spacing);
    }

    if style.padding != crate::geometry::Edges::ZERO {
        let p = style.padding;
        let _ = write!(buf, " pad=({:.0},{:.0},{:.0},{:.0})", p.top, p.right, p.bottom, p.left);
    }

    match style.size.width {
        SizeRule::Fixed(v) => { let _ = write!(buf, " w=fix({v:.0})"); }
        SizeRule::Hug => { let _ = write!(buf, " w=hug"); }
        SizeRule::Fraction(f) => { let _ = write!(buf, " w={f:.1}fr"); }
        SizeRule::Ideal => { let _ = write!(buf, " w=ideal"); }
        SizeRule::Fill => {}
    }

    match style.size.height {
        SizeRule::Fixed(v) => { let _ = write!(buf, " h=fix({v:.0})"); }
        SizeRule::Hug => { let _ = write!(buf, " h=hug"); }
        SizeRule::Fraction(f) => { let _ = write!(buf, " h={f:.1}fr"); }
        SizeRule::Ideal => { let _ = write!(buf, " h=ideal"); }
        SizeRule::Fill => {}
    }

    if style.scroll != ScrollAxis::None {
        let _ = write!(buf, " scroll={:?}", style.scroll);
    }

    if data.tag != 0 {
        let _ = write!(buf, " tag={}", data.tag);
    }

    if data.dirty {
        let _ = write!(buf, " DIRTY");
    }

    let _ = writeln!(buf, "]");

    for &child in &data.children {
        fmt_node(tree, child, depth + 1, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Size;
    use crate::style::*;

    #[test]
    fn debug_output_contains_dimensions() {
        let mut tree = LayoutTree::new();
        let root = tree.new_node(LayoutStyle::default());
        let child = tree.new_node(LayoutStyle {
            size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(50.0) },
            ..Default::default()
        });
        tree.append_child(root, child);
        tree.compute_layout(root, Size { width: 400.0, height: 800.0 });

        let output = fmt_tree(&tree, root);
        assert!(output.contains("400x800"));
        assert!(output.contains("100x50"));
    }
}
