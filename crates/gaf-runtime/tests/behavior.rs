use gaf_core::{CancellationToken, GafError};
use gaf_core::{DeterministicClock, ErrorCategory, StableId};
use gaf_di::ServiceProvider;
use gaf_diagnostics::{BoundedTraceSink, EventKind, TraceContext};
use gaf_runtime::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

struct TestService {
    name: &'static str,
    events: Rc<RefCell<Vec<String>>>,
    fail_start: bool,
    fail_stop: bool,
}

impl HostedService for TestService {
    fn name(&self) -> &'static str {
        self.name
    }

    fn start(
        &mut self,
        _provider: &ServiceProvider,
        _cancellation: &CancellationToken,
    ) -> Result<(), GafError> {
        self.events
            .borrow_mut()
            .push(format!("start {}", self.name));
        if self.fail_start {
            Err(GafError::new(ErrorCategory::Provider, "start failed"))
        } else {
            Ok(())
        }
    }

    fn stop(&mut self) -> Result<(), GafError> {
        self.events.borrow_mut().push(format!("stop {}", self.name));
        if self.fail_stop {
            Err(GafError::new(ErrorCategory::Provider, "stop failed"))
        } else {
            Ok(())
        }
    }
}

fn service(
    name: &'static str,
    events: &Rc<RefCell<Vec<String>>>,
    fail_start: bool,
    fail_stop: bool,
) -> TestService {
    TestService {
        name,
        events: events.clone(),
        fail_start,
        fail_stop,
    }
}

#[test]
fn host_starts_and_stops_in_reverse_order() {
    let events = Rc::new(RefCell::new(Vec::new()));
    let mut builder = HostBuilder::new();
    builder
        .add_hosted_service(service("a", &events, false, false))
        .add_hosted_service(service("b", &events, false, false));
    let mut host = builder.build();
    host.start().unwrap();
    assert_eq!(host.state(), HostState::Running);
    host.shutdown().unwrap();
    host.shutdown().unwrap();
    assert_eq!(host.state(), HostState::Stopped);
    assert_eq!(*events.borrow(), ["start a", "start b", "stop b", "stop a"]);
}

#[test]
fn startup_failure_rolls_back_and_reports_cleanup_errors() {
    let events = Rc::new(RefCell::new(Vec::new()));
    let mut builder = HostBuilder::new();
    builder
        .add_hosted_service(service("a", &events, false, true))
        .add_hosted_service(service("b", &events, true, false));
    let mut host = builder.build();
    let error = host.start().unwrap_err();
    match error {
        HostError::Startup { failure, rollback } => {
            assert_eq!(failure.service(), "b");
            assert_eq!(rollback.len(), 1);
            assert_eq!(rollback[0].service(), "a");
        }
        other => panic!("unexpected error: {other}"),
    }
    assert_eq!(host.state(), HostState::Failed);
    assert_eq!(*events.borrow(), ["start a", "start b", "stop a"]);
}

#[test]
fn shutdown_continues_after_failure() {
    let events = Rc::new(RefCell::new(Vec::new()));
    let mut builder = HostBuilder::new();
    builder
        .add_hosted_service(service("a", &events, false, false))
        .add_hosted_service(service("b", &events, false, true));
    let mut host = builder.build();
    host.start().unwrap();
    assert!(matches!(host.shutdown(), Err(HostError::Shutdown(_))));
    assert_eq!(*events.borrow(), ["start a", "start b", "stop b", "stop a"]);
}

#[test]
fn host_emits_lifecycle_spans_and_disposes_provider() {
    let sink = Rc::new(BoundedTraceSink::new(8).unwrap());
    let clock = Rc::new(DeterministicClock::new());
    let root = TraceContext::root(StableId::new(1), StableId::new(10));
    let mut builder = HostBuilder::new();
    builder.services().add_singleton(|_| Ok(42_u32)).unwrap();
    builder.diagnostics(
        sink.clone(),
        clock,
        root.child(StableId::new(11)),
        root.child(StableId::new(12)),
    );
    let mut host = builder.build();
    host.start().unwrap();
    assert_eq!(*host.provider().resolve::<u32>().unwrap(), 42);
    host.shutdown().unwrap();
    assert!(host.provider().resolve::<u32>().is_err());
    let events = sink.snapshot();
    assert_eq!(events.len(), 4);
    assert_eq!(events[0].name(), "host.start");
    assert_eq!(events[1].kind(), EventKind::Ended);
    assert_eq!(events[2].name(), "host.shutdown");
    assert_eq!(events[3].kind(), EventKind::Ended);
    assert_eq!(
        events[2].context().parent_span_id(),
        Some(StableId::new(10))
    );
}

#[test]
fn drop_stops_running_services_once() {
    let events = Rc::new(RefCell::new(Vec::new()));
    let mut builder = HostBuilder::new();
    builder.add_hosted_service(service("a", &events, false, false));
    let mut host = builder.build();
    host.start().unwrap();
    drop(host);
    assert_eq!(*events.borrow(), ["start a", "stop a"]);
}

#[test]
fn hosted_service_can_resolve_services_and_observe_cancellation() {
    struct Consumer {
        token: Option<CancellationToken>,
        stopped: Rc<Cell<bool>>,
    }

    impl HostedService for Consumer {
        fn name(&self) -> &'static str {
            "consumer"
        }

        fn start(
            &mut self,
            provider: &ServiceProvider,
            cancellation: &CancellationToken,
        ) -> Result<(), GafError> {
            let value = provider
                .resolve::<u32>()
                .map_err(|error| GafError::new(ErrorCategory::Lifecycle, error.to_string()))?;
            assert_eq!(*value, 42);
            self.token = Some(cancellation.clone());
            Ok(())
        }

        fn stop(&mut self) -> Result<(), GafError> {
            assert!(self
                .token
                .as_ref()
                .is_some_and(CancellationToken::is_cancelled));
            self.stopped.set(true);
            Ok(())
        }
    }

    let stopped = Rc::new(Cell::new(false));
    let mut builder = HostBuilder::new();
    builder.services().add_singleton(|_| Ok(42_u32)).unwrap();
    builder.add_hosted_service(Consumer {
        token: None,
        stopped: stopped.clone(),
    });
    let mut host = builder.build();
    host.start().unwrap();
    host.shutdown().unwrap();
    assert!(stopped.get());
}
