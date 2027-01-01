//! Raw Android native-window handle adapters.
#![allow(unsafe_code)]

use raw_window_handle::{AndroidDisplayHandle, DisplayHandle, HasDisplayHandle};
use std::sync::Arc;

pub(crate) struct Window(pub(crate) Arc<ndk::native_window::NativeWindow>);
impl raw_window_handle::HasWindowHandle for Window {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        self.0.window_handle()
    }
}
impl HasDisplayHandle for Window {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, raw_window_handle::HandleError> {
        let handle = AndroidDisplayHandle::new();
        // SAFETY: AndroidDisplayHandle is valid and owns no borrowed data.
        Ok(unsafe { DisplayHandle::borrow_raw(handle.into()) })
    }
}
