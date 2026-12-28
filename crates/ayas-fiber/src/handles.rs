//! Runtime-bound source, memo, and effect handles.
use std::cell::RefCell;
use std::marker::PhantomData;
use std::rc::Rc;

use crate::{MemoState, NodeId, NodeKind, RuntimeCore};

/// A cloneable handle to a mutable source in one runtime.
#[derive(Clone)]
pub struct Signal<T> {
    pub(crate) core: Rc<RuntimeCore>,
    pub(crate) id: NodeId,
    pub(crate) marker: PhantomData<fn() -> T>,
}
impl<T: 'static> Signal<T> {
    /// Reads by reference and tracks the active observer in this signal's runtime.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        let cell = self.source();
        self.core.track(self.id);
        f(&cell.borrow())
    }
    /// Replaces the value and notifies subscribers.
    pub fn set(&self, value: T) {
        *self.source().borrow_mut() = value;
        self.core.notify(self.id);
    }
    /// Mutates the value and notifies subscribers once.
    pub fn update(&self, f: impl FnOnce(&mut T)) {
        f(&mut self.source().borrow_mut());
        self.core.notify(self.id);
    }
    fn source(&self) -> Rc<RefCell<T>> {
        let cell = {
            let graph = self.core.graph.borrow();
            match graph
                .nodes
                .get(self.id)
                .and_then(Option::as_ref)
                .map(|node| &node.kind)
            {
                Some(NodeKind::Source(cell)) => Rc::clone(cell),
                _ => panic!("signal used after disposal or with wrong type"),
            }
        };
        Rc::downcast(cell).unwrap_or_else(|_| panic!("signal type mismatch"))
    }
    /// Returns this handle's runtime-local node id.
    pub fn id(&self) -> usize {
        self.id
    }
}
impl<T: Clone + 'static> Signal<T> {
    /// Clones and returns the current value.
    pub fn get(&self) -> T {
        self.with(Clone::clone)
    }
}

/// Cloneable handle to a lazily computed derived value.
#[derive(Clone)]
pub struct Memo<T> {
    pub(crate) core: Rc<RuntimeCore>,
    pub(crate) id: NodeId,
    pub(crate) marker: PhantomData<fn() -> T>,
}
impl<T: Clone + 'static> Memo<T> {
    /// Returns the memo value, computing on first read and after invalidation.
    pub fn get(&self) -> T {
        let state = {
            let graph = self.core.graph.borrow();
            match graph
                .nodes
                .get(self.id)
                .and_then(Option::as_ref)
                .map(|node| &node.kind)
            {
                Some(NodeKind::Memo(state)) => Rc::clone(state),
                _ => panic!("memo used after disposal or with wrong type"),
            }
        };
        let state =
            Rc::downcast::<MemoState<T>>(state).unwrap_or_else(|_| panic!("memo type mismatch"));
        let dirty = self
            .core
            .graph
            .borrow_mut()
            .nodes
            .get_mut(self.id)
            .and_then(Option::as_mut)
            .is_some_and(|node| std::mem::replace(&mut node.dirty, false));
        if dirty {
            let compute = Rc::clone(&state.compute);
            let value = self.core.evaluate(self.id, || compute());
            *state.value.borrow_mut() = Some(value);
        }
        self.core.track(self.id);
        state
            .value
            .borrow()
            .as_ref()
            .cloned()
            .unwrap_or_else(|| panic!("recursive memo read"))
    }
    /// Returns this handle's runtime-local node id.
    pub fn id(&self) -> usize {
        self.id
    }
}

/// Handle for an effect; dropping it does not dispose the effect.
pub struct Effect {
    pub(crate) core: Rc<RuntimeCore>,
    pub(crate) id: NodeId,
}
impl Effect {
    /// Removes the effect and all of its dependency edges.
    pub fn dispose(self) {
        self.core.dispose_node(self.id);
    }
    /// Returns this handle's runtime-local node id.
    pub fn id(&self) -> usize {
        self.id
    }
}
