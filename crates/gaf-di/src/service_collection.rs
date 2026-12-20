use crate::{
    internals::{Container, Disposer, Factory, Instance, Registration, ScopeState},
    DiError, Disposable, ServiceLifetime, ServiceProvider,
};
use std::{
    any::{type_name, Any, TypeId},
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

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
