use std::{future::Future, pin::Pin};

/// A local future that is not required to be `Send`.
pub type LocalFuture<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;
