//! Cross-crate ownership compatibility checks.
use std::cell::Cell;
use std::rc::Rc;

use ayas_reactive::{effect, signal};

#[test]
fn fiber_scope_owns_reactive_signal_and_effect() {
    let fiber = ayas_fiber::thread_runtime().fiber(None);
    let calls = Rc::new(Cell::new(0));
    let source = fiber.with(|| {
        let source = signal(0);
        let count = calls.clone();
        effect(move || {
            let _ = source.get();
            count.set(count.get() + 1);
        });
        source
    });
    assert_eq!(calls.get(), 1);
    source.set(1);
    assert_eq!(calls.get(), 2);
    fiber.dispose();
    assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| source.set(2))).is_err());
    assert_eq!(calls.get(), 2);
}
