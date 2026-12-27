//! Thread-local reactive runtime: node graph, dependency tracking, effects and scopes.

use std::any::Any;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

pub(crate) type NodeId = usize;
pub(crate) type ScopeId = usize;

pub(crate) enum NodeKind {
    /// A mutable value stored as `Rc<RefCell<T>>`.
    Source(Rc<dyn Any>),
    /// A derived value stored as `Rc<MemoState<T>>` (see `memo.rs`).
    Memo(Rc<dyn Any>),
    /// A side effect stored as `Rc<dyn Fn()>`.
    Effect(Rc<dyn Fn()>),
}

pub(crate) struct Node {
    pub(crate) kind: NodeKind,
    /// Memo dirty flag (set by an upstream change, cleared on recompute).
    pub(crate) dirty: bool,
    /// Downstream nodes subscribed to this node.
    pub(crate) subscribers: Vec<NodeId>,
    /// Upstream nodes this memo or effect read on its last evaluation.
    pub(crate) dependencies: Vec<NodeId>,
}

struct Scope {
    children: Vec<ScopeId>,
    nodes: Vec<NodeId>,
    disposed: bool,
}

#[derive(Default)]
pub(crate) struct Runtime {
    nodes: Vec<Option<Node>>,
    scopes: Vec<Option<Scope>>,
    observer_stack: Vec<NodeId>,
    current_owner: Option<ScopeId>,
    batch_depth: u32,
    flushing: bool,
    pending_effects: VecDeque<NodeId>,
}

thread_local! {
    static RUNTIME: RefCell<Runtime> = RefCell::new(Runtime::default());
}

pub(crate) fn with_runtime<R>(f: impl FnOnce(&mut Runtime) -> R) -> R {
    RUNTIME.with(|cell| f(&mut cell.borrow_mut()))
}

pub(crate) fn alloc_node(kind: NodeKind, dirty: bool) -> NodeId {
    with_runtime(|rt| {
        let id = rt.nodes.len();
        rt.nodes.push(Some(Node {
            kind,
            dirty,
            subscribers: Vec::new(),
            dependencies: Vec::new(),
        }));
        if let Some(scope_id) = rt.current_owner
            && let Some(Some(scope)) = rt.scopes.get_mut(scope_id)
        {
            scope.nodes.push(id);
        }
        id
    })
}

#[cfg(test)]
pub(crate) fn node_exists(id: NodeId) -> bool {
    with_runtime(|rt| rt.nodes.get(id).is_some_and(Option::is_some))
}

/// Returns the source value cell `Rc<RefCell<T>>` or panics when the node is gone.
pub(crate) fn source_cell(id: NodeId) -> Rc<dyn Any> {
    with_runtime(|rt| match rt.nodes.get(id).and_then(Option::as_ref) {
        Some(Node {
            kind: NodeKind::Source(cell),
            ..
        }) => Rc::clone(cell),
        _ => panic!("signal used after its owner scope was disposed"),
    })
}

/// Returns the memo state cell or panics when the node is gone.
pub(crate) fn memo_cell(id: NodeId) -> Rc<dyn Any> {
    with_runtime(|rt| match rt.nodes.get(id).and_then(Option::as_ref) {
        Some(Node {
            kind: NodeKind::Memo(cell),
            ..
        }) => Rc::clone(cell),
        _ => panic!("memo used after its owner scope was disposed"),
    })
}

pub(crate) fn take_memo_dirty(id: NodeId) -> bool {
    with_runtime(|rt| {
        let Some(Some(node)) = rt.nodes.get_mut(id) else {
            return false;
        };
        std::mem::replace(&mut node.dirty, false)
    })
}

pub(crate) fn effect_fn(id: NodeId) -> Option<Rc<dyn Fn()>> {
    with_runtime(|rt| match rt.nodes.get(id).and_then(Option::as_ref) {
        Some(Node {
            kind: NodeKind::Effect(func),
            ..
        }) => Some(Rc::clone(func)),
        _ => None,
    })
}

/// Records that the observer currently being evaluated read `source`.
pub(crate) fn track(source: NodeId) {
    with_runtime(|rt| {
        let Some(observer) = rt.observer_stack.last().copied() else {
            return;
        };
        if observer == source {
            return;
        }
        if let Some(Some(node)) = rt.nodes.get_mut(source)
            && !node.subscribers.contains(&observer)
        {
            node.subscribers.push(observer);
        }
        if let Some(Some(node)) = rt.nodes.get_mut(observer)
            && !node.dependencies.contains(&source)
        {
            node.dependencies.push(source);
        }
    });
}

/// Clears the dependencies of `id`, pushes it as the current observer and runs `f`.
pub(crate) fn evaluate_observer<R>(id: NodeId, f: impl FnOnce() -> R) -> R {
    with_runtime(|rt| {
        let dependencies = match rt.nodes.get_mut(id).and_then(Option::as_mut) {
            Some(node) => std::mem::take(&mut node.dependencies),
            None => Vec::new(),
        };
        for dep in dependencies {
            if let Some(Some(node)) = rt.nodes.get_mut(dep) {
                node.subscribers.retain(|sub| *sub != id);
            }
        }
        rt.observer_stack.push(id);
    });
    let guard = ObserverGuard { id };
    let result = f();
    drop(guard);
    result
}

struct ObserverGuard {
    id: NodeId,
}

impl Drop for ObserverGuard {
    fn drop(&mut self) {
        with_runtime(|rt| {
            if rt.observer_stack.last() == Some(&self.id) {
                rt.observer_stack.pop();
            } else if let Some(position) = rt.observer_stack.iter().rposition(|id| *id == self.id) {
                rt.observer_stack.remove(position);
            }
        });
    }
}

/// Marks downstream memos dirty and queues downstream effects after a write.
pub(crate) fn notify(source: NodeId) {
    with_runtime(|rt| mark_subscribers(rt, source));
    flush_pending_effects();
}

fn mark_subscribers(rt: &mut Runtime, source: NodeId) {
    let subscribers = match rt.nodes.get(source).and_then(Option::as_ref) {
        Some(node) => node.subscribers.clone(),
        None => return,
    };
    let mut dirty_memos = Vec::new();
    for subscriber in subscribers {
        match subscriber_kind(rt, subscriber) {
            SubscriberKind::Memo => {
                if mark_memo_dirty(rt, subscriber) {
                    dirty_memos.push(subscriber);
                }
            }
            SubscriberKind::Effect => queue_effect(rt, subscriber),
            SubscriberKind::Other => {}
        }
    }
    for memo in dirty_memos {
        mark_subscribers(rt, memo);
    }
}

enum SubscriberKind {
    Memo,
    Effect,
    Other,
}

fn subscriber_kind(rt: &Runtime, id: NodeId) -> SubscriberKind {
    match rt
        .nodes
        .get(id)
        .and_then(Option::as_ref)
        .map(|node| &node.kind)
    {
        Some(NodeKind::Memo(_)) => SubscriberKind::Memo,
        Some(NodeKind::Effect(_)) => SubscriberKind::Effect,
        _ => SubscriberKind::Other,
    }
}

fn mark_memo_dirty(rt: &mut Runtime, id: NodeId) -> bool {
    if let Some(Some(node)) = rt.nodes.get_mut(id)
        && !node.dirty
    {
        node.dirty = true;
        return true;
    }
    false
}

fn queue_effect(rt: &mut Runtime, id: NodeId) {
    if !rt.pending_effects.contains(&id) {
        rt.pending_effects.push_back(id);
    }
}

pub(crate) fn run_effect(id: NodeId) {
    let Some(func) = effect_fn(id) else {
        return;
    };
    evaluate_observer(id, || func());
}

struct FlushGuard;

impl Drop for FlushGuard {
    fn drop(&mut self) {
        with_runtime(|rt| rt.flushing = false);
    }
}

/// Runs queued effects unless a batch is open or another flush is running.
pub(crate) fn flush_pending_effects() {
    let ready =
        with_runtime(|rt| rt.batch_depth == 0 && !rt.flushing && !rt.pending_effects.is_empty());
    if !ready {
        return;
    }
    with_runtime(|rt| rt.flushing = true);
    let _guard = FlushGuard;
    loop {
        let next = with_runtime(|rt| rt.pending_effects.pop_front());
        match next {
            Some(id) => run_effect(id),
            None => break,
        }
    }
}

/// Disposes a node and clears its dependency edges from the graph.
pub(crate) fn dispose_node(id: NodeId) {
    with_runtime(|rt| {
        let Some(node) = rt.nodes.get_mut(id).and_then(Option::take) else {
            return;
        };
        for dep in &node.dependencies {
            if let Some(Some(dep_node)) = rt.nodes.get_mut(*dep) {
                dep_node.subscribers.retain(|sub| *sub != id);
            }
        }
        for sub in &node.subscribers {
            if let Some(Some(sub_node)) = rt.nodes.get_mut(*sub) {
                sub_node.dependencies.retain(|dep| *dep != id);
            }
        }
    });
}

pub(crate) fn current_scope() -> Option<ScopeId> {
    with_runtime(|rt| rt.current_owner)
}

pub(crate) fn create_scope(parent: Option<ScopeId>) -> ScopeId {
    with_runtime(|rt| {
        let id = rt.scopes.len();
        rt.scopes.push(Some(Scope {
            children: Vec::new(),
            nodes: Vec::new(),
            disposed: false,
        }));
        if let Some(parent_id) = parent
            && let Some(Some(scope)) = rt.scopes.get_mut(parent_id)
        {
            scope.children.push(id);
        }
        id
    })
}

pub(crate) fn enter_scope(scope: Option<ScopeId>) -> Option<ScopeId> {
    with_runtime(|rt| std::mem::replace(&mut rt.current_owner, scope))
}

pub(crate) fn dispose_scope(root: ScopeId) {
    let mut stack = vec![root];
    while let Some(scope_id) = stack.pop() {
        let (nodes, children) = with_runtime(|rt| {
            let Some(Some(scope)) = rt.scopes.get_mut(scope_id) else {
                return (Vec::new(), Vec::new());
            };
            if scope.disposed {
                return (Vec::new(), Vec::new());
            }
            scope.disposed = true;
            (
                std::mem::take(&mut scope.nodes),
                std::mem::take(&mut scope.children),
            )
        });
        stack.extend(children);
        for node_id in nodes {
            dispose_node(node_id);
        }
    }
}

/// Suspends dependency tracking while `f` runs.
pub fn untrack<R>(f: impl FnOnce() -> R) -> R {
    let saved = with_runtime(|rt| std::mem::take(&mut rt.observer_stack));
    let guard = StackRestore(saved);
    let result = f();
    drop(guard);
    result
}

struct StackRestore(Vec<NodeId>);

impl Drop for StackRestore {
    fn drop(&mut self) {
        let saved = std::mem::take(&mut self.0);
        with_runtime(|rt| rt.observer_stack = saved);
    }
}

/// Groups writes so effects run once when the outermost batch ends.
pub fn batch<R>(f: impl FnOnce() -> R) -> R {
    with_runtime(|rt| rt.batch_depth += 1);
    let guard = BatchGuard;
    let result = f();
    drop(guard);
    flush_pending_effects();
    result
}

struct BatchGuard;

impl Drop for BatchGuard {
    fn drop(&mut self) {
        with_runtime(|rt| rt.batch_depth = rt.batch_depth.saturating_sub(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scopes_dispose_recursively() {
        let parent = create_scope(current_scope());
        let child = create_scope(Some(parent));
        let node = alloc_node(NodeKind::Effect(Rc::new(|| {})), false);
        with_runtime(|rt| {
            if let Some(Some(scope)) = rt.scopes.get_mut(child) {
                scope.nodes.push(node);
            }
        });
        assert!(node_exists(node));
        dispose_scope(parent);
        assert!(!node_exists(node));
    }

    #[test]
    fn observer_stack_stays_balanced() {
        let scope = create_scope(current_scope());
        let node = alloc_node(NodeKind::Effect(Rc::new(|| {})), false);
        with_runtime(|rt| {
            if let Some(Some(scope)) = rt.scopes.get_mut(scope) {
                scope.nodes.push(node);
            }
        });
        let depth = evaluate_observer(node, || with_runtime(|rt| rt.observer_stack.len()));
        assert_eq!(depth, 1);
        let after = with_runtime(|rt| rt.observer_stack.len());
        assert_eq!(after, 0);
        dispose_scope(scope);
    }

    #[test]
    fn a_panicking_observer_still_pops_the_stack() {
        let scope = create_scope(current_scope());
        let node = alloc_node(NodeKind::Effect(Rc::new(|| {})), false);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            evaluate_observer(node, || {
                panic!("boom");
            });
        }));
        assert!(result.is_err());
        assert_eq!(with_runtime(|rt| rt.observer_stack.len()), 0);
        dispose_scope(scope);
    }
}
