//! Owner scopes backed by fibers in the shared thread runtime.

/// A scope that owns signals, memos, effects and child scopes.
///
/// The compatibility handle remains `Copy`; its id names a fiber in the thread runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owner {
    id: usize,
}

impl Owner {
    /// Creates a scope under the currently active fiber, if any.
    pub fn new() -> Self {
        let parent = ayas_fiber::bridge::current_fiber();
        Self {
            id: ayas_fiber::bridge::create_fiber(parent.as_ref()).id(),
        }
    }

    /// Runs `f` with this scope as current owner, restoring the previous owner after.
    pub fn with<R>(&self, f: impl FnOnce() -> R) -> R {
        if let Some(fiber) = ayas_fiber::bridge::fiber_handle(self.id) {
            fiber.with(f)
        } else {
            f()
        }
    }

    /// Disposes this scope, child scopes and every node they own.
    pub fn dispose(&self) {
        if let Some(fiber) = ayas_fiber::bridge::fiber_handle(self.id) {
            fiber.dispose();
        }
    }
}

impl Default for Owner {
    fn default() -> Self {
        Self::new()
    }
}
