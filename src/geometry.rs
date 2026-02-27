//! Core geometry primitives: [`Point`], [`Size`], [`Rect`], [`Edges`].
//!
//! All values are `f32` — layout coordinates in logical pixels.

/// A 2D point.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    /// Horizontal offset from origin.
    pub x: f32,
    /// Vertical offset from origin.
    pub y: f32,
}

/// A 2D size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size<T = f32> {
    /// Width.
    pub width: T,
    /// Height.
    pub height: T,
}

impl<T: Default> Default for Size<T> {
    fn default() -> Self {
        Self { width: T::default(), height: T::default() }
    }
}

impl Size<f32> {
    /// Zero size.
    pub const ZERO: Self = Self { width: 0.0, height: 0.0 };

    /// Infinite available space (used as "unconstrained").
    pub const INFINITY: Self = Self { width: f32::INFINITY, height: f32::INFINITY };

    /// Returns the main-axis value for the given direction.
    #[inline]
    pub fn main(self, dir: crate::style::Direction) -> f32 {
        match dir {
            crate::style::Direction::Row => self.width,
            crate::style::Direction::Column | crate::style::Direction::ZStack | crate::style::Direction::Fit => self.height,
        }
    }

    /// Returns the cross-axis value for the given direction.
    #[inline]
    pub fn cross(self, dir: crate::style::Direction) -> f32 {
        match dir {
            crate::style::Direction::Row => self.height,
            crate::style::Direction::Column | crate::style::Direction::ZStack | crate::style::Direction::Fit => self.width,
        }
    }

    /// Set the main-axis value.
    #[inline]
    pub fn set_main(&mut self, dir: crate::style::Direction, v: f32) {
        match dir {
            crate::style::Direction::Row => self.width = v,
            crate::style::Direction::Column | crate::style::Direction::ZStack | crate::style::Direction::Fit => self.height = v,
        }
    }

    /// Set the cross-axis value.
    #[inline]
    pub fn set_cross(&mut self, dir: crate::style::Direction, v: f32) {
        match dir {
            crate::style::Direction::Row => self.height = v,
            crate::style::Direction::Column | crate::style::Direction::ZStack | crate::style::Direction::Fit => self.width = v,
        }
    }
}

/// A rectangle defined by origin + size.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    /// Top-left origin.
    pub origin: Point,
    /// Width and height.
    pub size: Size,
}

impl Rect {
    /// Zero-origin, zero-size rectangle.
    pub const ZERO: Self = Self {
        origin: Point { x: 0.0, y: 0.0 },
        size: Size::ZERO,
    };

    /// Linearly interpolate between two rectangles.
    #[inline]
    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            origin: Point {
                x: self.origin.x + (other.origin.x - self.origin.x) * t,
                y: self.origin.y + (other.origin.y - self.origin.y) * t,
            },
            size: Size {
                width: self.size.width + (other.size.width - self.size.width) * t,
                height: self.size.height + (other.size.height - self.size.height) * t,
            },
        }
    }
}

/// Insets / padding / margin — four edges.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Edges<T = f32> {
    /// Top edge.
    pub top: T,
    /// Right edge.
    pub right: T,
    /// Bottom edge.
    pub bottom: T,
    /// Left edge.
    pub left: T,
}

impl Edges<f32> {
    /// All edges zero.
    pub const ZERO: Self = Self { top: 0.0, right: 0.0, bottom: 0.0, left: 0.0 };

    /// All edges the same value.
    #[inline]
    pub const fn all(v: f32) -> Self {
        Self { top: v, right: v, bottom: v, left: v }
    }

    /// Symmetric: vertical (top/bottom) and horizontal (left/right).
    #[inline]
    pub const fn symmetric(vertical: f32, horizontal: f32) -> Self {
        Self { top: vertical, right: horizontal, bottom: vertical, left: horizontal }
    }

    /// Total horizontal inset (left + right).
    #[inline]
    pub fn horizontal(self) -> f32 {
        self.left + self.right
    }

    /// Total vertical inset (top + bottom).
    #[inline]
    pub fn vertical(self) -> f32 {
        self.top + self.bottom
    }

    /// Main-axis total inset.
    #[inline]
    pub fn main(self, dir: crate::style::Direction) -> f32 {
        match dir {
            crate::style::Direction::Row => self.horizontal(),
            crate::style::Direction::Column | crate::style::Direction::ZStack | crate::style::Direction::Fit => self.vertical(),
        }
    }

    /// Cross-axis total inset.
    #[inline]
    pub fn cross(self, dir: crate::style::Direction) -> f32 {
        match dir {
            crate::style::Direction::Row => self.vertical(),
            crate::style::Direction::Column | crate::style::Direction::ZStack | crate::style::Direction::Fit => self.horizontal(),
        }
    }

    /// Main-axis start inset.
    #[inline]
    pub fn main_start(self, dir: crate::style::Direction) -> f32 {
        match dir {
            crate::style::Direction::Row => self.left,
            crate::style::Direction::Column | crate::style::Direction::ZStack | crate::style::Direction::Fit => self.top,
        }
    }

    /// Main-axis end inset.
    #[inline]
    pub fn main_end(self, dir: crate::style::Direction) -> f32 {
        match dir {
            crate::style::Direction::Row => self.right,
            crate::style::Direction::Column | crate::style::Direction::ZStack | crate::style::Direction::Fit => self.bottom,
        }
    }

    /// Cross-axis start inset.
    #[inline]
    pub fn cross_start(self, dir: crate::style::Direction) -> f32 {
        match dir {
            crate::style::Direction::Row => self.top,
            crate::style::Direction::Column | crate::style::Direction::ZStack | crate::style::Direction::Fit => self.left,
        }
    }

    /// Cross-axis end inset.
    #[inline]
    pub fn cross_end(self, dir: crate::style::Direction) -> f32 {
        match dir {
            crate::style::Direction::Row => self.bottom,
            crate::style::Direction::Column | crate::style::Direction::ZStack | crate::style::Direction::Fit => self.right,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_lerp() {
        let a = Rect { origin: Point { x: 0.0, y: 0.0 }, size: Size { width: 100.0, height: 100.0 } };
        let b = Rect { origin: Point { x: 50.0, y: 50.0 }, size: Size { width: 200.0, height: 200.0 } };
        let mid = a.lerp(b, 0.5);
        assert_eq!(mid.origin.x, 25.0);
        assert_eq!(mid.size.width, 150.0);
    }

    #[test]
    fn edges_symmetric() {
        let e = Edges::symmetric(10.0, 20.0);
        assert_eq!(e.horizontal(), 40.0);
        assert_eq!(e.vertical(), 20.0);
    }
}
