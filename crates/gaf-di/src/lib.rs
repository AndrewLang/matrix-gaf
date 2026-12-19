//! Type-keyed dependency registration, resolution, scopes, and disposal.

use std::any::{type_name, Any, TypeId};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

/// A service lifetime selected when registering a service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceLifetime {
    Singleton,
    Scoped,
    Transient,
}

/// An error encountered while registering or resolving a service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiError {
    DuplicateService(&'static str),
    UnknownService(&'static str),
    CircularDependency(Vec<String>),
    CaptiveDependency {
        singleton: &'static str,
        scoped: &'static str,
    },
    ScopeClosed,
    TypeMismatch(&'static str),
}

impl fmt::Display for DiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateService(name) => write!(formatter, "service already registered: {name}"),
            Self::UnknownService(name) => write!(formatter, "service is not registered: {name}"),
            Self::CircularDependency(chain) => {
                write!(
                    formatter,
                    "circular service dependency: {}",
                    chain.join(" -> ")
                )
            }
            Self::CaptiveDependency { singleton, scoped } => write!(
                formatter,
                "singleton service {singleton} cannot capture scoped service {scoped}"
            ),
            Self::ScopeClosed => formatter.write_str("service scope is closed"),
            Self::TypeMismatch(name) => write!(formatter, "service type mismatch: {name}"),
        }
    }
}

impl std::error::Error for DiError {}

/// A service that has an explicit cleanup action at scope disposal.
pub trait Disposable {
    /// Releases the service's owned resources.
    fn dispose(&self);
}

#[derive(Clone)]
struct Instance {
    value: Rc<dyn Any>,
    disposer: Option<Disposer>,
}

impl Instance {
    fn dispose(&self) {
        if let Some(disposer) = &self.disposer {
            disposer(self.value.as_ref());
        }
    }
}

struct ScopeState {
    scoped: RefCell<HashMap<TypeId, Instance>>,
    creation_order: RefCell<Vec<TypeId>>,
    closed: Cell<bool>,
}

impl ScopeState {
    fn new() -> Self {
        Self {
            scoped: RefCell::new(HashMap::new()),
            creation_order: RefCell::new(Vec::new()),
            closed: Cell::new(false),
        }
    }

    fn dispose(&self) {
        if self.closed.replace(true) {
            return;
        }
        dispose_cache(&self.scoped, &self.creation_order);
    }
}

impl Drop for ScopeState {
    fn drop(&mut self) {
        self.dispose();
    }
}

struct Container {
    registrations: HashMap<TypeId, Registration>,
    singletons: RefCell<HashMap<TypeId, Instance>>,
    singleton_order: RefCell<Vec<TypeId>>,
    resolution_stack: RefCell<Vec<TypeId>>,
    closed: Cell<bool>,
}

impl Container {
    fn dispose(&self) {
        if self.closed.replace(true) {
            return;
        }
        dispose_cache(&self.singletons, &self.singleton_order);
    }
}

impl Drop for Container {
    fn drop(&mut self) {
        self.dispose();
    }
}

fn dispose_cache(
    cache: &RefCell<HashMap<TypeId, Instance>>,
    creation_order: &RefCell<Vec<TypeId>>,
) {
    let order = std::mem::take(&mut *creation_order.borrow_mut());
    let entries: Vec<_> = order
        .into_iter()
        .rev()
        .filter_map(|id| cache.borrow_mut().remove(&id))
        .collect();
    for entry in entries {
        entry.dispose();
    }
}

type Factory = Rc<dyn Fn(&ServiceProvider) -> Result<Instance, DiError>>;
type Disposer = Rc<dyn Fn(&dyn Any)>;

#[derive(Clone)]
struct Registration {
    lifetime: ServiceLifetime,
    factory: Factory,
    name: &'static str,
}

/// Mutable registry used to compose a service provider.
#[derive(Default)]
pub struct ServiceCollection {
    registrations: HashMap<TypeId, Registration>,
}

impl ServiceCollection {
    /// Creates an empty service registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a lazily created singleton service.
    pub fn add_singleton<T, F>(&mut self, factory: F) -> Result<(), DiError>
    where
        T: Any,
        F: Fn(&ServiceProvider) -> Result<T, DiError> + 'static,
    {
        self.add::<T, F>(ServiceLifetime::Singleton, factory, None)
    }

    /// Registers a singleton whose cleanup runs when the root provider is disposed.
    pub fn add_disposable_singleton<T, F>(&mut self, factory: F) -> Result<(), DiError>
    where
        T: Any + Disposable,
        F: Fn(&ServiceProvider) -> Result<T, DiError> + 'static,
    {
        self.add::<T, F>(
            ServiceLifetime::Singleton,
            factory,
            Some(Rc::new(|value| {
                if let Some(value) = value.downcast_ref::<T>() {
                    value.dispose();
                }
            })),
        )
    }

    /// Registers a lazily created scoped service.
    pub fn add_scoped<T, F>(&mut self, factory: F) -> Result<(), DiError>
    where
        T: Any,
        F: Fn(&ServiceProvider) -> Result<T, DiError> + 'static,
    {
        self.add::<T, F>(ServiceLifetime::Scoped, factory, None)
    }

    /// Registers a scoped service whose cleanup runs when its scope is disposed.
    pub fn add_disposable_scoped<T, F>(&mut self, factory: F) -> Result<(), DiError>
    where
        T: Any + Disposable,
        F: Fn(&ServiceProvider) -> Result<T, DiError> + 'static,
    {
        self.add::<T, F>(
            ServiceLifetime::Scoped,
            factory,
            Some(Rc::new(|value| {
                if let Some(value) = value.downcast_ref::<T>() {
                    value.dispose();
                }
            })),
        )
    }

    /// Registers a new service instance for each resolution.
    pub fn add_transient<T, F>(&mut self, factory: F) -> Result<(), DiError>
    where
        T: Any,
        F: Fn(&ServiceProvider) -> Result<T, DiError> + 'static,
    {
        self.add::<T, F>(ServiceLifetime::Transient, factory, None)
    }

    /// Registers a trait-object service under its trait type key.
    pub fn add_singleton_interface<I, F>(&mut self, factory: F) -> Result<(), DiError>
    where
        I: ?Sized + 'static,
        F: Fn(&ServiceProvider) -> Result<Rc<I>, DiError> + 'static,
    {
        self.add_interface::<I, F>(ServiceLifetime::Singleton, factory)
    }

    /// Registers a scoped trait-object service under its trait type key.
    pub fn add_scoped_interface<I, F>(&mut self, factory: F) -> Result<(), DiError>
    where
        I: ?Sized + 'static,
        F: Fn(&ServiceProvider) -> Result<Rc<I>, DiError> + 'static,
    {
        self.add_interface::<I, F>(ServiceLifetime::Scoped, factory)
    }

    /// Registers a transient trait-object service under its trait type key.
    pub fn add_transient_interface<I, F>(&mut self, factory: F) -> Result<(), DiError>
    where
        I: ?Sized + 'static,
        F: Fn(&ServiceProvider) -> Result<Rc<I>, DiError> + 'static,
    {
        self.add_interface::<I, F>(ServiceLifetime::Transient, factory)
    }

    fn add<T, F>(
        &mut self,
        lifetime: ServiceLifetime,
        factory: F,
        disposer: Option<Disposer>,
    ) -> Result<(), DiError>
    where
        T: Any,
        F: Fn(&ServiceProvider) -> Result<T, DiError> + 'static,
    {
        let id = TypeId::of::<T>();
        if self.registrations.contains_key(&id) {
            return Err(DiError::DuplicateService(type_name::<T>()));
        }
        let factory = Rc::new(factory);
        let wrapped: Factory = Rc::new(move |provider| {
            let value = factory(provider)?;
            Ok(Instance {
                value: Rc::new(value),
                disposer: disposer.clone(),
            })
        });
        self.registrations.insert(
            id,
            Registration {
                lifetime,
                factory: wrapped,
                name: type_name::<T>(),
            },
        );
        Ok(())
    }

    fn add_interface<I, F>(&mut self, lifetime: ServiceLifetime, factory: F) -> Result<(), DiError>
    where
        I: ?Sized + 'static,
        F: Fn(&ServiceProvider) -> Result<Rc<I>, DiError> + 'static,
    {
        let id = TypeId::of::<I>();
        if self.registrations.contains_key(&id) {
            return Err(DiError::DuplicateService(type_name::<I>()));
        }
        let factory = Rc::new(factory);
        let wrapped: Factory = Rc::new(move |provider| {
            let value = factory(provider)?;
            Ok(Instance {
                value: Rc::new(value),
                disposer: None,
            })
        });
        self.registrations.insert(
            id,
            Registration {
                lifetime,
                factory: wrapped,
                name: type_name::<I>(),
            },
        );
        Ok(())
    }

    /// Builds the root provider and its initial application scope.
    pub fn build_provider(self) -> ServiceProvider {
        ServiceProvider {
            container: Rc::new(Container {
                registrations: self.registrations,
                singletons: RefCell::new(HashMap::new()),
                singleton_order: RefCell::new(Vec::new()),
                resolution_stack: RefCell::new(Vec::new()),
                closed: Cell::new(false),
            }),
            scope: Rc::new(ScopeState::new()),
        }
    }
}

/// A resolver bound to a root container and one scope.
#[derive(Clone)]
pub struct ServiceProvider {
    container: Rc<Container>,
    scope: Rc<ScopeState>,
}

impl ServiceProvider {
    /// Resolves a registered service, returning a shared reference-counted handle.
    pub fn resolve<T: Any>(&self) -> Result<Rc<T>, DiError> {
        let id = TypeId::of::<T>();
        self.resolve_instance(id, type_name::<T>())?
            .value
            .downcast::<T>()
            .map_err(|_| DiError::TypeMismatch(type_name::<T>()))
    }

    /// Resolves a registered trait-object service by its trait type.
    pub fn resolve_interface<I: ?Sized + 'static>(&self) -> Result<Rc<I>, DiError> {
        let value = self
            .resolve_instance(TypeId::of::<I>(), type_name::<I>())?
            .value
            .downcast::<Rc<I>>()
            .map_err(|_| DiError::TypeMismatch(type_name::<I>()))?;
        Ok((*value).clone())
    }

    fn resolve_instance(&self, id: TypeId, name: &'static str) -> Result<Instance, DiError> {
        if self.scope.closed.get() || self.container.closed.get() {
            return Err(DiError::ScopeClosed);
        }
        let registration = self
            .container
            .registrations
            .get(&id)
            .cloned()
            .ok_or(DiError::UnknownService(name))?;
        if registration.lifetime == ServiceLifetime::Scoped {
            if let Some(singleton) = self
                .container
                .resolution_stack
                .borrow()
                .iter()
                .filter_map(|entry| self.container.registrations.get(entry))
                .find(|entry| entry.lifetime == ServiceLifetime::Singleton)
            {
                return Err(DiError::CaptiveDependency {
                    singleton: singleton.name,
                    scoped: registration.name,
                });
            }
        }

        let instance = match registration.lifetime {
            ServiceLifetime::Singleton => {
                let cached = self.container.singletons.borrow().get(&id).cloned();
                if let Some(instance) = cached {
                    instance
                } else {
                    let instance = self.create_instance(id, &registration)?;
                    self.container
                        .singletons
                        .borrow_mut()
                        .insert(id, instance.clone());
                    self.container.singleton_order.borrow_mut().push(id);
                    instance
                }
            }
            ServiceLifetime::Scoped => {
                let cached = self.scope.scoped.borrow().get(&id).cloned();
                if let Some(instance) = cached {
                    instance
                } else {
                    let instance = self.create_instance(id, &registration)?;
                    self.scope.scoped.borrow_mut().insert(id, instance.clone());
                    self.scope.creation_order.borrow_mut().push(id);
                    instance
                }
            }
            ServiceLifetime::Transient => self.create_instance(id, &registration)?,
        };
        Ok(instance)
    }

    /// Creates an isolated scoped cache sharing this provider's registrations.
    pub fn create_scope(&self) -> Result<Scope, DiError> {
        if self.scope.closed.get() || self.container.closed.get() {
            return Err(DiError::ScopeClosed);
        }
        Ok(Scope {
            provider: Self {
                container: Rc::clone(&self.container),
                scope: Rc::new(ScopeState::new()),
            },
        })
    }

    /// Disposes the root provider's scope and its singleton services.
    pub fn dispose(&self) {
        self.scope.dispose();
        self.container.dispose();
    }

    fn create_instance(
        &self,
        id: TypeId,
        registration: &Registration,
    ) -> Result<Instance, DiError> {
        {
            let stack = self.container.resolution_stack.borrow();
            if stack.contains(&id) {
                let mut chain: Vec<_> = stack
                    .iter()
                    .filter_map(|entry| self.container.registrations.get(entry))
                    .map(|entry| entry.name.to_owned())
                    .collect();
                chain.push(registration.name.to_owned());
                return Err(DiError::CircularDependency(chain));
            }
        }
        self.container.resolution_stack.borrow_mut().push(id);
        let _guard = ResolutionGuard {
            stack: Rc::clone(&self.container),
        };
        (registration.factory)(self)
    }
}

struct ResolutionGuard {
    stack: Rc<Container>,
}

impl Drop for ResolutionGuard {
    fn drop(&mut self) {
        self.stack.resolution_stack.borrow_mut().pop();
    }
}

/// An owned scoped provider; dropping it disposes scoped services in reverse order.
pub struct Scope {
    provider: ServiceProvider,
}

impl Scope {
    /// Returns the resolver associated with this scope.
    pub fn provider(&self) -> &ServiceProvider {
        &self.provider
    }

    /// Disposes scoped services in reverse creation order.
    pub fn dispose(&self) {
        self.provider.scope.dispose();
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        self.provider.scope.dispose();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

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
}
