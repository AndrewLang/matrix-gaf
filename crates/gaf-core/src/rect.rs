use crate::{geometry::validate_finite, GafError, Point, Size};

/// An axis-aligned rectangle in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    origin: Point,
    size: Size,
}

impl Rect {
    /// Creates a rectangle from a finite origin and non-negative size.
    pub fn new(origin: Point, size: Size) -> Result<Self, GafError> {
        let right = origin.x() + size.width();
        let bottom = origin.y() + size.height();
        validate_finite(&[right, bottom])?;
        Ok(Self { origin, size })
    }

    /// Returns the rectangle origin.
    pub const fn origin(self) -> Point {
        self.origin
    }

    /// Returns the rectangle size.
    pub const fn size(self) -> Size {
        self.size
    }

    /// Returns whether the point is inside the rectangle, including its edges.
    pub fn contains(self, point: Point) -> bool {
        point.x() >= self.origin.x()
            && point.y() >= self.origin.y()
            && point.x() <= self.origin.x() + self.size.width()
            && point.y() <= self.origin.y() + self.size.height()
    }
}
