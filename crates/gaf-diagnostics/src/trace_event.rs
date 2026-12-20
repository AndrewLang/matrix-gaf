use crate::{EventKind, Field, TraceContext};
use std::time::Duration;

/// An owned diagnostic event that can be retained by a sink.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceEvent {
    pub(crate) context: TraceContext,
    pub(crate) name: String,
    pub(crate) kind: EventKind,
    pub(crate) timestamp: Duration,
    pub(crate) fields: Vec<Field>,
}

impl TraceEvent {
    /// Returns the correlation context.
    pub const fn context(&self) -> TraceContext {
        self.context
    }

    /// Returns the span name. Names must not contain sensitive data.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the span lifecycle event kind.
    pub const fn kind(&self) -> EventKind {
        self.kind
    }

    /// Returns elapsed time from the configured clock's origin.
    pub const fn timestamp(&self) -> Duration {
        self.timestamp
    }

    /// Returns the fields captured when the span was started.
    pub fn fields(&self) -> &[Field] {
        &self.fields
    }
}
