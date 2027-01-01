#![allow(unsafe_code)]
//! UIKit view input, size, and safe-area forwarding.
use crate::{
    input::{KeyInput, TouchAction},
    safe_area::{PointInsets, safe_area_points},
};
use objc2::{
    ClassType, DeclaredClass, declare_class, msg_send_id,
    mutability::MainThreadOnly,
    rc::Retained,
    runtime::{AnyClass, NSObject, NSObjectProtocol},
};
use objc2_foundation::{CGPoint, CGRect, MainThreadMarker, NSSet};
use objc2_quartz_core::{CALayer, CAMetalLayer};
use objc2_ui_kit::{
    UIEvent, UIGestureRecognizerState, UIKeyModifierFlags, UIKeyboardHIDUsage, UIPress,
    UIPressesEvent, UIRectEdge, UIResponder, UIScreenEdgePanGestureRecognizer, UITouch,
    UITraitCollection, UITraitEnvironment, UIUserInterfaceStyle, UIView,
};
use std::ffi::c_void;
pub(crate) struct IosViewIvars;
declare_class!(
    #[derive(Debug)] pub(crate) struct IosView;
    unsafe impl ClassType for IosView { #[inherits(UIResponder, NSObject)] type Super = UIView; type Mutability = MainThreadOnly; const NAME: &'static str = "AyasIosView"; }
    impl DeclaredClass for IosView { type Ivars = IosViewIvars; }
    unsafe impl NSObjectProtocol for IosView {}
    unsafe impl IosView {
        #[method(layerClass)] fn layer_class() -> &'static AnyClass { CAMetalLayer::class() }
        #[method(layoutSubviews)]
        fn layout_subviews(&self) {
            // SAFETY: UIKit invokes layout on its main thread; layerClass creates CAMetalLayer.
            unsafe {
                let _: () = objc2::msg_send![super(self), layoutSubviews];
                let bounds = self.bounds(); let scale = self.contentScaleFactor() as f32;
                let layer: Retained<CALayer> = objc2::msg_send_id![self, layer];
                let metal = &*(Retained::as_ptr(&layer) as *const CAMetalLayer);
                metal.setDrawableSize(objc2_foundation::CGSize { width: bounds.size.width * f64::from(scale), height: bounds.size.height * f64::from(scale) });
                let safe = self.safeAreaInsets();
                super::with_host(|host| { host.resize(self as *const Self as *mut c_void, bounds.size.width as f32, bounds.size.height as f32, scale); host.update_safe_area(safe_area_points(PointInsets { top: safe.top as f32, right: safe.right as f32, bottom: safe.bottom as f32, left: safe.left as f32 })); });
            }
        }
        #[method(safeAreaInsetsDidChange)] fn safe_area_changed(&self) {
            // SAFETY: UIView superclass callback runs on UIKit's main thread.
            unsafe { let _: () = objc2::msg_send![super(self), safeAreaInsetsDidChange]; }
            self.update_safe_area();
        }
        #[method(traitCollectionDidChange:)]
        fn trait_collection_did_change(&self, _previous: Option<&UITraitCollection>) {
            // SAFETY: UIKit invokes this callback on the main thread; traitCollection is valid.
            let style = unsafe { self.traitCollection().userInterfaceStyle() };
            let theme = if style == UIUserInterfaceStyle::Dark {
                ayas_platform::ThemeMode::Dark
            } else {
                ayas_platform::ThemeMode::Light
            };
            super::with_host(|host| host.platform_theme_changed(theme));
        }
        #[method(handle_back_edge:)]
        fn handle_back_edge(&self, gesture: &UIScreenEdgePanGestureRecognizer) {
            if gesture.state() == UIGestureRecognizerState::Ended {
                super::with_host(|host| {
                    host.handle_back();
                });
            }
        }
        #[method(acceptsFirstResponder)] fn accepts_first_responder(&self) -> bool { true }
        #[method(touchesBegan:withEvent:)] fn touches_began(&self, touches: &NSSet<UITouch>, _event: Option<&UIEvent>) { self.forward_touch(touches, TouchAction::Down); }
        #[method(touchesMoved:withEvent:)] fn touches_moved(&self, touches: &NSSet<UITouch>, _event: Option<&UIEvent>) { self.forward_touch(touches, TouchAction::Move); }
        #[method(touchesEnded:withEvent:)] fn touches_ended(&self, touches: &NSSet<UITouch>, _event: Option<&UIEvent>) { self.forward_touch(touches, TouchAction::Up); }
        #[method(touchesCancelled:withEvent:)] fn touches_cancelled(&self, touches: &NSSet<UITouch>, _event: Option<&UIEvent>) { self.forward_touch(touches, TouchAction::Cancel); }
        #[method(pressesBegan:withEvent:)] fn presses_began(&self, presses: &NSSet<UIPress>, _event: Option<&UIPressesEvent>) { self.forward_key(presses, "keydown"); }
        #[method(pressesEnded:withEvent:)] fn presses_ended(&self, presses: &NSSet<UIPress>, _event: Option<&UIPressesEvent>) { self.forward_key(presses, "keyup"); }
    }
);
impl IosView {
    pub(super) fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(IosViewIvars);
        let frame = CGRect::new(CGPoint::ZERO, objc2_foundation::CGSize::ZERO);
        // SAFETY: Subclass ivars are initialized before UIView's initializer.
        let view: Retained<Self> = unsafe { msg_send_id![super(this), initWithFrame: frame] };
        // SAFETY: The view is a valid main-thread target and the selector is implemented above.
        let edge: Retained<UIScreenEdgePanGestureRecognizer> = unsafe {
            objc2::msg_send_id![
                mtm.alloc::<UIScreenEdgePanGestureRecognizer>(),
                initWithTarget: Some(&*view),
                action: Some(objc2::sel!(handle_back_edge:))
            ]
        };
        // SAFETY: Gesture recognizer configuration and view mutation occur on UIKit's main thread.
        unsafe {
            edge.setEdges(UIRectEdge::Right);
            edge.setCancelsTouchesInView(false);
        }
        view.addGestureRecognizer(&edge);
        view
    }
    fn update_safe_area(&self) {
        let safe = self.safeAreaInsets();
        super::with_host(|host| {
            host.update_safe_area(safe_area_points(PointInsets {
                top: safe.top as f32,
                right: safe.right as f32,
                bottom: safe.bottom as f32,
                left: safe.left as f32,
            }));
        });
    }
    fn forward_touch(&self, touches: &NSSet<UITouch>, action: TouchAction) {
        let Some(touch) = (unsafe { touches.anyObject() }) else {
            return;
        };
        // SAFETY: UITouch coordinates are read during a UIKit main-thread callback.
        let point = touch.locationInView(Some(self));
        if action == TouchAction::Down {
            unsafe {
                self.becomeFirstResponder();
            }
        }
        let scale = self.contentScaleFactor() as f32;
        super::with_host(|host| host.touch(action, point.x as f32, point.y as f32, scale));
    }
    fn forward_key(&self, presses: &NSSet<UIPress>, kind: &'static str) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let Some(press) = (unsafe { presses.anyObject() }) else {
            return;
        };
        let Some(key) = (unsafe { press.key(mtm) }) else {
            return;
        };
        // SAFETY: UIKey properties are valid for this callback.
        let key_code = unsafe { key.keyCode() };
        let chars = match key_code {
            UIKeyboardHIDUsage::KeyboardReturnOrEnter => "\r".to_owned(),
            UIKeyboardHIDUsage::KeyboardDeleteOrBackspace => "\u{8}".to_owned(),
            UIKeyboardHIDUsage::KeyboardDeleteForward => "delete".to_owned(),
            UIKeyboardHIDUsage::KeyboardEscape => "escape".to_owned(),
            UIKeyboardHIDUsage::KeyboardTab => "tab".to_owned(),
            UIKeyboardHIDUsage::KeyboardSpacebar => " ".to_owned(),
            UIKeyboardHIDUsage::KeyboardLeftArrow => "arrowleft".to_owned(),
            UIKeyboardHIDUsage::KeyboardRightArrow => "arrowright".to_owned(),
            UIKeyboardHIDUsage::KeyboardUpArrow => "arrowup".to_owned(),
            UIKeyboardHIDUsage::KeyboardDownArrow => "arrowdown".to_owned(),
            UIKeyboardHIDUsage::KeyboardHome => "home".to_owned(),
            UIKeyboardHIDUsage::KeyboardEnd => "end".to_owned(),
            _ => unsafe { key.characters() }.to_string(),
        };
        let flags = unsafe { key.modifierFlags() };
        let code = format!("{key_code:?}");
        super::with_host(|host| {
            host.key(KeyInput {
                kind,
                characters: chars,
                code,
                repeat: false,
                modifiers: ayas_core::Modifiers {
                    shift: flags.contains(UIKeyModifierFlags::UIKeyModifierShift),
                    ctrl: flags.contains(UIKeyModifierFlags::UIKeyModifierControl),
                    alt: flags.contains(UIKeyModifierFlags::UIKeyModifierAlternate),
                    meta: flags.contains(UIKeyModifierFlags::UIKeyModifierCommand),
                },
            })
        });
    }
}
