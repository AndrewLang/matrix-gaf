use gaf_core::StableId;

/// Identifies a span and operation using caller-supplied IDs unique within their scopes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceContext {
    operation_id: StableId,
    span_id: StableId,
    parent_span_id: Option<StableId>,
}

impl TraceContext {
    /// Creates a root span context for an operation.
    pub const fn root(operation_id: StableId, span_id: StableId) -> Self {
        Self {
            operation_id,
            span_id,
            parent_span_id: None,
        }
    }

    /// Creates a child context, retaining this context's operation ID.
    pub const fn child(self, span_id: StableId) -> Self {
        Self {
            operation_id: self.operation_id,
            span_id,
            parent_span_id: Some(self.span_id),
        }
    }

    /// Returns the ID shared by all spans in this operation.
    pub const fn operation_id(self) -> StableId {
        self.operation_id
    }

    /// Returns this span's caller-assigned ID.
    pub const fn span_id(self) -> StableId {
        self.span_id
    }

    /// Returns the direct parent span ID, if any.
    pub const fn parent_span_id(self) -> Option<StableId> {
        self.parent_span_id
    }
}
