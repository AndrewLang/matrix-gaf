use crate::{geometry::validate_finite, GafError, Point};

/// A 2D affine transform represented by a 3×3 matrix with final row `[0, 0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    matrix: [f32; 6],
}

impl Transform {
    /// The identity transform.
    pub const IDENTITY: Self = Self {
        matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
    };

    /// Creates a transform from `[a, b, c, d, tx, ty]`.
    pub fn new(matrix: [f32; 6]) -> Result<Self, GafError> {
        validate_finite(&matrix)?;
        Ok(Self { matrix })
    }

    /// Applies this transform to a point, reporting non-finite results.
    pub fn transform_point(self, point: Point) -> Result<Point, GafError> {
        let [a, b, c, d, tx, ty] = self.matrix;
        Point::new(
            a * point.x() + c * point.y() + tx,
            b * point.x() + d * point.y() + ty,
        )
    }
}
