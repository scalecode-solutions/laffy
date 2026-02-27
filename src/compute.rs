//! Incremental flex layout algorithm.
//!
//! The core of Laffy: a multi-pass flex layout that respects dirty flags,
//! handles `SizeRule::Fill / Hug / Fixed / Fraction`, spacing, padding,
//! margin, alignment, justification, aspect ratio, absolute positioning,
//! display toggling, ZStack overlapping layout, layout priority,
//! compression resistance, content hugging, scroll-axis content sizing,
//! and pixel rounding.

use crate::geometry::{Edges, Point, Rect, Size};
use crate::node::{Arena, NodeId};
use crate::style::{Align, Direction, Display, Justify, LayoutStyle, Position, ScrollAxis, SizeRule};

/// Run layout on `node` given `available` space. Skips clean subtrees.
pub(crate) fn compute_layout(arena: &mut Arena, node: NodeId, available: Size) {
    let Some(data) = arena.get(node) else { return };
    if !data.dirty {
        return;
    }

    let style = data.style;

    // --- Hidden nodes ---
    if style.display == Display::Hidden {
        if let Some(data) = arena.get_mut(node) {
            data.frame = Rect::ZERO;
            data.dirty = false;
        }
        return;
    }

    let dir = style.direction;
    let padding = style.padding;

    // Resolve own size (before aspect ratio — that's applied at the end)
    let own_width = resolve_own_size_with_ideal(style.size.width, available.width, style.ideal_size.width);
    let own_height = resolve_own_size_with_ideal(style.size.height, available.height, style.ideal_size.height);

    let inner_w = (own_width - padding.horizontal()).max(0.0);
    let inner_h = (own_height - padding.vertical()).max(0.0);
    let inner = Size { width: inner_w, height: inner_h };

    let children: Vec<NodeId> = arena.get(node).map(|d| d.children.clone()).unwrap_or_default();

    if children.is_empty() {
        // Leaf node — try measure function
        let measured = measure_leaf(arena, node, inner);
        let final_w = if matches!(style.size.width, SizeRule::Hug | SizeRule::Ideal) {
            let ideal_or_measured = style.ideal_size.width.unwrap_or(measured.width);
            if matches!(style.size.width, SizeRule::Ideal) { ideal_or_measured + padding.horizontal() }
            else { measured.width + padding.horizontal() }
        } else {
            own_width
        };
        let final_h = if matches!(style.size.height, SizeRule::Hug | SizeRule::Ideal) {
            let ideal_or_measured = style.ideal_size.height.unwrap_or(measured.height);
            if matches!(style.size.height, SizeRule::Ideal) { ideal_or_measured + padding.horizontal() }
            else { measured.height + padding.vertical() }
        } else {
            own_height
        };

        let (final_w, final_h) = apply_aspect_ratio(final_w, final_h, style);
        let final_w = clamp_size(final_w, style.min_size.width, style.max_size.width);
        let final_h = clamp_size(final_h, style.min_size.height, style.max_size.height);

        if let Some(data) = arena.get_mut(node) {
            data.frame.size = Size { width: final_w, height: final_h };
            data.dirty = false;
        }
        return;
    }

    let ctx = LayoutCtx { node, style, dir, padding, inner_w, inner_h, inner, available };

    // --- Dispatch to ZStack, Fit, or Row/Column ---
    match dir {
        Direction::ZStack => compute_zstack(arena, &ctx, &children),
        Direction::Fit => compute_fit(arena, &ctx, &children),
        _ => compute_flex(arena, &ctx, &children),
    }
}

/// Bundled parameters passed from `compute_layout` to sub-layout functions.
struct LayoutCtx {
    node: NodeId,
    style: LayoutStyle,
    dir: Direction,
    padding: Edges<f32>,
    inner_w: f32,
    inner_h: f32,
    inner: Size,
    available: Size,
}

// ---------------------------------------------------------------------------
// ZStack layout — children overlap, positioned by alignment
// ---------------------------------------------------------------------------

fn compute_zstack(
    arena: &mut Arena,
    ctx: &LayoutCtx,
    children: &[NodeId],
) {
    let LayoutCtx { node, style, padding, inner_w, inner_h, available, .. } = *ctx;
    let mut max_child_w: f32 = 0.0;
    let mut max_child_h: f32 = 0.0;

    // Lay out each visible child with full inner space
    for &child_id in children {
        let child_disp_pos = arena.get(child_id).map(|d| (d.style.display, d.style.position));
        match child_disp_pos {
            Some((Display::Hidden, _)) => {
                compute_layout(arena, child_id, Size::ZERO);
                continue;
            }
            Some((_, Position::Absolute)) => {
                // Absolute children in ZStack — same as in flex
                layout_absolute_child(arena, child_id, padding, inner_w, inner_h);
                continue;
            }
            _ => {}
        }

        let child_margin = arena.get(child_id).map(|d| d.style.margin).unwrap_or(Edges::ZERO);
        let avail_w = (inner_w - child_margin.horizontal()).max(0.0);
        let avail_h = (inner_h - child_margin.vertical()).max(0.0);
        compute_layout(arena, child_id, Size { width: avail_w, height: avail_h });

        let child_w = arena.get(child_id).map(|d| d.frame.size.width).unwrap_or(0.0);
        let child_h = arena.get(child_id).map(|d| d.frame.size.height).unwrap_or(0.0);

        // Position using alignment on both axes
        let x = align_offset_1d(style.align, inner_w, child_w + child_margin.horizontal())
            + padding.left + child_margin.left;
        let y = align_offset_1d(style.align, inner_h, child_h + child_margin.vertical())
            + padding.top + child_margin.top;

        if let Some(cd) = arena.get_mut(child_id) {
            cd.frame.origin = Point { x, y };
        }

        max_child_w = max_child_w.max(child_w + child_margin.horizontal());
        max_child_h = max_child_h.max(child_h + child_margin.vertical());
    }

    // Resolve own size — Hug/Ideal wraps to largest child (Ideal prefers ideal_size)
    let final_w = if matches!(style.size.width, SizeRule::Hug | SizeRule::Ideal) {
        if matches!(style.size.width, SizeRule::Ideal) {
            style.ideal_size.width.unwrap_or(max_child_w) + padding.horizontal()
        } else {
            max_child_w + padding.horizontal()
        }
    } else {
        resolve_own_size_with_ideal(style.size.width, available.width, style.ideal_size.width)
    };
    let final_h = if matches!(style.size.height, SizeRule::Hug | SizeRule::Ideal) {
        if matches!(style.size.height, SizeRule::Ideal) {
            style.ideal_size.height.unwrap_or(max_child_h) + padding.vertical()
        } else {
            max_child_h + padding.vertical()
        }
    } else {
        resolve_own_size_with_ideal(style.size.height, available.height, style.ideal_size.height)
    };

    let (fw, fh) = apply_aspect_ratio(final_w, final_h, style);
    let fw = clamp_size(fw, style.min_size.width, style.max_size.width);
    let fh = clamp_size(fh, style.min_size.height, style.max_size.height);

    if let Some(data) = arena.get_mut(node) {
        data.frame.size = Size { width: fw, height: fh };
        data.dirty = false;
    }
}

// ---------------------------------------------------------------------------
// Fit layout — pick first child that fits (like SwiftUI ViewThatFits)
// ---------------------------------------------------------------------------

fn compute_fit(
    arena: &mut Arena,
    ctx: &LayoutCtx,
    children: &[NodeId],
) {
    let LayoutCtx { node, style, padding, inner_w, inner_h, available, .. } = *ctx;

    let mut chosen: Option<NodeId> = None;

    // Try each child: measure it, check if it fits within inner space.
    for &child_id in children {
        let child_disp = arena.get(child_id).map(|d| d.style.display);
        if matches!(child_disp, Some(Display::Hidden)) {
            compute_layout(arena, child_id, Size::ZERO);
            continue;
        }

        let child_margin = arena.get(child_id).map(|d| d.style.margin).unwrap_or(Edges::ZERO);
        let avail_w = (inner_w - child_margin.horizontal()).max(0.0);
        let avail_h = (inner_h - child_margin.vertical()).max(0.0);
        compute_layout(arena, child_id, Size { width: avail_w, height: avail_h });

        let cw = arena.get(child_id).map(|d| d.frame.size.width).unwrap_or(0.0);
        let ch = arena.get(child_id).map(|d| d.frame.size.height).unwrap_or(0.0);

        if chosen.is_none() && cw + child_margin.horizontal() <= inner_w + 0.01
            && ch + child_margin.vertical() <= inner_h + 0.01
        {
            // This child fits — position it
            let x = padding.left + child_margin.left;
            let y = padding.top + child_margin.top;
            if let Some(cd) = arena.get_mut(child_id) {
                cd.frame.origin = Point { x, y };
            }
            chosen = Some(child_id);
        } else if chosen.is_some() {
            // Already found a fit — zero out remaining children
            if let Some(cd) = arena.get_mut(child_id) {
                cd.frame = Rect::ZERO;
            }
        }
    }

    // If no child fits, use the last visible child as fallback
    if chosen.is_none() {
        if let Some(&last) = children.iter().rev().find(|&&id| {
            arena.get(id).map(|d| d.style.display != Display::Hidden).unwrap_or(false)
        }) {
            let child_margin = arena.get(last).map(|d| d.style.margin).unwrap_or(Edges::ZERO);
            let x = padding.left + child_margin.left;
            let y = padding.top + child_margin.top;
            if let Some(cd) = arena.get_mut(last) {
                cd.frame.origin = Point { x, y };
            }
            chosen = Some(last);
        }
    }

    // Zero out non-chosen children
    for &child_id in children {
        if Some(child_id) != chosen {
            let is_hidden = arena.get(child_id).map(|d| d.style.display == Display::Hidden).unwrap_or(true);
            if !is_hidden {
                if let Some(cd) = arena.get_mut(child_id) {
                    cd.frame = Rect::ZERO;
                }
            }
        }
    }

    // Resolve own size — Hug wraps to chosen child's size
    let (chosen_w, chosen_h) = chosen.map(|id| {
        let cm = arena.get(id).map(|d| d.style.margin).unwrap_or(Edges::ZERO);
        let cw = arena.get(id).map(|d| d.frame.size.width).unwrap_or(0.0);
        let ch = arena.get(id).map(|d| d.frame.size.height).unwrap_or(0.0);
        (cw + cm.horizontal(), ch + cm.vertical())
    }).unwrap_or((0.0, 0.0));

    let final_w = if matches!(style.size.width, SizeRule::Hug | SizeRule::Ideal) {
        if matches!(style.size.width, SizeRule::Ideal) {
            style.ideal_size.width.unwrap_or(chosen_w) + padding.horizontal()
        } else {
            chosen_w + padding.horizontal()
        }
    } else {
        resolve_own_size_with_ideal(style.size.width, available.width, style.ideal_size.width)
    };
    let final_h = if matches!(style.size.height, SizeRule::Hug | SizeRule::Ideal) {
        if matches!(style.size.height, SizeRule::Ideal) {
            style.ideal_size.height.unwrap_or(chosen_h) + padding.vertical()
        } else {
            chosen_h + padding.vertical()
        }
    } else {
        resolve_own_size_with_ideal(style.size.height, available.height, style.ideal_size.height)
    };

    let (fw, fh) = apply_aspect_ratio(final_w, final_h, style);
    let fw = clamp_size(fw, style.min_size.width, style.max_size.width);
    let fh = clamp_size(fh, style.min_size.height, style.max_size.height);

    if let Some(data) = arena.get_mut(node) {
        data.frame.size = Size { width: fw, height: fh };
        data.dirty = false;
    }
}

// ---------------------------------------------------------------------------
// Row / Column flex layout
// ---------------------------------------------------------------------------

fn compute_flex(
    arena: &mut Arena,
    ctx: &LayoutCtx,
    children: &[NodeId],
) {
    let LayoutCtx { node, style, dir, padding, inner_w, inner_h, inner, available } = *ctx;
    // --- Partition children into flow vs absolute ---
    let mut flow_children: Vec<NodeId> = Vec::new();
    let mut abs_children: Vec<NodeId> = Vec::new();
    for &child_id in children {
        match arena.get(child_id).map(|d| (d.style.display, d.style.position)) {
            Some((Display::Hidden, _)) => {
                compute_layout(arena, child_id, Size::ZERO);
            }
            Some((_, Position::Absolute)) => abs_children.push(child_id),
            _ => flow_children.push(child_id),
        }
    }

    let flow_count = flow_children.len();
    let total_spacing = if flow_count > 1 {
        style.spacing * (flow_count as f32 - 1.0)
    } else {
        0.0
    };

    // Scroll containers give children unlimited space on the scroll axis.
    // This prevents overflow shrinking inside scroll views — content extends
    // beyond the viewport and the user scrolls to see it.
    let scrolls_main = match dir {
        Direction::Column => style.scroll.scrolls_vertical(),
        Direction::Row => style.scroll.scrolls_horizontal(),
        _ => false,
    };
    let effective_main = if scrolls_main { f32::MAX } else { inner.main(dir) };
    let main_available = effective_main - total_spacing;
    let cross_available = inner.cross(dir);

    // --- Phase 1: measure non-flex children in PRIORITY ORDER ---
    // Higher-priority children get measured first and claim space before lower ones.
    // We build indices sorted by priority (descending), then process them.
    let mut child_infos: Vec<ChildInfo> = Vec::with_capacity(flow_count);
    for &child_id in &flow_children {
        let child_style = match arena.get(child_id) {
            Some(d) => d.style,
            None => continue,
        };
        let margin_main = child_style.margin.main(dir);
        let flex = effective_flex(child_style, dir);
        child_infos.push(ChildInfo {
            id: child_id,
            flex,
            main_size: 0.0,
            margin_main,
            priority: child_style.priority,
            compression_resistance: child_style.compression_resistance,
        });
    }

    // Sort indices by priority (descending) for measurement order
    let mut priority_order: Vec<usize> = (0..child_infos.len()).collect();
    priority_order.sort_by(|&a, &b| {
        child_infos[b].priority.partial_cmp(&child_infos[a].priority).unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut fixed_main_total: f32 = 0.0;
    let mut total_flex: f32 = 0.0;

    for &idx in &priority_order {
        let info = &child_infos[idx];
        if info.flex > 0.0 {
            total_flex += info.flex;
            fixed_main_total += info.margin_main;
        } else {
            let remaining_for_this = (main_available - fixed_main_total).max(0.0);
            let child_style = arena.get(info.id).map(|d| d.style).unwrap_or_default();
            let child_avail = child_available(child_style, dir, remaining_for_this, cross_available);
            compute_layout(arena, info.id, child_avail);
            let child_main = arena.get(info.id).map(|d| d.frame.size.main(dir)).unwrap_or(0.0);
            fixed_main_total += child_main + info.margin_main;
            // Update main_size in-place
            child_infos[idx].main_size = child_main;
        }
    }

    // --- Phase 2: distribute remaining main-axis space to flex children ---
    let remaining = (main_available - fixed_main_total).max(0.0);
    for info in &mut child_infos {
        if info.flex > 0.0 {
            let share = if total_flex > 0.0 { remaining * (info.flex / total_flex) } else { 0.0 };
            let mut child_avail = Size { width: 0.0, height: 0.0 };
            child_avail.set_main(dir, share);
            child_avail.set_cross(dir, cross_available);
            compute_layout(arena, info.id, child_avail);
            info.main_size = arena.get(info.id).map(|d| d.frame.size.main(dir)).unwrap_or(share);
        }
    }

    // --- Phase 2b: overflow shrink using compression_resistance ---
    let total_main: f32 = child_infos.iter().map(|i| i.main_size + i.margin_main).sum();
    let overflow = total_main - main_available;
    if overflow > 0.0 {
        distribute_shrink(&mut child_infos, overflow, dir, arena);
    }

    // --- Phase 3: position flow children ---
    let actual_main_total: f32 = child_infos.iter()
        .map(|i| i.main_size + i.margin_main)
        .sum::<f32>() + total_spacing;
    let extra_space = (inner.main(dir) - actual_main_total).max(0.0);

    let (mut cursor, gap_extra) = justify_offsets(style.justify, extra_space, flow_count);
    cursor += padding.main_start(dir);

    let mut content_cross_extent: f32 = 0.0;

    // For baseline alignment: find the maximum baseline offset among children.
    let max_baseline = if style.align == Align::Baseline {
        child_infos.iter()
            .filter_map(|info| arena.get(info.id).and_then(|d| d.style.baseline))
            .fold(0.0_f32, f32::max)
    } else {
        0.0
    };

    for (i, info) in child_infos.iter().enumerate() {
        if i > 0 {
            cursor += style.spacing + gap_extra;
        }

        let child_margin = arena.get(info.id).map(|d| d.style.margin).unwrap_or(Edges::ZERO);
        cursor += child_margin.main_start(dir);

        let child_cross_size = arena.get(info.id).map(|d| d.frame.size.cross(dir)).unwrap_or(0.0);
        let margin_cross_start = child_margin.cross_start(dir);
        let child_cross_total = child_cross_size + child_margin.cross(dir);

        // Baseline alignment: shift so each child's baseline aligns to max_baseline
        let cross_offset = if style.align == Align::Baseline {
            let child_baseline = arena.get(info.id).and_then(|d| d.style.baseline).unwrap_or(0.0);
            let baseline_shift = max_baseline - child_baseline;
            padding.cross_start(dir) + margin_cross_start + baseline_shift
        } else {
            align_offset(style.align, cross_available, child_cross_total)
                + padding.cross_start(dir)
                + margin_cross_start
        };

        // Apply stretch — respecting hugging priority (proportional, like UIKit).
        // hugging is 0..1000. At 0 → full stretch. At 1000 → no stretch.
        // Default 250 → mostly stretches. Default compression 750 → mostly resists.
        // We interpolate: stretch_amount = full_stretch * (1 - hugging/1000).
        if style.align == Align::Stretch {
            let (child_cross_rule, child_hugging) = arena.get(info.id)
                .map(|d| (cross_rule(d.style, dir), d.style.hugging))
                .unwrap_or((SizeRule::Fill, 250.0));
            if matches!(child_cross_rule, SizeRule::Fill) {
                let max_stretch = (cross_available - child_margin.cross(dir)).max(0.0);
                let current = child_cross_size;
                let hug_factor = (child_hugging / 1000.0).clamp(0.0, 1.0);
                let target = current + (max_stretch - current) * (1.0 - hug_factor);
                if let Some(child_data) = arena.get_mut(info.id) {
                    child_data.frame.size.set_cross(dir, target);
                }
            }
        }

        if let Some(child_data) = arena.get_mut(info.id) {
            match dir {
                Direction::Row => {
                    child_data.frame.origin = Point { x: cursor, y: cross_offset };
                }
                Direction::Column | Direction::ZStack | Direction::Fit => {
                    child_data.frame.origin = Point { x: cross_offset, y: cursor };
                }
            }
        }

        content_cross_extent = content_cross_extent.max(child_cross_size);
        cursor += info.main_size + child_margin.main_end(dir);
    }
    let content_main_extent = cursor - padding.main_start(dir);

    // --- Phase 4: lay out absolute children ---
    for &child_id in &abs_children {
        layout_absolute_child(arena, child_id, padding, inner_w, inner_h);
    }

    // --- Phase 5: resolve own size for Hug/Ideal + aspect ratio ---
    let final_main = match main_rule(style, dir) {
        SizeRule::Hug => content_main_extent + padding.main(dir),
        SizeRule::Ideal => ideal_main(style, dir)
            .map(|v| v + padding.main(dir))
            .unwrap_or(content_main_extent + padding.main(dir)),
        _ => own_size_for_axis(style, dir, available),
    };
    let final_cross = match cross_rule(style, dir) {
        SizeRule::Hug => content_cross_extent + padding.cross(dir),
        SizeRule::Ideal => ideal_cross(style, dir)
            .map(|v| v + padding.cross(dir))
            .unwrap_or(content_cross_extent + padding.cross(dir)),
        _ => own_size_for_axis_cross(style, dir, available),
    };

    let mut final_size = Size { width: 0.0, height: 0.0 };
    final_size.set_main(dir, final_main);
    final_size.set_cross(dir, final_cross);

    let (fw, fh) = apply_aspect_ratio(final_size.width, final_size.height, style);
    final_size.width = clamp_size(fw, style.min_size.width, style.max_size.width);
    final_size.height = clamp_size(fh, style.min_size.height, style.max_size.height);

    if let Some(data) = arena.get_mut(node) {
        data.frame.size = final_size;

        // Content size for scroll views
        if data.style.scroll != ScrollAxis::None {
            let mut cs = Size { width: 0.0, height: 0.0 };
            cs.set_main(dir, content_main_extent);
            cs.set_cross(dir, content_cross_extent);
            data.content_size = Some(cs);
        }

        data.dirty = false;
    }
}

// ---------------------------------------------------------------------------
// Shared: absolute child positioning
// ---------------------------------------------------------------------------

fn layout_absolute_child(
    arena: &mut Arena,
    child_id: NodeId,
    padding: Edges<f32>,
    inner_w: f32,
    inner_h: f32,
) {
    let child_style = match arena.get(child_id) {
        Some(d) => d.style,
        None => return,
    };

    let child_avail = Size { width: inner_w, height: inner_h };
    compute_layout(arena, child_id, child_avail);

    // Position using offset (top/left take priority)
    let child_w = arena.get(child_id).map(|d| d.frame.size.width).unwrap_or(0.0);
    let child_h = arena.get(child_id).map(|d| d.frame.size.height).unwrap_or(0.0);

    let x = if child_style.offset.left != 0.0 || child_style.offset.right == 0.0 {
        padding.left + child_style.offset.left
    } else {
        padding.left + inner_w - child_w - child_style.offset.right
    };

    let y = if child_style.offset.top != 0.0 || child_style.offset.bottom == 0.0 {
        padding.top + child_style.offset.top
    } else {
        padding.top + inner_h - child_h - child_style.offset.bottom
    };

    if let Some(child_data) = arena.get_mut(child_id) {
        child_data.frame.origin = Point { x, y };
    }
}

// ---------------------------------------------------------------------------
// Overflow shrink distribution
// ---------------------------------------------------------------------------

/// Distribute `overflow` pixels of shrinkage across children, weighted by
/// inverse compression_resistance. Children with lower resistance shrink more.
fn distribute_shrink(infos: &mut [ChildInfo], overflow: f32, dir: Direction, arena: &mut Arena) {
    // Weight = 1 / compression_resistance (higher resistance → lower weight → less shrink)
    let total_weight: f32 = infos.iter()
        .filter(|i| i.main_size > 0.0)
        .map(|i| 1.0 / i.compression_resistance.max(1.0))
        .sum();

    if total_weight <= 0.0 {
        return;
    }

    for info in infos.iter_mut() {
        if info.main_size <= 0.0 {
            continue;
        }
        let weight = 1.0 / info.compression_resistance.max(1.0);
        let shrink = (overflow * (weight / total_weight)).min(info.main_size);
        info.main_size = (info.main_size - shrink).max(0.0);
        // Update the actual frame
        if let Some(child_data) = arena.get_mut(info.id) {
            child_data.frame.size.set_main(dir, info.main_size);
        }
    }
}

/// Round all layout frames in the subtree to integer pixel boundaries.
///
/// Call this after `compute_layout` for crisp rendering on retina displays.
/// Rounding is cumulative: each child's origin is rounded relative to the
/// parent so sub-pixel drift doesn't accumulate.
pub(crate) fn round_layout(arena: &mut Arena, node: NodeId) {
    if let Some(data) = arena.get_mut(node) {
        data.frame.origin.x = data.frame.origin.x.round();
        data.frame.origin.y = data.frame.origin.y.round();
        data.frame.size.width = data.frame.size.width.round();
        data.frame.size.height = data.frame.size.height.round();
    }

    let children: Vec<NodeId> = arena.get(node).map(|d| d.children.clone()).unwrap_or_default();
    for child in children {
        round_layout(arena, child);
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

struct ChildInfo {
    id: NodeId,
    flex: f32,
    main_size: f32,
    margin_main: f32,
    #[allow(dead_code)]
    priority: f32,
    compression_resistance: f32,
}

fn effective_flex(style: LayoutStyle, dir: Direction) -> f32 {
    if style.flex > 0.0 {
        return style.flex;
    }
    let rule = main_rule(style, dir);
    match rule {
        SizeRule::Fraction(f) => f,
        _ => 0.0,
    }
}

fn main_rule(style: LayoutStyle, dir: Direction) -> SizeRule {
    match dir {
        Direction::Row => style.size.width,
        Direction::Column | Direction::ZStack | Direction::Fit => style.size.height,
    }
}

fn cross_rule(style: LayoutStyle, dir: Direction) -> SizeRule {
    match dir {
        Direction::Row => style.size.height,
        Direction::Column | Direction::ZStack | Direction::Fit => style.size.width,
    }
}

fn resolve_own_size_with_ideal(rule: SizeRule, available: f32, ideal: Option<f32>) -> f32 {
    match rule {
        SizeRule::Fill => available,
        SizeRule::Hug => available, // will shrink later
        SizeRule::Fixed(v) => v,
        SizeRule::Fraction(_) => available,
        SizeRule::Ideal => ideal.unwrap_or(available), // ideal if set, else like Hug
    }
}

fn ideal_main(style: LayoutStyle, dir: Direction) -> Option<f32> {
    match dir {
        Direction::Row => style.ideal_size.width,
        Direction::Column | Direction::ZStack | Direction::Fit => style.ideal_size.height,
    }
}

fn ideal_cross(style: LayoutStyle, dir: Direction) -> Option<f32> {
    match dir {
        Direction::Row => style.ideal_size.height,
        Direction::Column | Direction::ZStack | Direction::Fit => style.ideal_size.width,
    }
}

fn own_size_for_axis(style: LayoutStyle, dir: Direction, available: Size) -> f32 {
    let rule = main_rule(style, dir);
    resolve_own_size_with_ideal(rule, available.main(dir), ideal_main(style, dir))
}

fn own_size_for_axis_cross(style: LayoutStyle, dir: Direction, available: Size) -> f32 {
    let rule = cross_rule(style, dir);
    resolve_own_size_with_ideal(rule, available.cross(dir), ideal_cross(style, dir))
}

fn child_available(child_style: LayoutStyle, parent_dir: Direction, main_avail: f32, cross_avail: f32) -> Size {
    let mut s = Size { width: 0.0, height: 0.0 };
    let margin = child_style.margin;
    let mr = main_rule(child_style, parent_dir);
    let main = match mr {
        SizeRule::Fixed(v) => v,
        SizeRule::Ideal => ideal_main(child_style, parent_dir)
            .unwrap_or((main_avail - margin.main(parent_dir)).max(0.0)),
        _ => (main_avail - margin.main(parent_dir)).max(0.0),
    };
    let cr = cross_rule(child_style, parent_dir);
    let cross = match cr {
        SizeRule::Fixed(v) => v,
        SizeRule::Ideal => ideal_cross(child_style, parent_dir)
            .unwrap_or((cross_avail - margin.cross(parent_dir)).max(0.0)),
        _ => (cross_avail - margin.cross(parent_dir)).max(0.0),
    };
    s.set_main(parent_dir, main);
    s.set_cross(parent_dir, cross);
    s
}

/// Apply aspect ratio: if set and one axis is Hug, derive it from the other.
/// `ratio = width / height`, so `width = height * ratio`.
fn apply_aspect_ratio(w: f32, h: f32, style: LayoutStyle) -> (f32, f32) {
    match style.aspect_ratio {
        Some(ratio) if ratio > 0.0 => {
            let w_is_hug = matches!(style.size.width, SizeRule::Hug);
            let h_is_hug = matches!(style.size.height, SizeRule::Hug);
            match (w_is_hug, h_is_hug) {
                // Height is known, derive width
                (true, false) => (h * ratio, h),
                // Width is known, derive height
                (false, true) => (w, w / ratio),
                // Both known or both hug — use width as authority
                (false, false) => (w, w / ratio),
                (true, true) => (w, h), // both hug, can't derive — keep as-is
            }
        }
        _ => (w, h),
    }
}

fn clamp_size(v: f32, min: Option<f32>, max: Option<f32>) -> f32 {
    let v = if let Some(lo) = min { v.max(lo) } else { v };
    if let Some(hi) = max { v.min(hi) } else { v }
}

fn measure_leaf(arena: &mut Arena, node: NodeId, inner: Size) -> Size {
    // Temporarily take the measure fn out to avoid borrow conflict
    let measure = arena.get_mut(node).and_then(|d| d.measure.take());
    let result = if let Some(ref f) = measure {
        let (w, h) = f(inner.width, inner.height);
        Size { width: w, height: h }
    } else {
        Size::ZERO
    };
    // Put it back
    if let (Some(m), Some(d)) = (measure, arena.get_mut(node)) {
        d.measure = Some(m);
    }
    result
}

/// Returns `(start_offset, extra_gap_between_children)`.
fn justify_offsets(justify: Justify, extra: f32, count: usize) -> (f32, f32) {
    if count == 0 {
        return (0.0, 0.0);
    }
    match justify {
        Justify::Start => (0.0, 0.0),
        Justify::End => (extra, 0.0),
        Justify::Center => (extra * 0.5, 0.0),
        Justify::SpaceBetween => {
            if count <= 1 {
                (0.0, 0.0)
            } else {
                (0.0, extra / (count as f32 - 1.0))
            }
        }
        Justify::SpaceAround => {
            let gap = extra / count as f32;
            (gap * 0.5, gap)
        }
        Justify::SpaceEvenly => {
            let gap = extra / (count as f32 + 1.0);
            (gap, gap)
        }
    }
}

fn align_offset(align: Align, available: f32, child_size: f32) -> f32 {
    match align {
        Align::Start | Align::Stretch | Align::Baseline => 0.0,
        Align::Center => (available - child_size) * 0.5,
        Align::End => available - child_size,
    }
}

/// Single-axis alignment offset for ZStack (works for both x and y).
fn align_offset_1d(align: Align, available: f32, child_total: f32) -> f32 {
    match align {
        Align::Start | Align::Stretch | Align::Baseline => 0.0,
        Align::Center => ((available - child_total) * 0.5).max(0.0),
        Align::End => (available - child_total).max(0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn justify_space_between_two() {
        let (start, gap) = justify_offsets(Justify::SpaceBetween, 100.0, 3);
        assert_eq!(start, 0.0);
        assert!((gap - 50.0).abs() < 0.001);
    }

    #[test]
    fn clamp_works() {
        assert_eq!(clamp_size(50.0, Some(60.0), None), 60.0);
        assert_eq!(clamp_size(50.0, None, Some(40.0)), 40.0);
        assert_eq!(clamp_size(50.0, Some(10.0), Some(100.0)), 50.0);
    }

    #[test]
    fn aspect_ratio_width_from_height() {
        let style = LayoutStyle {
            size: Size { width: SizeRule::Hug, height: SizeRule::Fixed(100.0) },
            aspect_ratio: Some(2.0), // width = height * 2
            ..Default::default()
        };
        let (w, h) = apply_aspect_ratio(0.0, 100.0, style);
        assert_eq!(w, 200.0);
        assert_eq!(h, 100.0);
    }

    #[test]
    fn aspect_ratio_height_from_width() {
        let style = LayoutStyle {
            size: Size { width: SizeRule::Fixed(200.0), height: SizeRule::Hug },
            aspect_ratio: Some(2.0), // height = width / 2
            ..Default::default()
        };
        let (w, h) = apply_aspect_ratio(200.0, 0.0, style);
        assert_eq!(w, 200.0);
        assert_eq!(h, 100.0);
    }
}
