use gaf_core::{CancellationToken, GafError};
use gaf_di::ServiceProvider;

/// A service whose lifetime is managed by the application host.
pub trait HostedService {
    /// Returns a non-sensitive name used in diagnostics and errors.
    fn name(&self) -> &'static str;

    /// Starts this service. A failing service must undo its own partial startup.
    fn start(
        &mut self,
        provider: &ServiceProvider,
        cancellation: &CancellationToken,
    ) -> Result<(), GafError>;

    /// Stops this service after cancellation has been requested.
    fn stop(&mut self) -> Result<(), GafError>;
}
