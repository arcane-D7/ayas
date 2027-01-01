//! AccessKit Android tree publication and action handoff.
#![allow(unsafe_code)]

use accesskit::{ActionHandler, ActionRequest, ActivationHandler, TreeUpdate};
use accesskit_android::InjectingAdapter;
use accesskit_android::jni;
use std::sync::{Arc, Mutex};

/// Shared data exchanged with Android accessibility callbacks.
#[derive(Default)]
pub(crate) struct A11yShared {
    /// Latest complete scene tree.
    pub latest: Option<TreeUpdate>,
    /// Actions waiting for the native host loop.
    pub pending: Vec<ActionRequest>,
    /// Whether the first tree count was logged.
    pub nodes_reported: bool,
}
struct Activation(Arc<Mutex<A11yShared>>);
impl ActivationHandler for Activation {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.0.lock().ok().and_then(|state| state.latest.clone())
    }
}
struct Actions(Arc<Mutex<A11yShared>>);
impl ActionHandler for Actions {
    fn do_action(&mut self, request: ActionRequest) {
        if let Ok(mut state) = self.0.lock() {
            state.pending.push(request);
        }
    }
}

/// Installed Android accessibility adapter and shared action state.
pub(crate) struct A11yBridge {
    adapter: Option<InjectingAdapter>,
    shared: Arc<Mutex<A11yShared>>,
}
impl A11yBridge {
    /// Creates an uninstalled bridge.
    pub fn new() -> Self {
        Self {
            adapter: None,
            shared: Arc::new(Mutex::new(A11yShared::default())),
        }
    }
    /// Installs on the Android content view, falling back to the decor view.
    pub fn install(&mut self, app: &android_activity::AndroidApp, update: TreeUpdate) {
        if let Ok(mut shared) = self.shared.lock() {
            shared.latest = Some(update.clone());
        }
        if self.adapter.is_some() {
            self.publish(update);
            return;
        }
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            // SAFETY: AndroidApp exposes the process JavaVM pointer, valid while the host is alive.
            let vm = unsafe { accesskit_android::jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
            vm.attach_current_thread_for_scope(|env| {
                let ptr = app.activity_as_ptr() as accesskit_android::jni::sys::jobject;
                // SAFETY: Activity reference is owned by android-activity and valid during this call.
                let activity =
                    unsafe { env.as_cast_raw::<accesskit_android::jni::objects::JObject>(&ptr)? };
                let window = env
                    .call_method(
                        &activity,
                        jni::jni_str!("getWindow"),
                        jni::jni_sig!("()Landroid/view/Window;"),
                        &[],
                    )?
                    .l()?;
                let decor = env
                    .call_method(
                        &window,
                        jni::jni_str!("getDecorView"),
                        jni::jni_sig!("()Landroid/view/View;"),
                        &[],
                    )?
                    .l()?;
                let view = env
                    .call_method(
                        &decor,
                        jni::jni_str!("findViewById"),
                        jni::jni_sig!("(I)Landroid/view/View;"),
                        &[0x0102_0002i32.into()],
                    )?
                    .l()?;
                let host = if view.is_null() { &decor } else { &view };
                let adapter = InjectingAdapter::new(
                    env,
                    host,
                    Activation(self.shared.clone()),
                    Actions(self.shared.clone()),
                );
                Ok::<_, accesskit_android::jni::errors::Error>(adapter)
            })
        }));
        match result {
            Ok(Ok(adapter)) => {
                self.adapter = Some(adapter);
                self.publish(update);
            }
            Ok(Err(error)) => log::error!("android_a11y: error={error}"),
            Err(payload) => log::error!("android_a11y: error={}", panic_text(payload.as_ref())),
        }
    }
    /// Publishes a fresh full scene tree when the adapter is installed.
    pub fn publish(&mut self, update: TreeUpdate) {
        if let Ok(mut shared) = self.shared.lock() {
            shared.latest = Some(update.clone());
        }
        if let Ok(mut shared) = self.shared.lock()
            && !shared.nodes_reported
        {
            log::info!("android_a11y: nodes={}", update.nodes.len());
            shared.nodes_reported = true;
        }
        if let Some(adapter) = &mut self.adapter {
            adapter.update_if_active(|| update);
        }
    }
    /// Drains pending requests into the host poll loop.
    pub fn drain(&self) -> Vec<ActionRequest> {
        self.shared.lock().map_or_else(
            |_| Vec::new(),
            |mut state| std::mem::take(&mut state.pending),
        )
    }
}
fn panic_text(payload: &(dyn std::any::Any + Send)) -> &str {
    payload
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied())
        .unwrap_or("non-string panic")
}
