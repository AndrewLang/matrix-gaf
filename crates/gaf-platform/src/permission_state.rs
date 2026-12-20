/// Permission state associated with a provider-owned file reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionState {
    Granted,
    RequiresUserAction,
    Denied,
}
