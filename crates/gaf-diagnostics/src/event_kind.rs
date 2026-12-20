/// The lifecycle event recorded for a span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventKind {
    /// The span has started.
    Started,
    /// The span has ended.
    Ended,
}
