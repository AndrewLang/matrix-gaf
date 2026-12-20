use crate::TraceEvent;

/// Receives structured events on the thread that owns the span.
pub trait TraceSink {
    /// Records an event. Implementations must not retain sensitive input.
    fn record(&self, event: TraceEvent);
}
