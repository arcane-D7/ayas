#![allow(unsafe_code)]
//! Android platform services exposed through the Activity JNI handle.

use ayas_platform::{
    Capabilities, NotifyOutcome, PermissionState, Platform, PlatformError, SafeArea, ThemeMode,
};
use std::{
    any::Any,
    sync::{Arc, RwLock},
};

trait AttachScoped {
    fn attach_current_thread_for_scope<T>(
        &self,
        callback: impl FnOnce(&mut jni021::JNIEnv<'_>) -> jni021::errors::Result<T>,
    ) -> jni021::errors::Result<T>;
}
impl AttachScoped for jni021::JavaVM {
    fn attach_current_thread_for_scope<T>(
        &self,
        callback: impl FnOnce(&mut jni021::JNIEnv<'_>) -> jni021::errors::Result<T>,
    ) -> jni021::errors::Result<T> {
        let mut guard = self.attach_current_thread()?;
        callback(&mut guard)
    }
}

/// Android native objects retained by a platform handle.
#[derive(Debug)]
pub struct AndroidHandles {
    /// Java Activity global reference.
    pub activity: jni021::objects::GlobalRef,
}
/// Cloneable Android service handle.
#[derive(Clone)]
pub struct AndroidPlatform {
    inner: Arc<Inner>,
}
struct Inner {
    vm: jni021::JavaVM,
    vm_ptr: usize,
    app: android_activity::AndroidApp,
    handles: AndroidHandles,
    scale: f32,
    safe_area: RwLock<SafeArea>,
}
impl std::fmt::Debug for AndroidPlatform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AndroidPlatform")
            .field("scale", &self.inner.scale)
            .finish()
    }
}
impl AndroidPlatform {
    /// Creates a platform handle from Android's live Activity.
    pub(crate) fn new(
        app: &android_activity::AndroidApp,
        scale: f32,
    ) -> Result<Self, PlatformError> {
        // SAFETY: AndroidApp exposes the process JavaVM pointer, valid for the Activity lifetime.
        let vm = unsafe { jni021::JavaVM::from_raw(app.vm_as_ptr() as *mut jni021::sys::JavaVM) }
            .map_err(jni_error)?;
        // SAFETY: AndroidApp documents this Activity reference as live for the host lifetime.
        let local = unsafe {
            jni021::objects::JObject::from_raw(app.activity_as_ptr() as jni021::sys::jobject)
        };
        let activity = {
            let env = vm.attach_current_thread().map_err(jni_error)?;
            env.new_global_ref(&local).map_err(jni_error)?
        };
        Ok(Self {
            inner: Arc::new(Inner {
                vm,
                vm_ptr: app.vm_as_ptr() as usize,
                app: app.clone(),
                handles: AndroidHandles { activity },
                scale: scale.max(0.01),
                safe_area: RwLock::new(SafeArea::default()),
            }),
        })
    }
    /// Stores refreshed logical-pixel system insets.
    pub(crate) fn set_safe_area(&self, area: SafeArea) {
        let mut changed = false;
        if let Ok(mut current) = self.inner.safe_area.write()
            && *current != area
        {
            *current = area;
            changed = true;
        }
        if changed || area == SafeArea::default() {
            log::info!(
                "android_platform: safe_area top={} right={} bottom={} left={}",
                area.top,
                area.right,
                area.bottom,
                area.left
            );
        }
    }
    /// Refreshes the system-bar insets and Activity content margins.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn refresh_safe_area(&self, app: &android_activity::AndroidApp) {
        let insets = self.inner.vm.attach_current_thread_for_scope(|env| {
            let window = env
                .call_method(
                    self.inner.handles.activity.as_obj(),
                    "getWindow",
                    "()Landroid/view/Window;",
                    &[],
                )?
                .l()?;
            let view = env
                .call_method(window, "getDecorView", "()Landroid/view/View;", &[])?
                .l()?;
            let root = env
                .call_method(
                    view,
                    "getRootWindowInsets",
                    "()Landroid/view/WindowInsets;",
                    &[],
                )?
                .l()?;
            if root.is_null() {
                return Ok([0, 0, 0, 0]);
            }
            let mask = env
                .call_static_method("android/view/WindowInsets$Type", "systemBars", "()I", &[])?
                .i()?;
            let bars = env
                .call_method(
                    &root,
                    "getInsets",
                    "(I)Landroid/graphics/Insets;",
                    &[mask.into()],
                )?
                .l()?;
            let get =
                |env: &mut jni021::JNIEnv<'_>, name: &str| env.get_field(&bars, name, "I")?.i();
            let values = [
                get(env, "left")?,
                get(env, "top")?,
                get(env, "right")?,
                get(env, "bottom")?,
            ];
            if values == [0, 0, 0, 0] {
                Ok([
                    env.call_method(&root, "getSystemWindowInsetLeft", "()I", &[])?
                        .i()?,
                    env.call_method(&root, "getSystemWindowInsetTop", "()I", &[])?
                        .i()?,
                    env.call_method(&root, "getSystemWindowInsetRight", "()I", &[])?
                        .i()?,
                    env.call_method(&root, "getSystemWindowInsetBottom", "()I", &[])?
                        .i()?,
                ])
            } else {
                Ok(values)
            }
        });
        let mut insets = insets.unwrap_or([0, 0, 0, 0]);
        if insets == [0, 0, 0, 0]
            && let Some(main_insets) = crate::platform_insets::system_bars(
                app,
                self.inner.vm_ptr,
                self.inner.handles.activity.clone(),
            )
        {
            insets = main_insets;
        }
        let [sw, sh] = app
            .native_window()
            .map_or([0, 0], |w| [w.width(), w.height()]);
        let rect = app.content_rect();
        let content = if rect.right > rect.left && rect.bottom > rect.top {
            [
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
            ]
        } else {
            [0, 0, sw, sh]
        };
        let area = safe_area_from_physical(insets, content, [sw, sh], self.inner.scale);
        self.set_safe_area(area);
    }
    /// Finishes the hosting Activity after an unconsumed back action.
    pub(crate) fn finish_activity(&self) {
        let vm_ptr = self.inner.vm_ptr;
        let activity = self.inner.handles.activity.clone();
        self.inner
            .app
            .clone()
            .run_on_java_main_thread(Box::new(move || {
                // SAFETY: this pointer is the process JavaVM supplied by AndroidApp.
                let vm = unsafe { jni021::JavaVM::from_raw(vm_ptr as *mut jni021::sys::JavaVM) };
                let result = vm.and_then(|vm| {
                    vm.attach_current_thread().and_then(|mut env| {
                        env.call_method(activity.as_obj(), "finish", "()V", &[])?;
                        Ok::<_, jni021::errors::Error>(())
                    })
                });
                if let Err(error) = result {
                    log::error!("android_back: finish error={error}");
                }
            }));
    }
    /// Reports whether Android currently shows the soft keyboard.
    pub(crate) fn ime_visible(&self) -> bool {
        crate::platform_insets::ime_visible(
            &self.inner.app,
            self.inner.vm_ptr,
            self.inner.handles.activity.clone(),
        )
    }
    /// Triggers the Android vibrator for the requested duration.
    pub fn vibrate(&self, ms: u32) -> Result<(), PlatformError> {
        self.inner
            .vm
            .attach_current_thread_for_scope(|env| {
                let service = env.new_string("vibrator")?;
                let svc = env
                    .call_method(
                        self.inner.handles.activity.as_obj(),
                        "getSystemService",
                        "(Ljava/lang/String;)Ljava/lang/Object;",
                        &[(&service).into()],
                    )?
                    .l()?;
                let effect = env
                    .call_static_method(
                        "android/os/VibrationEffect",
                        "createOneShot",
                        "(JI)Landroid/os/VibrationEffect;",
                        &[i64::from(ms).into(), 30i32.into()],
                    )?
                    .l()?;
                env.call_method(
                    svc,
                    "vibrate",
                    "(Landroid/os/VibrationEffect;)V",
                    &[(&effect).into()],
                )?;
                Ok::<_, jni021::errors::Error>(())
            })
            .map_err(jni_error)?;
        log::info!("android_platform: vibrate ms={ms}");
        Ok(())
    }
    /// Returns whether an Android runtime permission is currently granted.
    pub fn has_permission(&self, name: &str) -> bool {
        let result = self.inner.vm.attach_current_thread_for_scope(|env| {
            let p = env.new_string(name)?;
            env.call_method(
                self.inner.handles.activity.as_obj(),
                "checkSelfPermission",
                "(Ljava/lang/String;)I",
                &[(&p).into()],
            )?
            .i()
        });
        let granted = result.is_ok_and(|v| v == 0);
        log::info!("android_platform: permission name={name} granted={granted}");
        granted
    }
    /// Requests an Android runtime permission and returns whether posting succeeded.
    pub fn request_permission(&self, name: &str, request_code: i32) -> Result<bool, PlatformError> {
        self.inner
            .vm
            .attach_current_thread_for_scope(|env| {
                let p = env.new_string(name)?;
                let a =
                    env.new_object_array(1, "java/lang/String", jni021::objects::JObject::null())?;
                env.set_object_array_element(&a, 0, &p)?;
                env.call_method(
                    self.inner.handles.activity.as_obj(),
                    "requestPermissions",
                    "([Ljava/lang/String;I)V",
                    &[(&a).into(), request_code.into()],
                )?;
                Ok::<_, jni021::errors::Error>(())
            })
            .map_err(jni_error)?;
        Ok(true)
    }
}
impl Platform for AndroidPlatform {
    fn name(&self) -> &'static str {
        "android"
    }
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            touch: true,
            virtual_keyboard: true,
            ime: true,
            a11y: true,
            back_gesture: true,
            notifications: true,
            haptics: true,
            permissions: true,
            ..Capabilities::default()
        }
    }
    fn safe_area(&self) -> SafeArea {
        self.inner
            .safe_area
            .read()
            .map_or(SafeArea::default(), |x| *x)
    }
    fn theme(&self) -> ThemeMode {
        ThemeMode::Light
    }
    fn clipboard_set(&self, text: &str) -> Result<(), PlatformError> {
        self.inner.vm.attach_current_thread_for_scope(|env|{ let c=env.find_class("android/content/ClipData")?; let label=env.new_string("Ayas")?;let value=env.new_string(text)?;let clip=env.call_static_method(c,"newPlainText","(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",&[(&label).into(),(&value).into()])?.l()?;let service=env.new_string("clipboard")?;let manager=env.call_method(self.inner.handles.activity.as_obj(),"getSystemService","(Ljava/lang/String;)Ljava/lang/Object;",&[(&service).into()])?.l()?;env.call_method(manager,"setPrimaryClip","(Landroid/content/ClipData;)V",&[(&clip).into()])?;Ok::<_,jni021::errors::Error>(())}).map_err(jni_error)?;
        log::info!("android_platform: clipboard_set len={}", text.len());
        Ok(())
    }
    fn clipboard_get(&self) -> Result<String, PlatformError> {
        let value = self
            .inner
            .vm
            .attach_current_thread_for_scope(|env| {
                let s = env.new_string("clipboard")?;
                let m = env
                    .call_method(
                        self.inner.handles.activity.as_obj(),
                        "getSystemService",
                        "(Ljava/lang/String;)Ljava/lang/Object;",
                        &[(&s).into()],
                    )?
                    .l()?;
                let c = env
                    .call_method(m, "getPrimaryClip", "()Landroid/content/ClipData;", &[])?
                    .l()?;
                if c.is_null() {
                    return Ok(String::new());
                }
                let i = env
                    .call_method(
                        c,
                        "getItemAt",
                        "(I)Landroid/content/ClipData$Item;",
                        &[0i32.into()],
                    )?
                    .l()?;
                let t = env
                    .call_method(i, "getText", "()Ljava/lang/CharSequence;", &[])?
                    .l()?;
                if t.is_null() {
                    return Ok(String::new());
                }
                let s = env
                    .call_method(t, "toString", "()Ljava/lang/String;", &[])?
                    .l()?;
                Ok(env
                    .get_string(&jni021::objects::JString::from(s))?
                    .to_string_lossy()
                    .into_owned())
            })
            .map_err(jni_error)?;
        log::info!("android_platform: clipboard_get len={}", value.len());
        Ok(value)
    }
    fn notify(&self, title: &str, body: &str) -> Result<NotifyOutcome, PlatformError> {
        let text = format!("{title}: {body}");
        let vm_ptr = self.inner.vm_ptr;
        let activity = self.inner.handles.activity.clone();
        self.inner.app.clone().run_on_java_main_thread(Box::new(move || {
            // SAFETY: this pointer is the live process JavaVM supplied by AndroidApp.
            let vm = match unsafe { jni021::JavaVM::from_raw(vm_ptr as *mut jni021::sys::JavaVM) } {
                Ok(vm) => vm,
                Err(error) => { log::error!("android_platform: notify error={error}"); return; }
            };
            let mut env = match vm.attach_current_thread() {
                Ok(env) => env,
                Err(error) => { log::error!("android_platform: notify error={error}"); return; }
            };
            let result = (|| {
                let message = env.new_string(text)?;
                let toast = env.call_static_method("android/widget/Toast", "makeText", "(Landroid/content/Context;Ljava/lang/CharSequence;I)Landroid/widget/Toast;", &[activity.as_obj().into(), (&message).into(), 0i32.into()])?.l()?;
                env.call_method(toast, "show", "()V", &[])?;
                Ok::<_, jni021::errors::Error>(())
            })();
            if let Err(error) = result { log::error!("android_platform: notify error={error}"); }
        }));
        log::info!("android_platform: notify");
        Ok(NotifyOutcome::System)
    }
    fn vibrate(&self, ms: u32) -> Result<(), PlatformError> {
        AndroidPlatform::vibrate(self, ms)
    }
    fn has_permission(&self, name: &str) -> PermissionState {
        if AndroidPlatform::has_permission(self, name) {
            PermissionState::Granted
        } else {
            PermissionState::Denied
        }
    }
    fn request_permission(&self, name: &str) -> Result<PermissionState, PlatformError> {
        AndroidPlatform::request_permission(self, name, 0)?;
        Ok(PermissionState::NotDetermined)
    }
    fn notification_permission(&self) -> PermissionState {
        PermissionState::Granted
    }
    fn request_notification_permission(&self) -> Result<PermissionState, PlatformError> {
        Err(PlatformError::Unsupported(
            "request_notification_permission".into(),
        ))
    }
    fn open_url(&self, url: &str) -> Result<(), PlatformError> {
        validate_open_url(url)?;
        let url = url.to_owned();
        let vm_ptr = self.inner.vm_ptr;
        let activity = self.inner.handles.activity.clone();
        self.inner
            .app
            .clone()
            .run_on_java_main_thread(Box::new(move || {
                // SAFETY: this pointer is the live process JavaVM supplied by AndroidApp.
                let vm =
                    match unsafe { jni021::JavaVM::from_raw(vm_ptr as *mut jni021::sys::JavaVM) } {
                        Ok(vm) => vm,
                        Err(error) => {
                            log::error!("android_platform: open_url error={error}");
                            return;
                        }
                    };
                let result = vm.attach_current_thread().and_then(|mut env| {
                    let value = env.new_string(url.clone())?;
                    let uri = env
                        .call_static_method(
                            "android/net/Uri",
                            "parse",
                            "(Ljava/lang/String;)Landroid/net/Uri;",
                            &[(&value).into()],
                        )?
                        .l()?;
                    let action = env.new_string("android.intent.action.VIEW")?;
                    let intent = env.new_object(
                        "android/content/Intent",
                        "(Ljava/lang/String;Landroid/net/Uri;)V",
                        &[(&action).into(), (&uri).into()],
                    )?;
                    env.call_method(
                        activity.as_obj(),
                        "startActivity",
                        "(Landroid/content/Intent;)V",
                        &[(&intent).into()],
                    )?;
                    Ok::<_, jni021::errors::Error>(())
                });
                if let Err(error) = result {
                    log::error!("android_platform: open_url error={error}");
                } else {
                    log::info!("android_platform: open_url url={url}");
                }
            }));
        Ok(())
    }
    fn raw_handle(&self) -> Option<&(dyn Any + Send + Sync)> {
        Some(&self.inner.handles)
    }
}
/// Validates absolute Android URL schemes accepted by the host.
pub fn validate_open_url(url: &str) -> Result<(), PlatformError> {
    let (scheme, rest) = url
        .split_once(':')
        .ok_or_else(|| PlatformError::Other("URL must be absolute".into()))?;
    if url.trim() != url
        || url.chars().any(|c| c.is_control() || c.is_whitespace())
        || rest.is_empty()
        || !matches!(
            scheme.to_ascii_lowercase().as_str(),
            "http" | "https" | "mailto"
        )
    {
        return Err(PlatformError::Other("invalid or unsupported URL".into()));
    }
    Ok(())
}
fn jni_error(error: impl std::fmt::Display) -> PlatformError {
    PlatformError::Other(format!("android JNI: {error}"))
}
/// Converts physical insets and content-rect margins to logical safe-area values.
pub fn safe_area_from_physical(
    insets: [i32; 4],
    content: [i32; 4],
    surface: [i32; 2],
    scale: f32,
) -> SafeArea {
    let s = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let [l, t, r, b] = insets.map(|n| n.max(0));
    let [x, _, w, _] = content;
    let [sw, _sh] = surface;
    SafeArea {
        top: t as f32 / s,
        left: l.max(x.max(0)) as f32 / s,
        right: r.max(sw.saturating_sub(x.saturating_add(w)).max(0)) as f32 / s,
        bottom: b as f32 / s,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn converts_safe_area_to_logical_pixels() {
        assert_eq!(
            safe_area_from_physical([0, 48, 0, 48], [0, 48, 720, 1184], [720, 1280], 2.0),
            SafeArea {
                top: 24.0,
                right: 0.0,
                bottom: 24.0,
                left: 0.0
            }
        )
    }
    #[test]
    fn restricts_url_schemes() {
        for u in [
            "https://example.com",
            "http://example.com",
            "mailto:a@b.test",
        ] {
            assert!(validate_open_url(u).is_ok())
        }
        for u in [
            "file:///x",
            "javascript:go()",
            "https://bad host",
            "/relative",
        ] {
            assert!(validate_open_url(u).is_err())
        }
    }
}
