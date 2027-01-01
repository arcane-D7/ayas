#![allow(unsafe_code)]
//! AccessKit iOS activation, update, and action queue bridge.
use accesskit::{ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, TreeUpdate};
use accesskit_ios::{QueuedEvents, SubclassingAdapter};
use std::{
    ffi::c_void,
    sync::{Arc, Mutex},
};
#[derive(Default)]
struct Shared {
    latest: Option<TreeUpdate>,
    pending: Vec<ActionRequest>,
}
#[derive(Clone, Default)]
pub(super) struct A11yBridge {
    shared: Arc<Mutex<Shared>>,
}
impl A11yBridge {
    pub(super) fn create_adapter(&self, window: *mut c_void) -> SubclassingAdapter {
        let activation = Activation {
            shared: self.shared.clone(),
        };
        let action = Actions {
            shared: self.shared.clone(),
        };
        // SAFETY: Caller passes a live UIWindow on UIKit's main thread after setting its root controller.
        unsafe { SubclassingAdapter::for_window(window, activation, action, Deactivation) }
    }
    pub(super) fn publish(
        &self,
        adapter: &SubclassingAdapter,
        update: TreeUpdate,
    ) -> Option<QueuedEvents> {
        if let Ok(mut shared) = self.shared.lock() {
            shared.latest = Some(update.clone());
        }
        adapter.update_if_active(|| update)
    }
    pub(super) fn drain(&self) -> Vec<ActionRequest> {
        self.shared.lock().map_or_else(
            |_| Vec::new(),
            |mut shared| std::mem::take(&mut shared.pending),
        )
    }
}
struct Activation {
    shared: Arc<Mutex<Shared>>,
}
impl ActivationHandler for Activation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.shared
            .lock()
            .ok()
            .and_then(|shared| shared.latest.clone())
    }
}
struct Actions {
    shared: Arc<Mutex<Shared>>,
}
impl ActionHandler for Actions {
    fn do_action(&mut self, request: ActionRequest) {
        if let Ok(mut shared) = self.shared.lock() {
            shared.pending.push(request);
        }
    }
}
struct Deactivation;
impl DeactivationHandler for Deactivation {
    fn deactivate_accessibility(&mut self) {}
}
