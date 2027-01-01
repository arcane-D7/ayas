#![allow(dead_code)] // Objective-C selectors are invoked by UIKit at runtime.
#![allow(unsafe_code)]
//! iOS native application entry points.
mod a11y;
mod delegate;
mod host;
mod view;
use objc2::rc::Retained;
use objc2_quartz_core::CADisplayLink;
use objc2_ui_kit::UIWindow;
use std::{cell::RefCell, io::Write};

struct UiState {
    _window: Option<Retained<UIWindow>>,
    _view: Option<Retained<view::IosView>>,
    link: Option<Retained<CADisplayLink>>,
}
thread_local! {
    static HOST: RefCell<Option<host::Host>> = const { RefCell::new(None) };
    static UI: RefCell<UiState> = const { RefCell::new(UiState { _window: None, _view: None, link: None }) };
}

pub(crate) fn log_line(message: &str) {
    println!("{message}");
    let _ = std::io::stdout().flush();
}

pub(super) fn install_ui(
    window: Retained<UIWindow>,
    view: Retained<view::IosView>,
    link: Retained<CADisplayLink>,
) {
    UI.with(|state| {
        *state.borrow_mut() = UiState {
            _window: Some(window),
            _view: Some(view),
            link: Some(link),
        };
    });
}

pub(super) fn set_display_link_paused(paused: bool) {
    UI.with(|state| {
        if let Some(link) = state.borrow().link.as_ref() {
            // SAFETY: Display-link state is only accessed from UIKit's main-thread callbacks.
            unsafe {
                link.setPaused(paused);
            }
        }
    });
}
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
