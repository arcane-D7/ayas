//! Behavioral tests for the explicit fiber runtime.

use ayas_fiber::Runtime;
use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;

#[test]
fn runtimes_are_isolated_and_effects_track_reads() {
    let a = Runtime::new();
    let b = Runtime::new();
    let x = a.signal(1);
    let y = b.signal(9);
    let seen = Rc::new(Cell::new(0));
    let out = Rc::clone(&seen);
    let watch = x.clone();
    let _effect = a.effect(move || out.set(watch.get()));
    x.set(2);
    y.set(10);
    assert_eq!(seen.get(), 2);
    assert_eq!(y.get(), 10);
}

#[test]
fn memo_is_lazy_dirty_propagates_and_untrack_skips_edges() {
    let rt = Runtime::new();
    let value = rt.signal(1);
    let runs = Rc::new(Cell::new(0));
    let count = Rc::clone(&runs);
    let source = value.clone();
    let memo = rt.memo(move || {
        count.set(count.get() + 1);
        source.get() * 2
    });
    assert_eq!(runs.get(), 0);
    assert_eq!(memo.get(), 2);
    value.set(3);
    assert_eq!(runs.get(), 1);
    assert_eq!(memo.get(), 6);
    assert_eq!(runs.get(), 2);

    let seen = Rc::new(Cell::new(0));
    let out = Rc::clone(&seen);
    let tracked = value.clone();
    let untracked = rt.signal(10);
    let untracked_read = untracked.clone();
    let runtime = rt.clone();
    let _effect =
        rt.effect(move || out.set(tracked.get() + runtime.untrack(|| untracked_read.get())));
    value.set(4);
    assert_eq!(seen.get(), 14);
    untracked.set(11);
    assert_eq!(seen.get(), 14);
}

#[test]
fn batch_coalesces_effects_and_dispose_unsubscribes() {
    let rt = Runtime::new();
    let value = rt.signal(0);
    let calls = Rc::new(Cell::new(0));
    let out = Rc::clone(&calls);
    let watched = value.clone();
    let effect = rt.effect(move || {
        watched.get();
        out.set(out.get() + 1);
    });
    rt.batch(|| {
        value.set(1);
        value.set(2);
    });
    assert_eq!(calls.get(), 2);
    effect.dispose();
    value.set(3);
    assert_eq!(calls.get(), 2);
}

#[test]
fn fiber_tree_disposes_recursively_and_restores_owner_after_panic() {
    let rt = Runtime::new();
    let parent = rt.fiber(None);
    let child = rt.fiber(Some(&parent));
    let runs = Rc::new(Cell::new(0));
    let out = Rc::clone(&runs);
    let source = rt.signal(0);
    child.with(|| {
        let watched = source.clone();
        let _effect = rt.effect(move || {
            watched.get();
            out.set(out.get() + 1);
        });
    });
    assert_eq!(child.parent().map(|fiber| fiber.id()), Some(parent.id()));
    let result = catch_unwind(AssertUnwindSafe(|| child.with(|| panic!("scope panic"))));
    assert!(result.is_err());
    let sibling = rt.fiber(None);
    let state = sibling.with(|| rt.signal(5));
    assert_eq!(state.get(), 5);
    source.set(1);
    assert_eq!(runs.get(), 2);
    parent.dispose();
    parent.dispose();
    source.set(2);
    assert_eq!(runs.get(), 2);
    assert_eq!(state.get(), 5);
}

#[test]
fn panicking_memo_and_effect_leave_runtime_usable() {
    let rt = Runtime::new();
    let source = rt.signal(1);
    let input = source.clone();
    let memo = rt.memo(move || {
        if input.get() == 2 {
            panic!("memo");
        }
        input.get()
    });
    assert_eq!(memo.get(), 1);
    source.set(2);
    assert!(catch_unwind(AssertUnwindSafe(|| memo.get())).is_err());
    source.set(3);
    assert_eq!(memo.get(), 3);

    let input = source.clone();
    let fail = rt.effect(move || {
        if input.get() == 4 {
            panic!("effect");
        }
    });
    assert!(catch_unwind(AssertUnwindSafe(|| source.set(4))).is_err());
    fail.dispose();
    source.set(5);
    assert_eq!(source.get(), 5);
}
