//! Cross-thread shared state and owner-thread synchronization tests.

use ayas_fiber::{Runtime, SharedSignal};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn shared_signal_is_send_sync_and_concurrent_updates_are_not_lost() {
    assert_send_sync::<SharedSignal<usize>>();
    let value = SharedSignal::new(0usize);
    let initial_version = value.version();
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let value = value.clone();
            thread::spawn(move || {
                for _ in 0..1000 {
                    value.update(|current| *current += 1);
                }
            })
        })
        .collect();
    for thread in threads {
        assert!(thread.join().is_ok());
    }
    assert_eq!(value.get(), 4000);
    assert_eq!(value.version(), initial_version + 4000);
}

#[test]
fn shared_writes_sync_effect_and_memo_on_owner_thread_once() {
    let runtime = Runtime::new();
    let owner = thread::current().id();
    let first = SharedSignal::new(1usize);
    let second = SharedSignal::new(2usize);
    let (wake_tx, wake_rx) = mpsc::channel();
    runtime.set_waker(Some(Arc::new(move || {
        let _ = wake_tx.send(());
    })));
    let bound_first = runtime.bind_shared(&first);
    let bound_second = runtime.bind_shared(&second);
    let sum = runtime.memo({
        let a = bound_first.clone();
        let b = bound_second.clone();
        move || a.get() + b.get()
    });
    let runs = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(AtomicUsize::new(0));
    let effect = runtime.effect({
        let sum = sum.clone();
        let runs = Arc::clone(&runs);
        let seen = Arc::clone(&seen);
        move || {
            assert_eq!(thread::current().id(), owner);
            seen.store(sum.get(), Ordering::SeqCst);
            runs.fetch_add(1, Ordering::SeqCst);
        }
    });
    assert_eq!(seen.load(Ordering::SeqCst), 3);
    let writer_a = first.clone();
    let writer_b = second.clone();
    assert!(
        thread::spawn(move || {
            writer_a.set(10);
            writer_b.set(20);
        })
        .join()
        .is_ok()
    );
    assert!(wake_rx.recv_timeout(Duration::from_secs(2)).is_ok());
    assert!(runtime.sync_external());
    assert_eq!(seen.load(Ordering::SeqCst), 30);
    assert_eq!(runs.load(Ordering::SeqCst), 2);
    assert!(!runtime.sync_external());
    effect.dispose();
}

#[test]
fn waker_coalesces_until_sync_and_shared_signal_wakes_two_runtimes() {
    let shared = SharedSignal::new(0usize);
    let calls = Arc::new(AtomicUsize::new(0));
    let first = Runtime::new();
    let second = Runtime::new();
    for runtime in [&first, &second] {
        let calls = Arc::clone(&calls);
        runtime.set_waker(Some(Arc::new(move || {
            calls.fetch_add(1, Ordering::SeqCst);
        })));
        let _bound = runtime.bind_shared(&shared);
    }
    shared.set(1);
    shared.set(2);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert!(first.sync_external());
    assert!(second.sync_external());
    shared.set(3);
    assert_eq!(calls.load(Ordering::SeqCst), 4);
}

#[test]
fn disposed_fiber_stops_effect_updates_and_polling_works_without_waker() {
    let runtime = Runtime::new();
    let shared = SharedSignal::new(4usize);
    let fiber = runtime.fiber(None);
    let runs = Arc::new(AtomicUsize::new(0));
    let bound = fiber.with(|| runtime.bind_shared(&shared));
    let effect = fiber.with(|| {
        let watched = bound.clone();
        let runs = Arc::clone(&runs);
        runtime.effect(move || {
            watched.get();
            runs.fetch_add(1, Ordering::SeqCst);
        })
    });
    shared.set(5);
    assert!(runtime.sync_external());
    assert_eq!(runs.load(Ordering::SeqCst), 2);
    fiber.dispose();
    shared.set(6);
    assert!(!runtime.sync_external());
    assert_eq!(runs.load(Ordering::SeqCst), 2);
    effect.dispose();
}
