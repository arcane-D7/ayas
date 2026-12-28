//! Owner-thread web scheduling adapter.

/// Browser event-loop executor that batches runtime commits by microtask.
///
/// On wasm32, tasks run on the main thread that owns the DOM. Native builds run
/// tasks immediately for tests and non-web consumers. Optional wasm threads are
/// future work and require cross-origin isolation; the default build does not.
#[derive(Clone, Copy, Debug, Default)]
pub struct WebExecutor;

impl ayas_fiber::Executor for WebExecutor {
    fn schedule(&self, task: Box<dyn FnOnce()>) {
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move { task() });
        #[cfg(not(target_arch = "wasm32"))]
        task();
    }

    fn is_immediate(&self) -> bool {
        !cfg!(target_arch = "wasm32")
    }
}
