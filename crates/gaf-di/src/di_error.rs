use std::fmt;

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
