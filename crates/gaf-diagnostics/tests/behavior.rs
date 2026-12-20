use gaf_core::DeterministicClock;
use gaf_core::StableId;
use gaf_diagnostics::*;
use std::rc::Rc;
use std::time::Duration;

#[test]
fn spans_preserve_parent_context_and_record_lifecycle() {
    let sink = Rc::new(BoundedTraceSink::new(8).unwrap());
    let clock = Rc::new(DeterministicClock::new());
    let root = TraceContext::root(StableId::new(1), StableId::new(2));
    let parent = Span::new(sink.clone(), clock.clone(), root, "parent", vec![]);
    clock.advance(Duration::from_millis(5)).unwrap();
    let child = Span::new(
        sink.clone(),
        clock.clone(),
        parent.context().child(StableId::new(3)),
        "child",
        vec![Field::sensitive("password")],
    );
    child.finish();
    drop(parent);

    let events = sink.snapshot();
    assert_eq!(events.len(), 4);
    assert_eq!(events[0].kind(), EventKind::Started);
    assert_eq!(events[1].context().operation_id(), StableId::new(1));
    assert_eq!(events[1].context().parent_span_id(), Some(StableId::new(2)));
    assert_eq!(events[1].timestamp(), Duration::from_millis(5));
    assert_eq!(events[1].fields()[0].value(), "[REDACTED]");
    assert_eq!(events[2].kind(), EventKind::Ended);
    assert_eq!(events[3].kind(), EventKind::Ended);
}

#[test]
fn bounded_sink_evicts_oldest_and_counts_overflow() {
    assert!(BoundedTraceSink::new(0).is_err());
    let sink = Rc::new(BoundedTraceSink::new(1).unwrap());
    let clock = Rc::new(DeterministicClock::new());
    Span::new(
        sink.clone(),
        clock,
        TraceContext::root(StableId::new(1), StableId::new(2)),
        "operation",
        vec![],
    )
    .finish();
    assert_eq!(sink.evicted_count(), 1);
    assert_eq!(sink.snapshot()[0].kind(), EventKind::Ended);
}
