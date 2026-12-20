use crate::{TraceEvent, TraceSink};

/// A sink that explicitly discards all events.
#[derive(Default)]
pub struct NoopSink;

impl TraceSink for NoopSink {
    fn record(&self, _event: TraceEvent) {}
}
