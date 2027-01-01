#![allow(unsafe_code)]
//! UIApplicationDelegate lifecycle and window bootstrap.
use super::{host, install_host, install_ui, set_display_link_paused, view::IosView, with_host};
use crate::{IosError, IosOptions, IosPlatformApp};
use objc2::{
    ClassType, DeclaredClass, declare_class,
    mutability::MainThreadOnly,
    rc::Retained,
    runtime::{NSObject, NSObjectProtocol},
};
use objc2_foundation::{MainThreadMarker, NSRunLoop, NSRunLoopCommonModes, NSString};
use objc2_quartz_core::CADisplayLink;
use objc2_ui_kit::{
    UIApplication, UIApplicationDelegate, UIApplicationMain, UIResponder, UIScreen,
    UIViewController, UIWindow,
};
use std::{ffi::c_char, ptr::NonNull};

/// Starts the iOS app loop with supplied process arguments.
pub(crate) fn run_main<A: IosPlatformApp>(
    argc: i32,
    argv: *mut *mut c_char,
    app: A,
) -> Result<(), IosError> {
    run_main_with_options(argc, argv, app, IosOptions::default())
}

/// Starts the iOS app loop with supplied process arguments and configuration.
pub(crate) fn run_main_with_options<A: IosPlatformApp>(
    argc: i32,
    argv: *mut *mut c_char,
    app: A,
    options: IosOptions,
) -> Result<(), IosError> {
    let argv = NonNull::new(argv).ok_or(IosError::Unsupported("argv"))?;
    install_host(host::Host::new(Box::new(app), options));
    let _registered_delegate = AppDelegate::class();
    let delegate_name = NSString::from_str("AyasAppDelegate");
    // SAFETY: UIKit owns its main-thread event loop and consumes process arguments.
    let _ = unsafe { UIApplicationMain(argc, argv, None, Some(&delegate_name)) };
    Ok(())
}

declare_class!(
    #[derive(Debug)] pub(super) struct AppDelegate;
    unsafe impl ClassType for AppDelegate { #[inherits(NSObject)] type Super = UIResponder; type Mutability = MainThreadOnly; const NAME: &'static str = "AyasAppDelegate"; }
    impl DeclaredClass for AppDelegate { type Ivars = (); }
    unsafe impl NSObjectProtocol for AppDelegate {}
    unsafe impl UIApplicationDelegate for AppDelegate {
        #[allow(deprecated)]
        #[method(application:didFinishLaunchingWithOptions:)]
        fn application_did_finish_launching_with_options(&self, _application: &UIApplication, _options: Option<&objc2_foundation::NSDictionary<objc2_ui_kit::UIApplicationLaunchOptionsKey, objc2::runtime::AnyObject>>) -> bool {
            let Some(mtm) = MainThreadMarker::new() else { return false.into(); };
            // SAFETY: UIScreen bounds are read on UIKit's main thread.
            let bounds = UIScreen::mainScreen(mtm).bounds();
            // SAFETY: UIWindow initializer is called on main with a valid screen CGRect.
            let window = unsafe { UIWindow::initWithFrame(mtm.alloc::<UIWindow>(), bounds) };
            // SAFETY: UIKit controller initialization is performed with a live main-thread marker.
            let controller = unsafe { UIViewController::new(mtm) };
            let view = IosView::new(mtm);
            controller.setView(Some(&*view));
            window.setRootViewController(Some(&controller));
            window.makeKeyAndVisible();
            let scale = view.contentScaleFactor() as f32;
            let insets = view.safeAreaInsets();
            let safe = crate::safe_area::safe_area_points(crate::safe_area::PointInsets {
                top: insets.top as f32,
                right: insets.right as f32,
                bottom: insets.bottom as f32,
                left: insets.left as f32,
            });
            with_host(|host| {
                host.initialize(host::InitialViewport {
                    view: Retained::as_ptr(&view) as *mut _,
                    window: Retained::as_ptr(&window) as *mut _,
                    width: bounds.size.width as f32,
                    height: bounds.size.height as f32,
                    scale,
                    safe_area: safe,
                });
            });
            let link = self.make_display_link();
            install_ui(window, view, link);
            super::log_line("ios_lifecycle: launch");
            true
        }

        #[method(applicationDidEnterBackground:)]
        fn application_did_enter_background(&self, _application: &UIApplication) {
            with_host(host::Host::pause);
            set_display_link_paused(true);
        }

        #[method(applicationWillEnterForeground:)]
        fn application_will_enter_foreground(&self, _application: &UIApplication) {
            with_host(host::Host::resume);
            set_display_link_paused(false);
        }

        #[method(applicationDidReceiveMemoryWarning:)]
        fn application_did_receive_memory_warning(&self, _application: &UIApplication) {
            super::log_line("ios_lifecycle: memory_warning");
        }

        #[method(applicationWillTerminate:)]
        fn application_will_terminate(&self, _application: &UIApplication) {
            super::log_line("ios_lifecycle: terminate");
        }
    }
    unsafe impl AppDelegate {
        #[method(tick:)]
        fn tick(&self, _link: &CADisplayLink) {
            super::host_tick();
        }
    }
);

impl AppDelegate {
    fn make_display_link(&self) -> objc2::rc::Retained<CADisplayLink> {
        // SAFETY: UIApplication retains this delegate and it implements tick:.
        let link =
            unsafe { CADisplayLink::displayLinkWithTarget_selector(self, objc2::sel!(tick:)) };
        // SAFETY: Common modes and main run loop are valid for the active UIKit application.
        unsafe {
            link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes);
        }
        link
    }
}
