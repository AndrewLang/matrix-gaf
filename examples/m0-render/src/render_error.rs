use std::{error::Error, fmt};

#[derive(Debug)]
pub(crate) struct RenderError(pub(crate) String);

impl fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for RenderError {}
