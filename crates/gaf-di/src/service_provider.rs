use crate::{
    internals::{Container, Instance, Registration, ScopeState},
    DiError, Scope, ServiceLifetime,
};
use std::{
    any::{type_name, Any, TypeId},
    rc::Rc,
};

/// A resolver bound to a root container and one scope.
#[derive(Clone)]
pub struct ServiceProvider {
    pub(crate) container: Rc<Container>,
    pub(crate) scope: Rc<ScopeState>,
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
