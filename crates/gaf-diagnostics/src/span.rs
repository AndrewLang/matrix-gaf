use crate::{EventKind, Field, TraceContext, TraceEvent, TraceSink};
use gaf_core::Clock;
use std::rc::Rc;

/// An active span that emits an end event exactly once when finished or dropped.
pub struct Span {
    sink: Rc<dyn TraceSink>,
    clock: Rc<dyn Clock>,
    context: TraceContext,
    name: String,
    ended: bool,
}

impl Span {
    /// Starts a span and immediately records its start event.
    ///
    /// Span names and public field values must not contain sensitive data.
    pub fn new(
        sink: Rc<dyn TraceSink>,
        clock: Rc<dyn Clock>,
        context: TraceContext,
        name: impl Into<String>,
        fields: Vec<Field>,
    ) -> Self {
        let name = name.into();
        sink.record(TraceEvent {
            context,
            name: name.clone(),
            kind: EventKind::Started,
            timestamp: clock.now(),
            fields,
        });
        Self {
            sink,
            clock,
            context,
            name,
            ended: false,
        }
    }

    /// Returns this span's context for propagation to child operations.
    pub const fn context(&self) -> TraceContext {
        self.context
    }

    /// Ends the span. Dropping the span afterward does not emit another event.
    pub fn finish(mut self) {
        self.end();
    }

    fn end(&mut self) {
        if !self.ended {
            self.ended = true;
            self.sink.record(TraceEvent {
                context: self.context,
                name: self.name.clone(),
                kind: EventKind::Ended,
                timestamp: self.clock.now(),
                fields: Vec::new(),
            });
        }
    }
}

impl Drop for Span {
    fn drop(&mut self) {
        self.end();
    }
}
