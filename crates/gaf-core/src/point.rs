use crate::{geometry::validate_finite, GafError};

/// A point in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    x: f32,
    y: f32,
}

impl Point {
    /// Creates a finite point in logical pixels.
    pub fn new(x: f32, y: f32) -> Result<Self, GafError> {
        validate_finite(&[x, y])?;
        Ok(Self { x, y })
    }

    pub fn empty() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    /// Returns the horizontal coordinate.
    pub const fn x(self) -> f32 {
        self.x
    }

    /// Returns the vertical coordinate.
    pub const fn y(self) -> f32 {
        self.y
    }
}
