use gaf_core::*;
use std::time::Duration;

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
