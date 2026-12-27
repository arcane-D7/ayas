//! Lazy derived values.

use std::any::Any;
use std::cell::RefCell;
use std::marker::PhantomData;
use std::rc::Rc;

use crate::runtime::{self, NodeId, NodeKind};

/// Type-erased memo payload stored in the runtime node.
pub(crate) struct MemoState<T> {
    pub(crate) compute: Rc<dyn Fn() -> T>,
    pub(crate) value: RefCell<Option<T>>,
}

/// A `Copy` handle to a derived value.
///
/// The memo computes its value when created and recomputes lazily on the next read after
/// one of the signals or memos it read has changed.
pub struct Memo<T> {
    id: NodeId,
    _marker: PhantomData<fn() -> T>,
}

impl<T> Clone for Memo<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Memo<T> {}

/// Creates a memo from a compute closure in the current owner scope.
///
/// The closure runs once immediately to establish the initial value and its
/// dependencies.
pub fn memo<T: Clone + 'static>(compute: impl Fn() -> T + 'static) -> Memo<T> {
    let state = MemoState::<T> {
        compute: Rc::new(compute),
        value: RefCell::new(None),
    };
    let cell: Rc<dyn Any> = Rc::new(state);
    let id = runtime::alloc_node(NodeKind::Memo(cell), true);
    let handle = Memo {
        id,
        _marker: PhantomData,
    };
    let _ = handle.get();
    handle
}

impl<T: Clone + 'static> Memo<T> {
    /// Returns the current value, recomputing it first when a dependency changed.
    ///
    /// Subscribes the current observer (memo or effect) to this memo.
    ///
    /// # Panics
    ///
    /// Panics when the memo's owner scope has been disposed, or when it is read
    /// recursively while it is being computed.
    pub fn get(&self) -> T {
        let cell = runtime::memo_cell(self.id);
        let state = match cell.downcast_ref::<MemoState<T>>() {
            Some(state) => state,
            None => panic!("reactive node type mismatch"),
        };
        if runtime::take_memo_dirty(self.id) {
            let compute = Rc::clone(&state.compute);
            let value = runtime::evaluate_observer(self.id, || compute());
            *state.value.borrow_mut() = Some(value);
        }
        runtime::track(self.id);
        let borrow = state.value.borrow();
        match borrow.as_ref() {
            Some(value) => value.clone(),
            None => panic!("memo read while it is being computed"),
        }
    }

    /// This memo's runtime node id (used by tests and diagnostics).
    pub fn id(&self) -> usize {
        self.id
    }
}

impl<T> std::fmt::Debug for Memo<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Memo").field("id", &self.id).finish()
    }
}
