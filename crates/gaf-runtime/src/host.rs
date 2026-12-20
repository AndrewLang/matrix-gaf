use crate::{host_builder::HostDiagnostics, HostError, HostState, HostedService, ServiceFailure};
use gaf_core::CancellationToken;
use gaf_di::ServiceProvider;
use gaf_diagnostics::{Field, Span};

/// Owns application services, cancellation, and root-scope disposal.
pub struct Host {
    pub(crate) services: Vec<Box<dyn HostedService>>,
    pub(crate) provider: ServiceProvider,
    pub(crate) cancellation: CancellationToken,
    pub(crate) diagnostics: Option<HostDiagnostics>,
    pub(crate) started: usize,
    pub(crate) state: HostState,
}

impl Host {
    /// Returns the current host state.
    pub const fn state(&self) -> HostState {
        self.state
    }

    /// Returns the root provider. It cannot resolve services after shutdown.
    pub fn provider(&self) -> &ServiceProvider {
        &self.provider
    }

    /// Starts services in registration order.
    ///
    /// On failure, cancellation is requested and already-started services are
    /// stopped in reverse order. A failed host cannot be restarted.
    pub fn start(&mut self) -> Result<(), HostError> {
        if self.state != HostState::Created {
            return Err(HostError::InvalidState(self.state));
        }
        let _span = self.span(true);
        while self.started < self.services.len() {
            let service = &mut self.services[self.started];
            if let Err(cause) = service.start(&self.provider, &self.cancellation) {
                let failure = ServiceFailure {
                    service: service.name(),
                    cause,
                };
                self.cancellation.cancel();
                let rollback = self.stop_started();
                self.provider.dispose();
                self.state = HostState::Failed;
                return Err(HostError::Startup { failure, rollback });
            }
            self.started += 1;
        }
        self.state = HostState::Running;
        Ok(())
    }

    /// Cancels work, stops services in reverse order, and disposes the provider.
    ///
    /// All services are given a chance to stop even if an earlier stop fails.
    /// Calling this after shutdown or failed startup is harmless.
    pub fn shutdown(&mut self) -> Result<(), HostError> {
        if matches!(self.state, HostState::Stopped | HostState::Failed) {
            return Ok(());
        }
        let _span = self.span(false);
        self.cancellation.cancel();
        let failures = self.stop_started();
        self.provider.dispose();
        self.state = HostState::Stopped;
        if failures.is_empty() {
            Ok(())
        } else {
            Err(HostError::Shutdown(failures))
        }
    }

    fn stop_started(&mut self) -> Vec<ServiceFailure> {
        let mut failures = Vec::new();
        while self.started > 0 {
            self.started -= 1;
            let service = &mut self.services[self.started];
            if let Err(cause) = service.stop() {
                failures.push(ServiceFailure {
                    service: service.name(),
                    cause,
                });
            }
        }
        failures
    }

    fn span(&self, startup: bool) -> Option<Span> {
        self.diagnostics.as_ref().map(|diagnostics| {
            let (context, name) = if startup {
                (diagnostics.startup, "host.start")
            } else {
                (diagnostics.shutdown, "host.shutdown")
            };
            Span::new(
                diagnostics.sink.clone(),
                diagnostics.clock.clone(),
                context,
                name,
                vec![Field::public("component", "host")],
            )
        })
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        if let Err(error) = self.shutdown() {
            eprintln!("host shutdown failed: {error}");
        }
    }
}
