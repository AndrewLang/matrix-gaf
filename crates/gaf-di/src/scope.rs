use crate::ServiceProvider;

/// An owned scoped provider; dropping it disposes scoped services in reverse order.
pub struct Scope {
    pub(crate) provider: ServiceProvider,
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
