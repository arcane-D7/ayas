//! `Copy` signal handles.

use std::any::Any;
use std::cell::RefCell;
use std::marker::PhantomData;
use std::rc::Rc;

use crate::runtime::{self, NodeId, NodeKind};

/// A `Copy` handle to a reactive value.
///
/// Signals are owned by the [`Owner`](crate::Owner) scope active when they are created.
/// Reading a signal inside a memo or effect subscribes that observer to it.
pub struct Signal<T> {
    id: NodeId,
    _marker: PhantomData<fn() -> T>,
}

impl<T> Clone for Signal<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Signal<T> {}

/// Creates a signal with an initial value in the current owner scope.
pub fn signal<T: 'static>(value: T) -> Signal<T> {
    let cell: Rc<dyn Any> = Rc::new(RefCell::new(value));
    let id = runtime::alloc_node(NodeKind::Source(cell), false);
    Signal {
        id,
        _marker: PhantomData,
    }
}

impl<T: 'static> Signal<T> {
    /// This signal's runtime node id (used by tests and diagnostics).
    pub fn id(&self) -> usize {
        self.id
    }

    /// Reads the value with a closure, without cloning it.
    ///
    /// Subscribes the current observer (memo or effect) to this signal.
    ///
    /// # Panics
    ///
    /// Panics when the signal's owner scope has been disposed.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        let cell = runtime::source_cell(self.id);
        let value = match cell.downcast_ref::<RefCell<T>>() {
            Some(cell) => cell.borrow(),
            None => panic!("reactive node type mismatch"),
        };
        runtime::track(self.id);
        f(&value)
    }
}

impl<T: Clone + 'static> Signal<T> {
    /// Clones and returns the current value.
    ///
    /// Subscribes the current observer (memo or effect) to this signal.
    ///
    /// # Panics
    ///
    /// Panics when the signal's owner scope has been disposed.
    pub fn get(&self) -> T {
        self.with(T::clone)
    }
}

impl<T: 'static> Signal<T> {
    /// Replaces the value and notifies subscribers.
    ///
    /// # Panics
    ///
    /// Panics when the signal's owner scope has been disposed.
    pub fn set(&self, value: T) {
        let cell = runtime::source_cell(self.id);
        match cell.downcast_ref::<RefCell<T>>() {
            Some(cell) => *cell.borrow_mut() = value,
            None => panic!("reactive node type mismatch"),
        }
        runtime::notify(self.id);
    }

    /// Updates the value in place and notifies subscribers once.
    ///
    /// # Panics
    ///
    /// Panics when the signal's owner scope has been disposed.
    pub fn update(&self, f: impl FnOnce(&mut T)) {
        let cell = runtime::source_cell(self.id);
        match cell.downcast_ref::<RefCell<T>>() {
            Some(cell) => f(&mut cell.borrow_mut()),
            None => panic!("reactive node type mismatch"),
        }
        runtime::notify(self.id);
    }
}

impl<T> std::fmt::Debug for Signal<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Signal").field("id", &self.id).finish()
    }
}
