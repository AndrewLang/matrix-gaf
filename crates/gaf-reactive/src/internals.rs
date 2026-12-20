use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    rc::Rc,
};

pub(crate) type Listener<T> = Rc<dyn Fn(T)>;

thread_local! {
    static NEXT_ID: Cell<u64> = const { Cell::new(1) };
    pub(crate) static TRANSACTION: RefCell<TransactionState> = RefCell::new(TransactionState::default());
}

#[derive(Default)]
pub(crate) struct TransactionState {
    pub(crate) depth: usize,
    pending: BTreeMap<u64, Box<dyn FnOnce()>>,
}

pub(crate) fn next_id() -> u64 {
    NEXT_ID.with(|next| {
        let id = next.get();
        next.set(id.wrapping_add(1));
        id
    })
}

pub(crate) fn schedule(id: u64, notification: Box<dyn FnOnce()>) {
    TRANSACTION.with(|transaction| {
        let mut transaction = transaction.borrow_mut();
        if transaction.depth == 0 {
            drop(transaction);
            notification();
        } else {
            transaction.pending.insert(id, notification);
        }
    });
}

pub(crate) fn flush_transactions() {
    loop {
        let notification = TRANSACTION.with(|transaction| {
            transaction
                .borrow_mut()
                .pending
                .pop_first()
                .map(|(_, action)| action)
        });
        match notification {
            Some(action) => action(),
            None => break,
        }
    }
}

pub(crate) struct SignalInner<T> {
    pub(crate) id: u64,
    pub(crate) value: RefCell<T>,
    pub(crate) listeners: RefCell<BTreeMap<u64, Listener<T>>>,
}

impl<T: Clone + 'static> SignalInner<T> {
    pub(crate) fn notify(&self) {
        let value = self.value.borrow().clone();
        let listeners: Vec<_> = self.listeners.borrow().values().cloned().collect();
        for listener in listeners {
            listener(value.clone());
        }
    }
}
