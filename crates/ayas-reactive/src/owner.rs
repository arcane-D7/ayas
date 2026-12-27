//! Owner scopes.

use crate::runtime::{self, ScopeId};

/// A scope that owns every signal, memo and effect created while it is current.
///
/// Create a child scope inside [`Owner::with`] and it attaches to the parent; disposing
/// the parent disposes the whole subtree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owner {
    id: ScopeId,
}

impl Owner {
    /// Creates a scope under the currently active owner (if any).
    pub fn new() -> Self {
        Self {
            id: runtime::create_scope(runtime::current_scope()),
        }
    }

    /// Runs `f` with this scope as the current owner, restoring the previous one after.
    pub fn with<R>(&self, f: impl FnOnce() -> R) -> R {
        let previous = runtime::enter_scope(Some(self.id));
        let guard = OwnerGuard { previous };
        let result = f();
        drop(guard);
        result
    }

    /// Disposes this scope, its child scopes and every node they own.
    pub fn dispose(&self) {
        runtime::dispose_scope(self.id);
    }
}

impl Default for Owner {
    fn default() -> Self {
        Self::new()
    }
}

struct OwnerGuard {
    previous: Option<ScopeId>,
}

impl Drop for OwnerGuard {
    fn drop(&mut self) {
        runtime::enter_scope(self.previous);
    }
}
