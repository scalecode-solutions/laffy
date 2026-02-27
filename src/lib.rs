//! # Laffy
//!
//! A mobile-first, incremental UI layout engine for Rust.
//!
//! Laffy computes 2D positions and sizes for a tree of UI nodes using a
//! flex-based layout algorithm designed for mobile and desktop applications.
//!
//! ## Design Principles
//!
//! - **The layout tree IS the view tree** — no parallel shadow structures.
//! - **Compact styles** — `LayoutStyle` stays small; just what mobile UI needs.
//! - **Incremental** — dirty flags propagate up; only changed subtrees recompute.
//! - **Mobile-native** — safe area insets, keyboard avoidance, scroll views,
//!   and virtualization are first-class concepts.
//! - **No split-borrow footgun** — measurement callbacks are registered per-node,
//!   not passed globally during layout.
//! - **Root fills available space** by default.
//!
//! ## Quick Start
//!
//! ```rust
//! use laffy::*;
//!
//! let mut tree = LayoutTree::new();
//! let root = tree.new_node(LayoutStyle::default());
//!
//! let header = tree.new_node(LayoutStyle {
//!     size: Size { width: SizeRule::Fill, height: SizeRule::Fixed(100.0) },
//!     ..Default::default()
//! });
//!
//! let body = tree.new_node(LayoutStyle {
//!     flex: 1.0,
//!     ..Default::default()
//! });
//!
//! tree.append_child(root, header);
//! tree.append_child(root, body);
//!
//! tree.compute_layout(root, Size { width: 400.0, height: 800.0 });
//!
//! let root_frame = tree.frame(root);
//! assert_eq!(root_frame.size.width, 400.0);
//! assert_eq!(root_frame.size.height, 800.0);
//! ```

#![deny(unsafe_code)]
#![warn(missing_docs)]

pub mod geometry;
pub mod style;
pub mod node;
pub mod tree;
pub mod compute;
pub mod scroll;
pub mod safe_area;
pub mod animate;
pub mod virtualize;
pub mod debug;

pub use geometry::*;
pub use style::*;
pub use node::NodeId;
pub use tree::LayoutTree;
pub use animate::Frame as AnimFrame;
