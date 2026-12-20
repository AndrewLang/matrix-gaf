/// A snapshot of platform capabilities relevant to portable service selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlatformCapabilities {
    pub native_windows: bool,
    pub popup_windows: bool,
    pub clipboard: bool,
    pub secure_storage: bool,
    pub background_workers: bool,
}
