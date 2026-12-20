/// A diagnostic field whose sensitive values are redacted before storage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    name: String,
    value: String,
}

impl Field {
    /// Creates a field whose value is explicitly safe to record.
    pub fn public(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
        }
    }

    /// Creates a redacted field without storing the sensitive value.
    pub fn sensitive(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: "[REDACTED]".to_owned(),
        }
    }

    /// Returns the field name. Names must not contain sensitive data.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the recorded or redacted value.
    pub fn value(&self) -> &str {
        &self.value
    }
}
