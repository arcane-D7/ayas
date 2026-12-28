//! Low-level node bridge for compatibility layers such as `ayas-reactive`.
//! All identifiers are local to [`thread_runtime`].
use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use crate::{Fiber, NodeKind, Runtime};

thread_local! {
    /// The sole thread-local default graph. Explicit runtimes remain independent.
    static THREAD_RUNTIME: RefCell<Runtime> = RefCell::new(Runtime::new());
}

/// Returns the lazily initialized runtime shared by this thread.
pub fn thread_runtime() -> Runtime {
    THREAD_RUNTIME.with(|runtime| runtime.borrow().clone())
}

/// Allocates a source node containing an erased `Rc<RefCell<T>>` cell.
pub fn alloc_source_any(cell: Rc<dyn Any>) -> usize {
    let rt = thread_runtime();
    rt.alloc(NodeKind::Source(cell), false)
}

/// Returns a source cell by runtime-local id.
pub fn source_cell(id: usize) -> Rc<dyn Any> {
    let rt = thread_runtime();
    let graph = rt.core.graph.borrow();
    match graph
        .nodes
        .get(id)
        .and_then(Option::as_ref)
        .map(|node| &node.kind)
    {
        Some(NodeKind::Source(cell)) => Rc::clone(cell),
        _ => panic!("source used after disposal or with wrong type"),
    }
}

/// Allocates an erased memo state as a lazy memo node.
pub fn alloc_memo_any(state: Rc<dyn Any>) -> usize {
    let rt = thread_runtime();
    rt.alloc(NodeKind::Memo(state), true)
}

/// Returns a memo cell by runtime-local id.
pub fn memo_cell(id: usize) -> Rc<dyn Any> {
    let rt = thread_runtime();
    let graph = rt.core.graph.borrow();
    match graph
        .nodes
        .get(id)
        .and_then(Option::as_ref)
        .map(|node| &node.kind)
    {
        Some(NodeKind::Memo(cell)) => Rc::clone(cell),
        _ => panic!("memo used after disposal or with wrong type"),
    }
}

/// Takes and clears the memo dirty flag.
pub fn take_memo_dirty(id: usize) -> bool {
    let rt = thread_runtime();
    let mut graph = rt.core.graph.borrow_mut();
    graph
        .nodes
        .get_mut(id)
        .and_then(Option::as_mut)
        .is_some_and(|node| std::mem::replace(&mut node.dirty, false))
}

/// Allocates and immediately runs an effect node.
pub fn alloc_effect(run: Rc<dyn Fn()>) -> usize {
    let rt = thread_runtime();
    let id = rt.alloc(NodeKind::Effect { run }, false);
    rt.core.run_effect(id);
    id
}

/// Returns the callback for a live effect node.
pub fn effect_fn(id: usize) -> Option<Rc<dyn Fn()>> {
    let rt = thread_runtime();
    let graph = rt.core.graph.borrow();
    match graph
        .nodes
        .get(id)
        .and_then(Option::as_ref)
        .map(|node| &node.kind)
    {
        Some(NodeKind::Effect { run }) => Some(Rc::clone(run)),
        _ => None,
    }
}

/// Tracks `source` in the active observer.
pub fn track(source: usize) {
    thread_runtime().core.track(source);
}
/// Evaluates a node as the active observer.
pub fn evaluate_observer<R>(id: usize, f: impl FnOnce() -> R) -> R {
    thread_runtime().core.evaluate(id, f)
}
/// Notifies subscribers of a source write.
pub fn notify(source: usize) {
    thread_runtime().core.notify(source);
}
/// Runs a live effect node.
pub fn run_effect(id: usize) {
    thread_runtime().core.run_effect(id);
}
/// Disposes a live node and removes its dependency edges.
pub fn dispose_node(id: usize) {
    thread_runtime().core.dispose_node(id);
}

/// Runs a closure without reactive dependency tracking.
pub fn untrack<R>(f: impl FnOnce() -> R) -> R {
    thread_runtime().untrack(f)
}
/// Runs a closure in a batched update.
pub fn batch<R>(f: impl FnOnce() -> R) -> R {
    thread_runtime().batch(f)
}

/// Returns the active fiber, if called from a fiber scope.
pub fn current_fiber() -> Option<Fiber> {
    thread_runtime().current_fiber()
}
/// Returns a handle for a live fiber id on the default runtime.
pub fn fiber_handle(id: usize) -> Option<Fiber> {
    let rt = thread_runtime();
    let live = rt
        .core
        .graph
        .borrow()
        .fibers
        .get(id)
        .is_some_and(Option::is_some);
    live.then_some(Fiber {
        core: Rc::clone(&rt.core),
        id,
    })
}

/// Creates a root or child fiber on the default runtime.
pub fn create_fiber(parent: Option<&Fiber>) -> Fiber {
    thread_runtime().fiber(parent)
}
/// Enters a fiber scope.
pub fn with_fiber<R>(fiber: &Fiber, f: impl FnOnce() -> R) -> R {
    fiber.with(f)
}
/// Disposes a fiber and all owned nodes.
pub fn dispose_fiber(fiber: &Fiber) {
    fiber.dispose();
}
