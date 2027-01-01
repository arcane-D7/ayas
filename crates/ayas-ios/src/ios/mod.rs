#![allow(dead_code)] // Objective-C selectors are invoked by UIKit at runtime.
#![allow(unsafe_code)]
//! iOS native application entry points.
mod a11y;
mod delegate;
mod host;
mod view;
use std::cell::RefCell;
thread_local! { static HOST: RefCell<Option<host::Host>> = const { RefCell::new(None) }; }
pub(super) fn with_host(action: impl FnOnce(&mut host::Host)) {
    HOST.with(|slot| {
        if let Some(host) = slot.borrow_mut().as_mut() {
            action(host);
        }
    });
}
pub(super) fn install_host(host: host::Host) {
    HOST.with(|slot| *slot.borrow_mut() = Some(host));
}
pub(super) fn host_tick() {
    with_host(host::Host::render_if_dirty);
}
pub(super) use delegate::{run_main, run_main_with_options};
