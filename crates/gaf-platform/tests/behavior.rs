use gaf_core::StableId;
use gaf_platform::*;
use std::cell::Cell;
use std::rc::Rc;

struct LocalDispatcher;

impl Dispatcher for LocalDispatcher {
    fn post(&self, action: Box<dyn FnOnce()>) -> Result<(), PlatformError> {
        action();
        Ok(())
    }

    fn is_current(&self) -> bool {
        true
    }
}

#[test]
fn file_reference_does_not_expose_a_path() {
    let file = FileReference::new(
        StableId::new(7),
        "photo.jpg",
        PermissionState::RequiresUserAction,
    );
    assert_eq!(file.id().get(), 7);
    assert_eq!(file.display_name(), "photo.jpg");
    assert_eq!(file.permission(), PermissionState::RequiresUserAction);
}

#[test]
fn dispatcher_accepts_ui_local_non_send_work() {
    let dispatcher = LocalDispatcher;
    let completed = Rc::new(Cell::new(false));
    let task_state = Rc::clone(&completed);
    dispatcher
        .post(Box::new(move || task_state.set(true)))
        .unwrap();
    assert!(dispatcher.is_current());
    assert!(completed.get());
}
