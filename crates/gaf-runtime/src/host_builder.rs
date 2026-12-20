use crate::{Host, HostState, HostedService};
use gaf_core::{CancellationToken, Clock};
use gaf_di::ServiceCollection;
use gaf_diagnostics::{TraceContext, TraceSink};
use std::rc::Rc;

/// Configures the services and diagnostics owned by a host.
pub struct HostBuilder {
    services: Vec<Box<dyn HostedService>>,
    registrations: ServiceCollection,
    diagnostics: Option<HostDiagnostics>,
}

pub(crate) struct HostDiagnostics {
    pub(crate) sink: Rc<dyn TraceSink>,
    pub(crate) clock: Rc<dyn Clock>,
    pub(crate) startup: TraceContext,
    pub(crate) shutdown: TraceContext,
}

impl HostBuilder {
    /// Creates an empty host builder.
    pub fn new() -> Self {
        Self {
            services: Vec::new(),
            registrations: ServiceCollection::new(),
            diagnostics: None,
        }
    }

    /// Returns the registry used to compose the root service provider.
    pub fn services(&mut self) -> &mut ServiceCollection {
        &mut self.registrations
    }

    /// Adds a service in startup order; shutdown uses the reverse order.
    pub fn add_hosted_service(&mut self, service: impl HostedService + 'static) -> &mut Self {
        self.services.push(Box::new(service));
        self
    }

    /// Enables lifecycle spans using caller-assigned correlation contexts.
    pub fn diagnostics(
        &mut self,
        sink: Rc<dyn TraceSink>,
        clock: Rc<dyn Clock>,
        startup: TraceContext,
        shutdown: TraceContext,
    ) -> &mut Self {
        self.diagnostics = Some(HostDiagnostics {
            sink,
            clock,
            startup,
            shutdown,
        });
        self
    }

    /// Builds a host without starting its services.
    pub fn build(self) -> Host {
        Host {
            services: self.services,
            provider: self.registrations.build_provider(),
            cancellation: CancellationToken::new(),
            diagnostics: self.diagnostics,
            started: 0,
            state: HostState::Created,
        }
    }
}

impl Default for HostBuilder {
    fn default() -> Self {
        Self::new()
    }
}
