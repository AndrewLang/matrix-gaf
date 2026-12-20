use gaf_di::*;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Singleton;

#[derive(Debug)]
struct Scoped;

struct First(Rc<RefCell<Vec<&'static str>>>);
impl Disposable for First {
    fn dispose(&self) {
        self.0.borrow_mut().push("first");
    }
}

struct Second(Rc<RefCell<Vec<&'static str>>>);
impl Disposable for Second {
    fn dispose(&self) {
        self.0.borrow_mut().push("second");
    }
}

struct A;
struct B;

trait Greeter {
    fn greet(&self) -> &'static str;
}

struct FriendlyGreeter;

impl Greeter for FriendlyGreeter {
    fn greet(&self) -> &'static str {
        "hello"
    }
}

#[test]
fn lifetimes_are_cached_at_their_expected_scope() {
    let mut services = ServiceCollection::new();
    services.add_singleton(|_| Ok(Singleton)).unwrap();
    services.add_scoped(|_| Ok(Scoped)).unwrap();
    let root = services.build_provider();
    let first = root.create_scope().unwrap();
    let second = root.create_scope().unwrap();

    assert!(Rc::ptr_eq(
        &first.provider().resolve::<Singleton>().unwrap(),
        &second.provider().resolve::<Singleton>().unwrap()
    ));
    assert!(Rc::ptr_eq(
        &first.provider().resolve::<Scoped>().unwrap(),
        &first.provider().resolve::<Scoped>().unwrap()
    ));
    assert!(!Rc::ptr_eq(
        &first.provider().resolve::<Scoped>().unwrap(),
        &second.provider().resolve::<Scoped>().unwrap()
    ));
}

#[test]
fn trait_object_services_resolve_by_contract_type() {
    let mut services = ServiceCollection::new();
    services
        .add_singleton_interface::<dyn Greeter, _>(|_| Ok(Rc::new(FriendlyGreeter)))
        .unwrap();
    let provider = services.build_provider();
    let greeter = provider.resolve_interface::<dyn Greeter>().unwrap();
    assert_eq!(greeter.greet(), "hello");
}

#[test]
fn dependency_cycles_are_reported() {
    let mut services = ServiceCollection::new();
    services
        .add_transient::<A, _>(|provider| {
            provider.resolve::<B>()?;
            Ok(A)
        })
        .unwrap();
    services
        .add_transient::<B, _>(|provider| {
            provider.resolve::<A>()?;
            Ok(B)
        })
        .unwrap();
    let provider = services.build_provider();
    assert!(matches!(
        provider.resolve::<A>(),
        Err(DiError::CircularDependency(_))
    ));
}

#[test]
fn singleton_cannot_capture_a_scoped_service() {
    let mut services = ServiceCollection::new();
    services.add_scoped(|_| Ok(Scoped)).unwrap();
    services
        .add_singleton::<Singleton, _>(|provider| {
            provider.resolve::<Scoped>()?;
            Ok(Singleton)
        })
        .unwrap();
    let provider = services.build_provider();
    assert!(matches!(
        provider.resolve::<Singleton>(),
        Err(DiError::CaptiveDependency { .. })
    ));
}

#[test]
fn scoped_disposal_runs_in_reverse_creation_order() {
    let events = Rc::new(RefCell::new(Vec::new()));
    let first_events = Rc::clone(&events);
    let second_events = Rc::clone(&events);
    let mut services = ServiceCollection::new();
    services
        .add_disposable_scoped(move |_| Ok(First(Rc::clone(&first_events))))
        .unwrap();
    services
        .add_disposable_scoped(move |_| Ok(Second(Rc::clone(&second_events))))
        .unwrap();
    let root = services.build_provider();
    let scope = root.create_scope().unwrap();
    scope.provider().resolve::<First>().unwrap();
    scope.provider().resolve::<Second>().unwrap();
    scope.dispose();
    assert_eq!(*events.borrow(), vec!["second", "first"]);
    assert!(matches!(
        scope.provider().resolve::<First>(),
        Err(DiError::ScopeClosed)
    ));
}
