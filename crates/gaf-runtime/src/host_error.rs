use crate::{HostState, ServiceFailure};
use std::fmt;

/// A host lifecycle operation failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostError {
    /// The operation cannot run in the current state.
    InvalidState(HostState),
    /// Startup failed; rollback errors are reported separately.
    Startup {
        /// The service that failed to start.
        failure: ServiceFailure,
        /// Failures encountered while stopping previously started services.
        rollback: Vec<ServiceFailure>,
    },
    /// One or more services failed to stop.
    Shutdown(Vec<ServiceFailure>),
}

impl fmt::Display for HostError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidState(state) => write!(formatter, "invalid host state: {state:?}"),
            Self::Startup { failure, rollback } => {
                write!(
                    formatter,
                    "service {} failed to start: {}",
                    failure.service, failure.cause
                )?;
                for failure in rollback {
                    write!(
                        formatter,
                        "; rollback of {} failed: {}",
                        failure.service, failure.cause
                    )?;
                }
                Ok(())
            }
            Self::Shutdown(failures) => {
                write!(formatter, "{} service(s) failed to stop", failures.len())?;
                for failure in failures {
                    write!(formatter, "; {}: {}", failure.service, failure.cause)?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for HostError {}
