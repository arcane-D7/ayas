//! Fiber owner scope handles.

use std::rc::Rc;

use crate::{FiberId, RuntimeCore};

/// A fiber scope that owns signals, memos, effects and child fibers.
#[derive(Clone)]
pub struct Fiber {
    pub(crate) core: Rc<RuntimeCore>,
    pub(crate) id: FiberId,
}

impl Fiber {
    /// Returns this fiber's runtime-local id.
    pub fn id(&self) -> usize {
        self.id
    }

    /// Returns the parent fiber, if any.
    pub fn parent(&self) -> Option<Self> {
        let parent = self
            .core
            .graph
            .borrow()
            .fibers
            .get(self.id)
            .and_then(Option::as_ref)
            .and_then(|fiber| fiber.parent);
        parent.map(|id| Self {
            core: Rc::clone(&self.core),
            id,
        })
    }

    /// Runs `f` with this fiber as the active owner, restoring it even after panic.
    pub fn with<R>(&self, f: impl FnOnce() -> R) -> R {
        let previous = self.core.graph.borrow_mut().current_owner.replace(self.id);
        let guard = FiberGuard {
            core: Rc::clone(&self.core),
            previous,
        };
        let result = f();
        drop(guard);
        result
    }

    /// Recursively disposes child fibers and all owned nodes. Repeated calls are safe.
    pub fn dispose(&self) {
        self.core.dispose_fiber(self.id);
    }
}

struct FiberGuard {
    core: Rc<RuntimeCore>,
    previous: Option<FiberId>,
}
impl Drop for FiberGuard {
    fn drop(&mut self) {
        self.core.graph.borrow_mut().current_owner = self.previous;
    }
}
