use crate::{DiError, ServiceLifetime, ServiceProvider};
use std::{
    any::{Any, TypeId},
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

#[derive(Clone)]
pub(crate) struct Instance {
    pub(crate) value: Rc<dyn Any>,
    pub(crate) disposer: Option<Disposer>,
}

impl Instance {
    pub(crate) fn dispose(&self) {
        if let Some(disposer) = &self.disposer {
            disposer(self.value.as_ref());
        }
    }
}

pub(crate) struct ScopeState {
    pub(crate) scoped: RefCell<HashMap<TypeId, Instance>>,
    pub(crate) creation_order: RefCell<Vec<TypeId>>,
    pub(crate) closed: Cell<bool>,
}

impl ScopeState {
    pub(crate) fn new() -> Self {
        Self {
            scoped: RefCell::new(HashMap::new()),
            creation_order: RefCell::new(Vec::new()),
            closed: Cell::new(false),
        }
    }

    pub(crate) fn dispose(&self) {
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

pub(crate) struct Container {
    pub(crate) registrations: HashMap<TypeId, Registration>,
    pub(crate) singletons: RefCell<HashMap<TypeId, Instance>>,
    pub(crate) singleton_order: RefCell<Vec<TypeId>>,
    pub(crate) resolution_stack: RefCell<Vec<TypeId>>,
    pub(crate) closed: Cell<bool>,
}

impl Container {
    pub(crate) fn dispose(&self) {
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

pub(crate) type Factory = Rc<dyn Fn(&ServiceProvider) -> Result<Instance, DiError>>;
pub(crate) type Disposer = Rc<dyn Fn(&dyn Any)>;

#[derive(Clone)]
pub(crate) struct Registration {
    pub(crate) lifetime: ServiceLifetime,
    pub(crate) factory: Factory,
    pub(crate) name: &'static str,
}
