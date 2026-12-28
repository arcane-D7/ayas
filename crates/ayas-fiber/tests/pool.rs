//! Native worker pool and shared-state wakeup tests.

use ayas_fiber::{Runtime, SharedSignal, ThreadPool};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

#[test]
fn pool_runs_all_jobs_and_drop_joins_workers() {
    let (tx, rx) = mpsc::channel();
    {
        let pool = ThreadPool::new(2);
        assert_eq!(pool.len(), 2);
        for value in 0..8 {
            let tx = tx.clone();
            assert!(pool.spawn(move || {
                let _ = tx.send(value);
            }));
        }
        drop(tx);
        let mut values = rx.iter().collect::<Vec<_>>();
        values.sort_unstable();
        assert_eq!(values, (0..8).collect::<Vec<_>>());
    }
}

#[test]
fn shared_signal_wakes_owner_for_effect_flush() {
    let runtime = Runtime::new();
    let owner = thread::current().id();
    let shared = SharedSignal::new(0usize);
    let (wake_tx, wake_rx) = mpsc::channel();
    runtime.set_waker(Some(Arc::new(move || {
        let _ = wake_tx.send(());
    })));
    let bound = runtime.bind_shared(&shared);
    let runs = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let effect = runtime.effect({
        let runs = Arc::clone(&runs);
        let seen = Arc::clone(&seen);
        move || {
            assert_eq!(thread::current().id(), owner);
            seen.store(bound.get(), std::sync::atomic::Ordering::SeqCst);
            runs.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
    });
    let pool = ThreadPool::new(2);
    let update = shared.clone();
    assert!(pool.spawn(move || update.set(12)));
    assert!(wake_rx.recv_timeout(Duration::from_secs(2)).is_ok());
    assert!(runtime.sync_external());
    assert_eq!(seen.load(std::sync::atomic::Ordering::SeqCst), 12);
    assert_eq!(runs.load(std::sync::atomic::Ordering::SeqCst), 2);
    effect.dispose();
}
