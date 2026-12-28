//! Thread-safe shared values and local runtime bindings.
//!
//! A poisoned standard-library lock is recovered with `into_inner`, preserving access
//! to the stored value instead of panicking during later reads or writes.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock, Weak};

use crate::{NodeKind, Runtime, RuntimeCore};

/// Callback invoked on the writing thread when a runtime first becomes pending.
pub type Waker = Arc<dyn Fn() + Send + Sync>;

/// A thread-safe value that can be observed by one or more local runtimes.
pub struct SharedSignal<T: Send + Sync + 'static> {
    pub(crate) cell: Arc<SharedCell<T>>,
}

impl<T: Send + Sync + 'static> Clone for SharedSignal<T> {
    fn clone(&self) -> Self {
        Self {
            cell: Arc::clone(&self.cell),
        }
    }
}

pub(crate) struct SharedCell<T: Send + Sync + 'static> {
    value: RwLock<T>,
    version: AtomicU64,
    watchers: Mutex<Vec<Weak<Inbox>>>,
}

impl<T: Send + Sync + 'static> SharedSignal<T> {
    /// Creates a shared signal with the supplied initial value.
    pub fn new(value: T) -> Self {
        Self {
            cell: Arc::new(SharedCell {
                value: RwLock::new(value),
                version: AtomicU64::new(0),
                watchers: Mutex::new(Vec::new()),
            }),
        }
    }

    /// Clones and returns the current value.
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.with(Clone::clone)
    }

    /// Reads the value while holding a shared lock.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        let value = self.cell.value.read().unwrap_or_else(|e| e.into_inner());
        f(&value)
    }

    /// Replaces the value and publishes a new version.
    pub fn set(&self, value: T) {
        *self.cell.value.write().unwrap_or_else(|e| e.into_inner()) = value;
        self.publish();
    }

    /// Mutates the value and publishes one new version.
    pub fn update(&self, f: impl FnOnce(&mut T)) {
        f(&mut self.cell.value.write().unwrap_or_else(|e| e.into_inner()));
        self.publish();
    }

    /// Returns the monotonically increasing write version.
    pub fn version(&self) -> u64 {
        self.cell.version.load(Ordering::Acquire)
    }

    fn publish(&self) {
        self.cell.version.fetch_add(1, Ordering::AcqRel);
        let watchers = {
            let mut list = self.cell.watchers.lock().unwrap_or_else(|e| e.into_inner());
            list.retain(|watcher| watcher.strong_count() > 0);
            list.iter().filter_map(Weak::upgrade).collect::<Vec<_>>()
        };
        for watcher in watchers {
            watcher.wake();
        }
    }
}

/// A local graph node that tracks reads from a shared signal.
#[derive(Clone)]
pub struct BoundSignal<T: Send + Sync + 'static> {
    core: std::rc::Rc<RuntimeCore>,
    id: usize,
    cell: Arc<SharedCell<T>>,
}

impl<T: Send + Sync + 'static> BoundSignal<T> {
    /// Clones and returns the current shared value while tracking this node.
    pub fn get(&self) -> T
    where
        T: Clone,
    {
        self.with(Clone::clone)
    }

    /// Reads the shared value while tracking this node in the runtime.
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        self.core.track(self.id);
        let value = self.cell.value.read().unwrap_or_else(|e| e.into_inner());
        f(&value)
    }

    /// Returns this binding's runtime-local graph node id.
    pub fn id(&self) -> usize {
        self.id
    }
}

pub(crate) trait ExternalSource: Send + Sync {
    fn version(&self) -> u64;
}

impl<T: Send + Sync + 'static> ExternalSource for SharedCell<T> {
    fn version(&self) -> u64 {
        self.version.load(Ordering::Acquire)
    }
}

/// Runtime inbox used to coalesce cross-thread notifications.
pub(crate) struct Inbox {
    pending: AtomicBool,
    waker: Mutex<Option<Waker>>,
}

impl Inbox {
    pub(crate) fn new() -> Self {
        Self {
            pending: AtomicBool::new(false),
            waker: Mutex::new(None),
        }
    }

    pub(crate) fn wake(&self) {
        if !self.pending.swap(true, Ordering::AcqRel) {
            let waker = self.waker.lock().unwrap_or_else(|e| e.into_inner()).clone();
            if let Some(waker) = waker {
                waker();
            }
        }
    }

    pub(crate) fn take_pending(&self) -> bool {
        self.pending.swap(false, Ordering::AcqRel)
    }

    pub(crate) fn set_waker(&self, waker: Option<Waker>) {
        *self.waker.lock().unwrap_or_else(|e| e.into_inner()) = waker;
    }
}

impl Runtime {
    /// Binds a shared signal into this runtime's currently active fiber.
    pub fn bind_shared<T: Send + Sync + 'static>(
        &self,
        shared: &SharedSignal<T>,
    ) -> BoundSignal<T> {
        let source: Arc<dyn ExternalSource> = Arc::clone(&shared.cell) as Arc<dyn ExternalSource>;
        let id = self.alloc(NodeKind::External(source), false);
        if let Some(Some(node)) = self.core.graph.borrow_mut().nodes.get_mut(id) {
            node.last_external_version = shared.version();
        }
        shared
            .cell
            .watchers
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(Arc::downgrade(&self.inbox));
        BoundSignal {
            core: std::rc::Rc::clone(&self.core),
            id,
            cell: Arc::clone(&shared.cell),
        }
    }

    /// Sets the callback called once when this runtime first becomes pending.
    pub fn set_waker(&self, waker: Option<Waker>) {
        self.inbox.set_waker(waker);
    }

    /// Applies changed shared versions and flushes subscribed effects once.
    pub fn sync_external(&self) -> bool {
        self.inbox.take_pending();
        let changed = {
            let mut graph = self.core.graph.borrow_mut();
            let mut changed = Vec::new();
            for (id, slot) in graph.nodes.iter_mut().enumerate() {
                let Some(node) = slot else { continue };
                let NodeKind::External(source) = &node.kind else {
                    continue;
                };
                let version = source.version();
                if version != node.last_external_version {
                    node.last_external_version = version;
                    changed.push(id);
                }
            }
            changed
        };
        for id in &changed {
            self.core.mark_subscribers(*id);
        }
        self.core.flush();
        !changed.is_empty()
    }
}
