//! Explicit single-thread reactive runtimes with fiber owner scopes.
//!
//! Each [`Runtime`] owns an independent graph and fiber tree. Local state is owner-thread
//! only; [`SharedSignal`] is cross-thread state synchronized back through runtime wakers.
//! Executors keep effects on their runtime's owner thread.

#![forbid(unsafe_code)]

use std::any::Any;
use std::cell::Cell;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::Arc;

pub mod bridge;
mod executor;
pub use bridge::thread_runtime;
pub use executor::{Executor, ImmediateExecutor, QueueExecutor};
mod pool;
pub use pool::ThreadPool;
mod global;
pub use global::{BoundSignal, SharedSignal, Waker};
use global::{ExternalSource, Inbox};

/// Stable node index within a runtime.
type NodeId = usize;
/// Stable fiber index within a runtime.
pub(crate) type FiberId = usize;

type Compute<T> = Rc<dyn Fn() -> T>;
type Run = Rc<dyn Fn()>;

struct MemoState<T> {
    compute: Compute<T>,
    value: RefCell<Option<T>>,
}

enum NodeKind {
    Source(Rc<dyn Any>),
    Memo(Rc<dyn Any>),
    External(Arc<dyn ExternalSource>),
    Effect { run: Run },
}

struct Node {
    kind: NodeKind,
    last_external_version: u64,
    dirty: bool,
    subscribers: Vec<NodeId>,
    dependencies: Vec<NodeId>,
    owner: Option<FiberId>,
}

pub(crate) struct FiberData {
    pub(crate) parent: Option<FiberId>,
    children: Vec<FiberId>,
    nodes: Vec<NodeId>,
    disposed: bool,
}

#[derive(Default)]
pub(crate) struct Graph {
    nodes: Vec<Option<Node>>,
    observer_stack: Vec<NodeId>,
    pub(crate) current_owner: Option<FiberId>,
    batch_depth: usize,
    flushing: bool,
    pending_effects: VecDeque<NodeId>,
    pub(crate) fibers: Vec<Option<FiberData>>,
    roots: usize,
}

pub(crate) struct RuntimeCore {
    pub(crate) graph: RefCell<Graph>,
    executor: Rc<dyn Executor>,
    flush_scheduled: Cell<bool>,
}

/// Cloneable handle to an isolated, single-thread reactive graph.
#[derive(Clone)]
pub struct Runtime {
    pub(crate) core: Rc<RuntimeCore>,
    pub(crate) inbox: Arc<Inbox>,
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}

impl Runtime {
    /// Creates an empty, independent runtime with synchronous execution.
    pub fn new() -> Self {
        Self::with_executor(Rc::new(ImmediateExecutor))
    }

    /// Creates an empty runtime using the supplied owner-thread executor.
    pub fn with_executor(executor: Rc<dyn Executor>) -> Self {
        Self {
            core: Rc::new(RuntimeCore {
                graph: RefCell::new(Graph::default()),
                executor,
                flush_scheduled: Cell::new(false),
            }),
            inbox: Arc::new(Inbox::new()),
        }
    }

    /// Forces all currently pending effects to run synchronously.
    pub fn flush_now(&self) {
        self.core.flush_pending();
    }

    /// Creates a source value owned by the active fiber, if any.
    pub fn signal<T: 'static>(&self, value: T) -> Signal<T> {
        let cell: Rc<dyn Any> = Rc::new(RefCell::new(value));
        Signal {
            core: Rc::clone(&self.core),
            id: self.alloc(NodeKind::Source(cell), false),
            marker: PhantomData,
        }
    }

    /// Creates a lazy memo. Its compute closure first runs on its first read.
    pub fn memo<T: Clone + 'static>(&self, compute: impl Fn() -> T + 'static) -> Memo<T> {
        let state: Rc<dyn Any> = Rc::new(MemoState {
            compute: Rc::new(compute),
            value: RefCell::new(None),
        });
        Memo {
            core: Rc::clone(&self.core),
            id: self.alloc(NodeKind::Memo(state), true),
            marker: PhantomData,
        }
    }

    /// Creates an effect, which runs immediately and after subscribed values change.
    pub fn effect(&self, run: impl Fn() + 'static) -> Effect {
        let id = self.alloc(NodeKind::Effect { run: Rc::new(run) }, false);
        self.core.run_effect(id);
        Effect {
            core: Rc::clone(&self.core),
            id,
        }
    }

    /// Runs writes as one batch, flushing queued effects at the outermost return.
    pub fn batch<R>(&self, f: impl FnOnce() -> R) -> R {
        self.core.graph.borrow_mut().batch_depth += 1;
        let guard = BatchGuard {
            core: Rc::clone(&self.core),
        };
        let result = f();
        drop(guard);
        self.core.flush();
        result
    }

    /// Runs `f` without adding dependencies in this runtime's active observer.
    pub fn untrack<R>(&self, f: impl FnOnce() -> R) -> R {
        let saved = std::mem::take(&mut self.core.graph.borrow_mut().observer_stack);
        let guard = StackGuard {
            core: Rc::clone(&self.core),
            saved: Some(saved),
        };
        let result = f();
        drop(guard);
        result
    }

    /// Creates a root fiber or a child attached to `parent`.
    pub fn fiber(&self, parent: Option<&Fiber>) -> Fiber {
        if let Some(parent) = parent {
            assert!(
                Rc::ptr_eq(&self.core, &parent.core),
                "parent fiber belongs to another runtime"
            );
        }
        let mut graph = self.core.graph.borrow_mut();
        let parent_id = parent.map(|fiber| fiber.id);
        let id = graph.fibers.len();
        graph.fibers.push(Some(FiberData {
            parent: parent_id,
            children: Vec::new(),
            nodes: Vec::new(),
            disposed: false,
        }));
        if let Some(parent_id) = parent_id {
            if let Some(Some(data)) = graph.fibers.get_mut(parent_id) {
                data.children.push(id);
            }
        } else {
            graph.roots += 1;
        }
        Fiber {
            core: Rc::clone(&self.core),
            id,
        }
    }

    /// Returns the currently active fiber in this runtime, if any.
    pub fn current_fiber(&self) -> Option<Fiber> {
        let id = self.core.graph.borrow().current_owner?;
        Some(Fiber {
            core: Rc::clone(&self.core),
            id,
        })
    }

    fn alloc(&self, kind: NodeKind, dirty: bool) -> NodeId {
        let mut graph = self.core.graph.borrow_mut();
        let id = graph.nodes.len();
        let owner = graph.current_owner;
        graph.nodes.push(Some(Node {
            kind,
            last_external_version: 0,
            dirty,
            subscribers: Vec::new(),
            dependencies: Vec::new(),
            owner,
        }));
        if let Some(owner) = owner
            && let Some(Some(fiber)) = graph.fibers.get_mut(owner)
            && !fiber.disposed
        {
            fiber.nodes.push(id);
        }
        id
    }
}

struct ObserverGuard {
    core: Rc<RuntimeCore>,
    id: NodeId,
}
impl Drop for ObserverGuard {
    fn drop(&mut self) {
        let mut graph = self.core.graph.borrow_mut();
        if graph.observer_stack.last() == Some(&self.id) {
            graph.observer_stack.pop();
        } else if let Some(index) = graph.observer_stack.iter().rposition(|id| *id == self.id) {
            graph.observer_stack.remove(index);
        }
    }
}

struct StackGuard {
    core: Rc<RuntimeCore>,
    saved: Option<Vec<NodeId>>,
}
impl Drop for StackGuard {
    fn drop(&mut self) {
        if let Some(saved) = self.saved.take() {
            self.core.graph.borrow_mut().observer_stack = saved;
        }
    }
}
struct BatchGuard {
    core: Rc<RuntimeCore>,
}
impl Drop for BatchGuard {
    fn drop(&mut self) {
        let mut graph = self.core.graph.borrow_mut();
        graph.batch_depth = graph.batch_depth.saturating_sub(1);
    }
}
struct FlushGuard {
    core: Rc<RuntimeCore>,
}
impl Drop for FlushGuard {
    fn drop(&mut self) {
        self.core.graph.borrow_mut().flushing = false;
    }
}
impl RuntimeCore {
    fn track(&self, source: NodeId) {
        let mut graph = self.graph.borrow_mut();
        let Some(observer) = graph.observer_stack.last().copied() else {
            return;
        };
        if observer == source {
            return;
        }
        if let Some(Some(node)) = graph.nodes.get_mut(source)
            && !node.subscribers.contains(&observer)
        {
            node.subscribers.push(observer);
        }
        if let Some(Some(node)) = graph.nodes.get_mut(observer)
            && !node.dependencies.contains(&source)
        {
            node.dependencies.push(source);
        }
    }

    fn evaluate<R>(self: &Rc<Self>, id: NodeId, f: impl FnOnce() -> R) -> R {
        {
            let mut graph = self.graph.borrow_mut();
            let deps = graph
                .nodes
                .get_mut(id)
                .and_then(Option::as_mut)
                .map(|node| std::mem::take(&mut node.dependencies))
                .unwrap_or_default();
            for dep in deps {
                if let Some(Some(node)) = graph.nodes.get_mut(dep) {
                    node.subscribers.retain(|sub| *sub != id);
                }
            }
            graph.observer_stack.push(id);
        }
        let guard = ObserverGuard {
            core: Rc::clone(self),
            id,
        };
        let result = f();
        drop(guard);
        result
    }

    fn notify(self: &Rc<Self>, source: NodeId) {
        self.mark_subscribers(source);
        self.flush();
    }

    fn mark_subscribers(self: &Rc<Self>, source: NodeId) {
        let subscribers = self
            .graph
            .borrow()
            .nodes
            .get(source)
            .and_then(Option::as_ref)
            .map(|node| node.subscribers.clone())
            .unwrap_or_default();
        for id in subscribers {
            let kind = {
                let graph = self.graph.borrow();
                graph
                    .nodes
                    .get(id)
                    .and_then(Option::as_ref)
                    .map(|node| match node.kind {
                        NodeKind::Memo(_) => 1,
                        NodeKind::Effect { .. } => 2,
                        NodeKind::Source(_) | NodeKind::External(_) => 0,
                    })
            };
            match kind {
                Some(1) => {
                    let became_dirty = {
                        let mut graph = self.graph.borrow_mut();
                        if let Some(Some(node)) = graph.nodes.get_mut(id) {
                            let was_clean = !node.dirty;
                            node.dirty = true;
                            was_clean
                        } else {
                            false
                        }
                    };
                    if became_dirty {
                        self.mark_subscribers(id);
                    }
                }
                Some(2) => self.queue(id),
                _ => {}
            }
        }
    }

    fn queue(&self, id: NodeId) {
        let mut graph = self.graph.borrow_mut();
        if !graph.pending_effects.contains(&id) {
            graph.pending_effects.push_back(id);
        }
    }

    fn run_effect(self: &Rc<Self>, id: NodeId) {
        let run = {
            let graph = self.graph.borrow();
            match graph
                .nodes
                .get(id)
                .and_then(Option::as_ref)
                .map(|node| &node.kind)
            {
                Some(NodeKind::Effect { run, .. }) => Some(Rc::clone(run)),
                _ => None,
            }
        };
        if let Some(run) = run {
            self.evaluate(id, || run());
        }
    }

    fn flush(self: &Rc<Self>) {
        let pending = {
            let graph = self.graph.borrow();
            graph.batch_depth == 0 && !graph.pending_effects.is_empty()
        };
        if !pending {
            return;
        }
        if self.executor.is_immediate() {
            self.flush_pending();
        } else if !self.flush_scheduled.replace(true) {
            let core = Rc::clone(self);
            self.executor
                .schedule(Box::new(move || core.flush_pending()));
        }
    }

    fn flush_pending(self: &Rc<Self>) {
        self.flush_scheduled.set(false);
        let ready = {
            let mut graph = self.graph.borrow_mut();
            if graph.batch_depth != 0 || graph.flushing || graph.pending_effects.is_empty() {
                false
            } else {
                graph.flushing = true;
                true
            }
        };
        if !ready {
            return;
        }
        let guard = FlushGuard {
            core: Rc::clone(self),
        };
        loop {
            let id = self.graph.borrow_mut().pending_effects.pop_front();
            match id {
                Some(id) => self.run_effect(id),
                None => break,
            }
        }
        drop(guard);
        self.flush();
    }

    fn dispose_node(&self, id: NodeId) {
        let mut graph = self.graph.borrow_mut();
        let Some(node) = graph.nodes.get_mut(id).and_then(Option::take) else {
            return;
        };
        if let Some(owner) = node.owner
            && let Some(Some(fiber)) = graph.fibers.get_mut(owner)
        {
            fiber.nodes.retain(|owned| *owned != id);
        }
        for dep in node.dependencies {
            if let Some(Some(item)) = graph.nodes.get_mut(dep) {
                item.subscribers.retain(|sub| *sub != id);
            }
        }
        for sub in node.subscribers {
            if let Some(Some(item)) = graph.nodes.get_mut(sub) {
                item.dependencies.retain(|dep| *dep != id);
            }
        }
        graph.pending_effects.retain(|pending| *pending != id);
    }

    pub(crate) fn dispose_fiber(&self, root: FiberId) {
        let (children, nodes) = {
            let mut graph = self.graph.borrow_mut();
            let Some(Some(data)) = graph.fibers.get_mut(root) else {
                return;
            };
            if data.disposed {
                return;
            }
            data.disposed = true;
            (
                std::mem::take(&mut data.children),
                std::mem::take(&mut data.nodes),
            )
        };
        for child in children {
            self.dispose_fiber(child);
        }
        for node in nodes {
            self.dispose_node(node);
        }
    }
}

pub use fiber::Fiber;
mod fiber;
mod handles;
pub use handles::{Effect, Memo, Signal};
