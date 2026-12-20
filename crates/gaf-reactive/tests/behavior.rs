use gaf_reactive::*;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn unchanged_values_do_not_notify_and_subscription_drops() {
    let signal = Signal::new(4);
    let observed = Rc::new(RefCell::new(Vec::new()));
    let target = Rc::clone(&observed);
    let subscription = signal.subscribe(move |value| target.borrow_mut().push(value));

    assert!(!signal.set(4));
    assert!(signal.set(5));
    assert_eq!(*observed.borrow(), vec![5]);

    drop(subscription);
    signal.set(6);
    assert_eq!(*observed.borrow(), vec![5]);
}

#[test]
fn nested_transactions_coalesce_each_signal() {
    let signal = Signal::new(0);
    let observed = Rc::new(RefCell::new(Vec::new()));
    let target = Rc::clone(&observed);
    let _subscription = signal.subscribe(move |value| target.borrow_mut().push(value));

    {
        let _outer = Transaction::new();
        signal.set(1);
        {
            let _inner = Transaction::new();
            signal.set(2);
        }
        assert!(observed.borrow().is_empty());
    }
    assert_eq!(*observed.borrow(), vec![2]);
}

#[test]
fn observable_vector_publishes_snapshots() {
    let values = ObservableVec::new();
    let observed = Rc::new(RefCell::new(Vec::new()));
    let target = Rc::clone(&observed);
    let _subscription = values.subscribe(move |snapshot| target.borrow_mut().push(snapshot));
    values.push("item");
    assert_eq!(values.snapshot(), vec!["item"]);
    assert_eq!(*observed.borrow(), vec![vec!["item"]]);
}

#[test]
fn two_way_binding_syncs_both_directions_and_detaches_on_drop() {
    let source = Signal::new(String::from("initial"));
    let target = Signal::new(String::from("target default"));
    let binding = bind_two_way(&source, &target);
    assert_eq!(target.get(), "initial");

    source.set(String::from("from source"));
    assert_eq!(target.get(), "from source");
    target.set(String::from("from target"));
    assert_eq!(source.get(), "from target");

    drop(binding);
    target.set(String::from("detached"));
    assert_eq!(source.get(), "from target");
}
