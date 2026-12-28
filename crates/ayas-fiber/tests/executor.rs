//! Deferred and immediate runtime executor behavior.

use ayas_fiber::{QueueExecutor, Runtime};
use std::cell::Cell;
use std::rc::Rc;

#[test]
fn deferred_writes_coalesce_and_effects_run_once() {
    let executor = QueueExecutor::new();
    let runtime = Runtime::with_executor(Rc::new(executor.clone()));
    let value = runtime.signal(0);
    let seen = Rc::new(Cell::new(0));
    let watch = value.clone();
    let output = Rc::clone(&seen);
    let _effect = runtime.effect(move || output.set(watch.get()));
    value.set(1);
    value.set(2);
    assert_eq!(seen.get(), 0);
    assert_eq!(executor.run_pending(), 1);
    assert_eq!(seen.get(), 2);
}

#[test]
fn multiple_effects_and_effect_writes_schedule_followup_flush() {
    let executor = QueueExecutor::new();
    let runtime = Runtime::with_executor(Rc::new(executor.clone()));
    let first = runtime.signal(0);
    let second = runtime.signal(0);
    let runs = Rc::new(Cell::new(0));
    let output = Rc::clone(&runs);
    let watch = first.clone();
    let _a = runtime.effect(move || {
        watch.get();
        output.set(output.get() + 1);
    });
    let output = Rc::clone(&runs);
    let watch = second.clone();
    let _b = runtime.effect(move || {
        watch.get();
        output.set(output.get() + 1);
    });
    first.set(1);
    second.set(1);
    assert_eq!(executor.run_pending(), 1);
    assert_eq!(runs.get(), 4);

    let source = runtime.signal(0);
    let changed = runtime.signal(0);
    let source_watch = source.clone();
    let target = changed.clone();
    let _writer = runtime.effect(move || {
        if source_watch.get() == 1 {
            target.set(7);
        }
    });
    let changed_watch = changed.clone();
    let changed_runs = Rc::clone(&runs);
    let _reader = runtime.effect(move || {
        changed_watch.get();
        changed_runs.set(changed_runs.get() + 1);
    });
    source.set(1);
    assert_eq!(executor.run_pending(), 2);
    assert_eq!(changed.get(), 7);
    assert!(executor.is_empty());
}

#[test]
fn flush_now_and_default_runtime_are_synchronous() {
    let queue = QueueExecutor::new();
    let runtime = Runtime::with_executor(Rc::new(queue.clone()));
    let value = runtime.signal(0);
    let seen = Rc::new(Cell::new(0));
    let watch = value.clone();
    let out = Rc::clone(&seen);
    let _effect = runtime.effect(move || out.set(watch.get()));
    value.set(9);
    runtime.flush_now();
    assert_eq!(seen.get(), 9);

    let immediate = Runtime::new();
    let input = immediate.signal(0);
    let output = Rc::clone(&seen);
    let watched = input.clone();
    let _effect = immediate.effect(move || output.set(watched.get()));
    input.set(3);
    assert_eq!(seen.get(), 3);
}
