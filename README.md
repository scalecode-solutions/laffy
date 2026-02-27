# Laffy

A mobile-first, incremental UI layout engine for Rust. **Zero dependencies.**

Inspired by the domain of [Taffy](https://github.com/DioxusLabs/taffy) (CSS layout), but built from scratch with a completely different architecture optimized for native mobile and desktop apps.

## Why Laffy?

| Pain Point | Taffy | Laffy |
|---|---|---|
| **Split borrow** | `compute_layout_with_measure` takes `&mut self`; measure callback can't access the tree | Measure functions registered **per-node** — no global callback, no borrow conflict |
| **Parallel trees** | You maintain a shadow tree + `HashMap<NativeViewId, NodeId>` | The layout tree **is** the view tree — `set_tag()` for native bridging |
| **Root collapse** | Root defaults to zero size unless you set `Dimension::Length` | Root defaults to **fill available space** |
| **No incremental layout** | Every `compute_layout` recomputes the entire tree | Dirty flags propagate up; clean subtrees are skipped entirely |
| **Bloated Style** | `Style` is ~200+ bytes (every CSS property) | `LayoutStyle` is compact — just what mobile UI needs |
| **No safe area** | Bolt it on from outside | Safe area insets propagate **down the tree** — any view can query remaining insets |
| **No keyboard avoidance** | Not a concept | `set_keyboard_height()` — available height adjusts automatically |
| **No animation** | One snapshot | `snapshot()` + `lerp()` — compute layout at t=0 and t=1, interpolate |
| **ScrollView is a hack** | `overflow: Scroll` + content_size | First-class `ScrollAxis` with content size, insets, paging |
| **No virtualization** | 10,000 items = 10,000 nodes | `VirtualList` computes visible range — only render what's on screen |

## Quick Start

```rust
use laffy::*;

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

assert_eq!(tree.frame(root).size.height, 800.0);
assert_eq!(tree.frame(header).size.height, 100.0);
assert_eq!(tree.frame(body).size.height, 700.0);  // computed
```

## Core Concepts

### LayoutStyle

```rust
pub struct LayoutStyle {
    pub display: Display,              // Visible | Hidden
    pub position: Position,            // Relative | Absolute
    pub offset: Edges<f32>,            // for absolute positioning (top/right/bottom/left)
    pub direction: Direction,          // Row | Column | ZStack | Fit
    pub spacing: f32,                  // gap between children
    pub padding: Edges<f32>,           // inner padding
    pub margin: Edges<f32>,            // outer margin
    pub align: Align,                  // Start | Center | End | Stretch | Baseline
    pub justify: Justify,              // Start | Center | End | SpaceBetween | SpaceAround | SpaceEvenly
    pub size: Size<SizeRule>,          // Fill | Hug | Fixed(f32) | Fraction(f32) | Ideal
    pub min_size: Size<Option<f32>>,
    pub max_size: Size<Option<f32>>,
    pub flex: f32,                     // 0 = don't grow, 1+ = flex weight
    pub aspect_ratio: Option<f32>,     // width/height ratio — derive one axis from the other
    pub z_index: i16,                  // draw order for ZStack (higher = on top)
    pub priority: f32,                 // layout priority — who gets measured first (default 0)
    pub compression_resistance: f32,   // resist shrinking (default 750, higher = stiffer)
    pub hugging: f32,                  // resist growing beyond natural size (default 250)
    pub ideal_size: Size<Option<f32>>, // ideal width/height for SizeRule::Ideal
    pub baseline: Option<f32>,         // baseline offset from top (for Align::Baseline)
    pub scroll: ScrollAxis,            // None | Vertical | Horizontal | Both
}
```

### SizeRule

- **`Fill`** — expand to fill available space (default)
- **`Hug`** — shrink to fit content (uses measure function for leaves)
- **`Fixed(f32)`** — exact pixel size
- **`Fraction(f32)`** — share of remaining space (like CSS `fr`)
- **`Ideal`** — use the node's `ideal_size` for this axis (falls back to Hug if unset)

### Display (Visibility Toggle)

Hide a node without removing it from the tree — hidden nodes take zero space:

```rust
let toast = tree.new_node(LayoutStyle {
    display: Display::Hidden,
    ..Default::default()
});
// Later, show it:
tree.set_style(toast, LayoutStyle { display: Display::Visible, ..style });
```

### Absolute Positioning

Float a node out of flow, positioned relative to its parent's padding box:

```rust
let badge = tree.new_node(LayoutStyle {
    position: Position::Absolute,
    offset: Edges { top: 0.0, right: 8.0, bottom: 0.0, left: 0.0 },
    size: Size { width: SizeRule::Fixed(20.0), height: SizeRule::Fixed(20.0) },
    ..Default::default()
});
// Pinned to top-right of parent, doesn't affect sibling layout.
```

### Margin

Outer spacing per-child, independent of the parent's `spacing`:

```rust
let card = tree.new_node(LayoutStyle {
    margin: Edges { top: 16.0, right: 16.0, bottom: 16.0, left: 16.0 },
    ..Default::default()
});
```

### Aspect Ratio

Enforce width/height ratio — set one axis, derive the other:

```rust
let thumbnail = tree.new_node(LayoutStyle {
    size: Size { width: SizeRule::Fixed(320.0), height: SizeRule::Hug },
    aspect_ratio: Some(16.0 / 9.0),  // height = 320 / 1.778 = 180
    ..Default::default()
});
```

### ZStack (Overlapping Views)

Layer children on top of each other — like SwiftUI's `ZStack`.
Use `z_index` to control draw order (higher draws on top):

```rust
let stack = tree.new_node(LayoutStyle {
    direction: Direction::ZStack,
    align: Align::Center,
    ..Default::default()
});

let background = tree.new_node(LayoutStyle {
    size: Size { width: SizeRule::Fill, height: SizeRule::Fill },
    z_index: 0,
    ..Default::default()
});

let badge = tree.new_node(LayoutStyle {
    size: Size { width: SizeRule::Fixed(24.0), height: SizeRule::Fixed(24.0) },
    z_index: 1,  // draws on top
    ..Default::default()
});

tree.append_child(stack, background);
tree.append_child(stack, badge);
// Both children centered, badge overlaps background.
```

### Layout Priority

Control who gets measured first when space is tight — like SwiftUI's `.layoutPriority()`.
Higher-priority children claim space before lower-priority siblings:

```rust
let important = tree.new_node(LayoutStyle {
    priority: 10.0,  // measured first — gets its preferred size
    ..Default::default()
});

let secondary = tree.new_node(LayoutStyle {
    priority: 0.0,   // measured after — gets whatever space remains
    ..Default::default()
});
```

### Compression Resistance

Control who shrinks first during overflow — like UIKit's `contentCompressionResistancePriority`.
Higher resistance means the node resists shrinking below its natural size:

```rust
let label = tree.new_node(LayoutStyle {
    compression_resistance: 900.0,  // this label won't be crushed
    ..Default::default()
});

let spacer = tree.new_node(LayoutStyle {
    compression_resistance: 100.0,  // this spacer collapses first
    ..Default::default()
});
```

### Content Hugging

Prevent a node from stretching beyond its natural size — like UIKit's `contentHuggingPriority`.
Hugging is proportional (0–1000): at 0 the node stretches fully, at 1000 it resists completely.
Default is 250 (mostly stretches). A label might use 750 to keep its natural size:

```rust
let label = tree.new_node(LayoutStyle {
    hugging: 750.0,  // resists 75% of the stretch — stays close to natural size
    size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(30.0) },
    ..Default::default()
});
```

### Ideal Size (`SizeRule::Ideal`)

Use `ideal_size` to declare a node's preferred size — like SwiftUI's `idealWidth`/`idealHeight`.
Combined with `SizeRule::Ideal`, the node uses its ideal size instead of filling or hugging:

```rust
let card = tree.new_node(LayoutStyle {
    size: Size { width: SizeRule::Ideal, height: SizeRule::Ideal },
    ideal_size: Size { width: Some(300.0), height: Some(200.0) },
    ..Default::default()
});
// Card will be 300×200 regardless of available space.
// If ideal_size is None, falls back to Hug behavior.
```

### ViewThatFits (`Direction::Fit`)

Pick the first child that fits within available space — like SwiftUI's `ViewThatFits`.
Each child is measured; the first one whose size fits is displayed, the rest get zero frames:

```rust
let container = tree.new_node(LayoutStyle {
    direction: Direction::Fit,
    ..Default::default()
});

let wide_layout = tree.new_node(LayoutStyle {
    size: Size { width: SizeRule::Fixed(500.0), height: SizeRule::Fixed(50.0) },
    ..Default::default()
});
let compact_layout = tree.new_node(LayoutStyle {
    size: Size { width: SizeRule::Fixed(200.0), height: SizeRule::Fixed(80.0) },
    ..Default::default()
});

tree.append_child(container, wide_layout);
tree.append_child(container, compact_layout);
tree.compute_layout(container, Size { width: 400.0, height: 800.0 });
// wide_layout (500px) doesn't fit in 400px → zeroed out
// compact_layout (200px) fits → displayed
```

### Baseline Alignment (`Align::Baseline`)

Align children by their baseline — useful for text of different sizes sitting on a common line.
Set `baseline` on each child (offset from top to the baseline). Children without a baseline align to start:

```rust
let row = tree.new_node(LayoutStyle {
    direction: Direction::Row,
    align: Align::Baseline,
    ..Default::default()
});

let title = tree.new_node(LayoutStyle {
    size: Size { width: SizeRule::Fixed(200.0), height: SizeRule::Fixed(40.0) },
    baseline: Some(30.0),  // large text, baseline near bottom
    ..Default::default()
});
let subtitle = tree.new_node(LayoutStyle {
    size: Size { width: SizeRule::Fixed(100.0), height: SizeRule::Fixed(20.0) },
    baseline: Some(14.0),  // smaller text, baseline near middle
    ..Default::default()
});

tree.append_child(row, title);
tree.append_child(row, subtitle);
// subtitle shifts down 16px so both baselines align at y=30
```

### Per-Node Measure Functions

No split-borrow problem. Register a measure function on any leaf node:

```rust
let label = tree.new_leaf(
    LayoutStyle {
        size: Size { width: SizeRule::Hug, height: SizeRule::Hug },
        ..Default::default()
    },
    Box::new(|available_w, available_h| {
        // measure your text, image, etc.
        (120.0, 30.0)
    }),
);
```

### Incremental Layout

Only dirty subtrees are recomputed:

```rust
tree.compute_layout(root, screen_size);  // full layout
// ... later, one label changes ...
tree.mark_dirty(label);
tree.compute_layout(root, screen_size);  // only relayouts the dirty path
```

### Safe Area Insets

```rust
use laffy::safe_area::remaining_safe_area;

tree.set_safe_area(Edges { top: 47.0, bottom: 34.0, ..Edges::ZERO });

// Any view can check what's left:
let remaining = remaining_safe_area(&tree, some_deep_child);
// If ancestors consumed the inset via padding, remaining is reduced.
```

### Keyboard Avoidance

```rust
tree.set_keyboard_height(300.0);
tree.compute_layout(root, screen_size);
// Available height is automatically reduced by 300px.
```

### Layout Animation

```rust
let snap_before = tree.snapshot();
tree.set_style(view, new_style);
tree.compute_layout(root, screen_size);
let snap_after = tree.snapshot();

// Interpolate at any t ∈ [0, 1]
let mid = snap_before.lerp(&snap_after, 0.5);
let frame = mid.frame(view).unwrap();
```

### Virtualized Lists

```rust
use laffy::virtualize::*;

let list = VirtualList {
    item_count: 10_000,
    estimated_item_size: 44.0,
    overscan: 5,
};

let visible = compute_visible_range(&list, viewport_size, scroll_offset);
// visible.start..visible.end — only create nodes for these items
```

### Pixel Rounding

Snap all computed frames to integer pixels for crisp rendering:

```rust
tree.compute_layout(root, screen_size);
tree.round_layout(root);  // no more blurry borders on retina
```

### Debug Printing

```rust
laffy::debug::print_tree(&tree, root);
// [Col 400x800 @ (0,0)]
//   [Col 400x100 @ (0,0) h=fix(100)]
//   [Col 400x700 @ (0,100) flex=1]
```

## Architecture

```
src/
├── lib.rs          — crate root, re-exports
├── geometry.rs     — Point, Size, Rect, Edges
├── style.rs        — LayoutStyle, Display, Position, Direction, Align, Justify, SizeRule, ScrollAxis
├── node.rs         — NodeId, NodeData, Arena (vec-based allocator)
├── tree.rs         — LayoutTree (main API)
├── compute.rs      — incremental flex layout algorithm
├── scroll.rs       — scroll view state + content sizing
├── safe_area.rs    — safe area inset propagation
├── animate.rs      — layout snapshot + lerp interpolation
├── virtualize.rs   — windowed list visible-range computation
└── debug.rs        — pretty-print tree to terminal
```

## Design Principles

1. **The layout tree IS the view tree** — no parallel structures, no sync maps
2. **Compact styles** — 21 properties that cover 95% of mobile UI
3. **Incremental by default** — dirty flags propagate up, clean subtrees skip
4. **Mobile-native** — safe area, keyboard, scroll, virtualization are first-class
5. **No split-borrow** — per-node measure functions, not a global callback
6. **Root fills available space** — no "zero size root" bugs
7. **Zero dependencies** — pure Rust, no allocator tricks

## License

MIT
