/// The application host's lifecycle state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostState {
    /// The host has not started.
    Created,
    /// All services started successfully.
    Running,
    /// The host has stopped.
    Stopped,
    /// Startup failed and previously started services were rolled back.
    Failed,
}
