//! Java main-thread reads of Android window and keyboard insets.
#![allow(unsafe_code)]

use android_activity::AndroidApp;
use jni021::objects::GlobalRef;

pub(crate) fn system_bars(
    app: &AndroidApp,
    vm_ptr: usize,
    activity: GlobalRef,
) -> Option<[i32; 4]> {
    read_insets(app, vm_ptr, activity, "systemBars")
}
pub(crate) fn ime_visible(app: &AndroidApp, vm_ptr: usize, activity: GlobalRef) -> bool {
    read_insets(app, vm_ptr, activity, "ime").is_some_and(|insets| insets[3] > 0)
}
#[allow(clippy::too_many_lines)]
fn read_insets(
    app: &AndroidApp,
    vm_ptr: usize,
    activity: GlobalRef,
    kind: &'static str,
) -> Option<[i32; 4]> {
    let (sender, receiver) = std::sync::mpsc::sync_channel(1);
    app.clone().run_on_java_main_thread(Box::new(move || {
        // SAFETY: this pointer is the process JavaVM supplied by AndroidApp.
        let result = unsafe { jni021::JavaVM::from_raw(vm_ptr as *mut jni021::sys::JavaVM) }
            .map_err(|error| error.to_string())
            .and_then(|vm| {
                vm.attach_current_thread()
                    .map_err(|error| error.to_string())
                    .and_then(|mut env| {
                        let result = (|| {
                            let window = env
                                .call_method(
                                    activity.as_obj(),
                                    "getWindow",
                                    "()Landroid/view/Window;",
                                    &[],
                                )?
                                .l()?;
                            let decor = env
                                .call_method(window, "getDecorView", "()Landroid/view/View;", &[])?
                                .l()?;
                            let root = env
                                .call_method(
                                    decor,
                                    "getRootWindowInsets",
                                    "()Landroid/view/WindowInsets;",
                                    &[],
                                )?
                                .l()?;
                            if root.is_null() {
                                return Ok(None);
                            }
                            let mask = env
                                .call_static_method(
                                    "android/view/WindowInsets$Type",
                                    kind,
                                    "()I",
                                    &[],
                                )?
                                .i()?;
                            let bars = env
                                .call_method(
                                    &root,
                                    "getInsets",
                                    "(I)Landroid/graphics/Insets;",
                                    &[mask.into()],
                                )?
                                .l()?;
                            let values = ["left", "top", "right", "bottom"].map(|name| {
                                env.get_field(&bars, name, "I")
                                    .and_then(|v| v.i())
                                    .unwrap_or(0)
                            });
                            if kind == "systemBars" && values == [0, 0, 0, 0] {
                                Ok(Some(
                                    [
                                        "getSystemWindowInsetLeft",
                                        "getSystemWindowInsetTop",
                                        "getSystemWindowInsetRight",
                                        "getSystemWindowInsetBottom",
                                    ]
                                    .map(|name| {
                                        env.call_method(&root, name, "()I", &[])
                                            .and_then(|v| v.i())
                                            .unwrap_or(0)
                                    }),
                                ))
                            } else {
                                Ok(Some(values))
                            }
                        })();
                        result.map_err(|error: jni021::errors::Error| error.to_string())
                    })
            });
        let _ = sender.send(result.ok().flatten());
    }));
    receiver
        .recv_timeout(std::time::Duration::from_millis(250))
        .ok()
        .flatten()
}
