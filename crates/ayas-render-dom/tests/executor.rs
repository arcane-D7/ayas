//! Native behavior of the web executor adapter.

use ayas_fiber::{Executor, QueueExecutor, Runtime};
use ayas_render_dom::executor::WebExecutor;
use std::cell::Cell;
use std::rc::Rc;

#[test]
fn web_executor_runs_tasks_on_native() {
    let ran = Rc::new(Cell::new(false));
    let output = Rc::clone(&ran);
    WebExecutor.schedule(Box::new(move || output.set(true)));
    assert!(ran.get());
}

#[test]
fn web_executor_can_back_runtime_on_native() {
    let runtime = Runtime::with_executor(Rc::new(WebExecutor));
    let signal = runtime.signal(1);
    let seen = Rc::new(Cell::new(0));
    let source = signal.clone();
    let output = Rc::clone(&seen);
    let _effect = runtime.effect(move || output.set(source.get()));
    signal.set(5);
    assert_eq!(seen.get(), 5);
}

#[test]
fn deferred_runtime_coalesces_with_render_dom_dependency() {
    let executor = QueueExecutor::new();
    let runtime = Runtime::with_executor(Rc::new(executor.clone()));
    let signal = runtime.signal(0);
    let runs = Rc::new(Cell::new(0));
    let source = signal.clone();
    let output = Rc::clone(&runs);
    let _effect = runtime.effect(move || {
        source.get();
        output.set(output.get() + 1);
    });
    signal.set(1);
    signal.set(2);
    assert_eq!(runs.get(), 1);
    executor.run_pending();
    assert_eq!(runs.get(), 2);
}
