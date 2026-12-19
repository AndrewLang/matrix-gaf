//! Portable primitives shared by Matrix-GAF crates.

use std::cell::Cell;
use std::fmt;
use std::rc::Rc;
use std::time::Duration;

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

    /// Returns the horizontal coordinate.
    pub const fn x(self) -> f32 {
        self.x
    }

    /// Returns the vertical coordinate.
    pub const fn y(self) -> f32 {
        self.y
    }
}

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

    /// Returns the width.
    pub const fn width(self) -> f32 {
        self.width
    }

    /// Returns the height.
    pub const fn height(self) -> f32 {
        self.height
    }
}

/// An axis-aligned rectangle in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    origin: Point,
    size: Size,
}

impl Rect {
    /// Creates a rectangle from a finite origin and non-negative size.
    pub fn new(origin: Point, size: Size) -> Result<Self, GafError> {
        let right = origin.x + size.width;
        let bottom = origin.y + size.height;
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
        point.x >= self.origin.x
            && point.y >= self.origin.y
            && point.x <= self.origin.x + self.size.width
            && point.y <= self.origin.y + self.size.height
    }
}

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
            a * point.x + c * point.y + tx,
            b * point.x + d * point.y + ty,
        )
    }
}

/// An RGBA color with 8-bit channels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Color {
    red: u8,
    green: u8,
    blue: u8,
    alpha: u8,
}

impl Color {
    /// Creates a color from red, green, blue, and alpha channels.
    pub const fn rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
        }
    }

    /// Returns the channels in red, green, blue, alpha order.
    pub const fn channels(self) -> [u8; 4] {
        [self.red, self.green, self.blue, self.alpha]
    }
}

/// A stable identifier whose allocation is owned by the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StableId(u64);

impl StableId {
    /// Creates an identifier from a caller-managed value.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the underlying value.
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Broad category for a framework error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorCategory {
    InvalidArgument,
    Unsupported,
    Cancelled,
    Lifecycle,
    Provider,
    Internal,
}

/// A portable framework error with a stable category and human-readable detail.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GafError {
    category: ErrorCategory,
    message: String,
}

impl GafError {
    /// Creates an error with an explicit category and message.
    pub fn new(category: ErrorCategory, message: impl Into<String>) -> Self {
        Self {
            category,
            message: message.into(),
        }
    }

    /// Creates an invalid-argument error.
    pub fn invalid_argument(message: impl Into<String>) -> Self {
        Self::new(ErrorCategory::InvalidArgument, message)
    }

    /// Returns the error category.
    pub const fn category(&self) -> ErrorCategory {
        self.category
    }

    /// Returns the error message.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for GafError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:?}: {}", self.category, self.message)
    }
}

impl std::error::Error for GafError {}

/// A cloneable, cooperative cancellation signal for local async operations.
#[derive(Clone, Default)]
pub struct CancellationToken {
    cancelled: Rc<Cell<bool>>,
}

impl CancellationToken {
    /// Creates a token in the active state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Marks the operation cancelled. Repeated calls are harmless.
    pub fn cancel(&self) {
        self.cancelled.set(true);
    }

    /// Returns whether cancellation has been requested.
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.get()
    }
}

/// A source of monotonic elapsed time.
pub trait Clock {
    /// Returns elapsed time from an unspecified, monotonic origin.
    fn now(&self) -> Duration;
}

/// A deterministic clock for tests and controlled execution.
#[derive(Default)]
pub struct DeterministicClock {
    elapsed: Cell<Duration>,
}

impl DeterministicClock {
    /// Creates a clock starting at zero.
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances the clock, returning an error if the duration would overflow.
    pub fn advance(&self, duration: Duration) -> Result<Duration, GafError> {
        let elapsed = self
            .elapsed
            .get()
            .checked_add(duration)
            .ok_or_else(|| GafError::invalid_argument("clock duration overflow"))?;
        self.elapsed.set(elapsed);
        Ok(elapsed)
    }
}

impl Clock for DeterministicClock {
    fn now(&self) -> Duration {
        self.elapsed.get()
    }
}

fn validate_finite(values: &[f32]) -> Result<(), GafError> {
    if values.iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err(GafError::invalid_argument("geometry values must be finite"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_rejects_non_finite_and_negative_values() {
        assert!(Point::new(f32::NAN, 0.0).is_err());
        assert!(Size::new(1.0, -1.0).is_err());
    }

    #[test]
    fn transform_and_rectangle_use_logical_coordinates() {
        let point = Point::new(2.0, 3.0).unwrap();
        let transform = Transform::new([1.0, 0.0, 0.0, 1.0, 4.0, 5.0]).unwrap();
        let transformed = transform.transform_point(point).unwrap();
        let rect = Rect::new(transformed, Size::new(2.0, 2.0).unwrap()).unwrap();
        assert!(rect.contains(Point::new(6.0, 8.0).unwrap()));
    }

    #[test]
    fn rectangle_rejects_overflowing_bounds() {
        let origin = Point::new(f32::MAX, 0.0).unwrap();
        let size = Size::new(f32::MAX, 1.0).unwrap();
        assert!(Rect::new(origin, size).is_err());
    }

    #[test]
    fn cancellation_and_deterministic_clock_are_observable() {
        let token = CancellationToken::new();
        let observer = token.clone();
        token.cancel();
        assert!(observer.is_cancelled());

        let clock = DeterministicClock::new();
        assert_eq!(
            clock.advance(Duration::from_millis(12)).unwrap(),
            Duration::from_millis(12)
        );
        assert_eq!(clock.now(), Duration::from_millis(12));
    }
}
