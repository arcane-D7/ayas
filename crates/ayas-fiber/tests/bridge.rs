//! Integration coverage for the thread runtime graph bridge.
use std::cell::Cell;
use std::rc::Rc;

#[test]
fn default_thread_runtime_and_bridge_effect_are_shared() {
    let first = ayas_fiber::thread_runtime();
    let second = ayas_fiber::thread_runtime();
    let fiber_a = first.fiber(None);
    let fiber_b = second.fiber(None);
    assert_ne!(fiber_a.id(), fiber_b.id());
    let erased: Rc<dyn std::any::Any> = Rc::new(std::cell::RefCell::new(1usize));
    let id = ayas_fiber::bridge::alloc_source_any(erased);
    let calls = Rc::new(Cell::new(0));
    let counter = calls.clone();
    let effect = ayas_fiber::bridge::alloc_effect(Rc::new(move || {
        ayas_fiber::bridge::track(id);
        counter.set(counter.get() + 1);
    }));
    ayas_fiber::bridge::notify(id);
    assert_eq!(calls.get(), 2);
    ayas_fiber::bridge::dispose_node(effect);
}
