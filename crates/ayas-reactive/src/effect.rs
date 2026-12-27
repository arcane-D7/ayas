//! Side effects.

use std::rc::Rc;

use crate::runtime::{self, NodeId, NodeKind};

/// A handle to a reactive effect; dispose it to stop rerunning.
pub struct Effect {
    id: NodeId,
}

impl Effect {
    /// Disposes the effect and removes its subscriptions.
    pub fn dispose(self) {
        runtime::dispose_node(self.id);
    }

    /// This effect's runtime node id (used by tests and diagnostics).
    pub fn id(&self) -> usize {
        self.id
    }
}

impl std::fmt::Debug for Effect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Effect").field("id", &self.id).finish()
    }
}

/// Creates an effect in the current owner scope.
///
/// The closure runs once immediately and again after any signal or memo it read
/// changes. Reads made inside the closure become its dependencies.
pub fn effect(run: impl Fn() + 'static) -> Effect {
    let id = runtime::alloc_node(NodeKind::Effect(Rc::new(run)), false);
    runtime::run_effect(id);
    runtime::flush_pending_effects();
    Effect { id }
}
