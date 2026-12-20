/// A service lifetime selected when registering a service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceLifetime {
    Singleton,
    Scoped,
    Transient,
}
