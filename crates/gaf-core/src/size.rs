use crate::{geometry::validate_finite, GafError};

/// A non-negative extent in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    width: f32,
    height: f32,
}

impl Size {
    /// Creates a finite, non-negative size.
    pub fn new(width: f32, height: f32) -> Result<Self, GafError> {
        validate_finite(&[width, height])?;
        if width < 0.0 || height < 0.0 {
            return Err(GafError::invalid_argument(
                "size dimensions must be non-negative",
            ));
        }
        Ok(Self { width, height })
    }

    pub fn empty() -> Self {
        Self {
            width: 0.0,
            height: 0.0,
        }
    }

    /// Returns the width.
    pub const fn width(self) -> f32 {
        self.width
    }

    /// Returns the height.
    pub const fn height(self) -> f32 {
        self.height
    }
}
