//! Integration tests for signals, memos, effects, batches and owner scopes.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::cell::{Cell, RefCell};
use std::panic::AssertUnwindSafe;
use std::rc::Rc;

use ayas_reactive::{Owner, Signal, batch, effect, memo, signal, untrack};

#[test]
fn reads_writes_and_updates_a_signal() {
    let owner = Owner::new();
    owner.with(|| {
        let count = signal(1);
        assert_eq!(count.get(), 1);
        count.set(5);
        assert_eq!(count.get(), 5);
        count.update(|value| *value += 2);
        assert_eq!(count.get(), 7);
        assert_eq!(count.with(|value| *value * 10), 70);
    });
    owner.dispose();
}

#[test]
fn signals_are_copy() {
    fn assert_copy<T: Copy>(_: T) {}
    let owner = Owner::new();
    owner.with(|| {
        let count: Signal<i32> = signal(2);
        assert_copy(count);
        let moved = count;
        assert_eq!(count.get() + moved.get(), 4);
    });
    owner.dispose();
}

#[test]
fn memo_recomputes_lazily_when_a_dependency_changes() {
    let owner = Owner::new();
    owner.with(|| {
        let count = signal(1);
        let unrelated = signal(100);
        let computes = Rc::new(Cell::new(0));
        let counter = Rc::clone(&computes);
        let doubled = memo(move || {
            counter.set(counter.get() + 1);
            count.get() * 2
        });
        assert_eq!(computes.get(), 1);
        assert_eq!(doubled.get(), 2);
        assert_eq!(doubled.get(), 2);
        assert_eq!(computes.get(), 1);

        count.set(3);
        assert_eq!(computes.get(), 1, "memo must recompute lazily");
        assert_eq!(doubled.get(), 6);
        assert_eq!(computes.get(), 2);

        unrelated.set(7);
        assert_eq!(doubled.get(), 6);
        assert_eq!(computes.get(), 2);
    });
    owner.dispose();
}

#[test]
fn a_diamond_memo_computes_once_per_change() {
    let owner = Owner::new();
    owner.with(|| {
        let base = signal(2);
        let sums = Rc::new(Cell::new(0));
        let counter = Rc::clone(&sums);
        let sum = memo(move || {
            counter.set(counter.get() + 1);
            base.get() + 1
        });
        let doubled = memo(move || sum.get() * 2);
        assert_eq!(doubled.get(), 6);
        assert_eq!(sums.get(), 1);

        batch(|| {
            base.set(5);
            base.update(|v| *v += 1);
        });
        assert_eq!(doubled.get(), 14);
        assert_eq!(sums.get(), 2);
    });
    owner.dispose();
}

#[test]
fn effect_runs_on_create_and_reruns_on_change() {
    let owner = Owner::new();
    owner.with(|| {
        let count = signal(1);
        let log = Rc::new(RefCell::new(Vec::new()));
        let captured = Rc::clone(&log);
        let handle = effect(move || captured.borrow_mut().push(count.get()));
        assert_eq!(*log.borrow(), vec![1]);
        count.set(2);
        assert_eq!(*log.borrow(), vec![1, 2]);
        count.update(|value| *value = 10);
        assert_eq!(*log.borrow(), vec![1, 2, 10]);
        handle.dispose();
        count.set(11);
        assert_eq!(*log.borrow(), vec![1, 2, 10]);
    });
    owner.dispose();
}

#[test]
fn effect_tracks_only_the_dependencies_of_its_last_run() {
    let owner = Owner::new();
    owner.with(|| {
        let use_left = signal(true);
        let left = signal(1);
        let right = signal(10);
        let runs = Rc::new(Cell::new(0));
        let counter = Rc::clone(&runs);
        let handle = effect(move || {
            counter.set(counter.get() + 1);
            if use_left.get() {
                let _ = left.get();
            } else {
                let _ = right.get();
            }
        });
        assert_eq!(runs.get(), 1);

        right.set(11);
        assert_eq!(
            runs.get(),
            1,
            "right is not a dependency while use_left is true"
        );

        left.set(2);
        assert_eq!(runs.get(), 2);

        use_left.set(false);
        assert_eq!(runs.get(), 3);

        left.set(3);
        assert_eq!(runs.get(), 3, "left is no longer a dependency");

        right.set(12);
        assert_eq!(runs.get(), 4);
        handle.dispose();
    });
    owner.dispose();
}

#[test]
fn batch_runs_effects_once_after_all_writes() {
    let owner = Owner::new();
    owner.with(|| {
        let left = signal(1);
        let right = signal(2);
        let runs = Rc::new(Cell::new(0));
        let counter = Rc::clone(&runs);
        let handle = effect(move || {
            counter.set(counter.get() + 1);
            let _ = left.get() + right.get();
        });
        assert_eq!(runs.get(), 1);
        batch(|| {
            left.set(10);
            right.set(20);
            assert_eq!(runs.get(), 1, "effects wait for the batch to end");
        });
        assert_eq!(runs.get(), 2);
        handle.dispose();
    });
    owner.dispose();
}

#[test]
fn untrack_reads_without_subscribing() {
    let owner = Owner::new();
    owner.with(|| {
        let tracked = signal(1);
        let hidden = signal(100);
        let runs = Rc::new(Cell::new(0));
        let counter = Rc::clone(&runs);
        let handle = effect(move || {
            counter.set(counter.get() + 1);
            let _ = tracked.get();
            let _ = untrack(|| hidden.get());
        });
        assert_eq!(runs.get(), 1);
        hidden.set(101);
        assert_eq!(runs.get(), 1);
        tracked.set(2);
        assert_eq!(runs.get(), 2);
        handle.dispose();
    });
    owner.dispose();
}

#[test]
fn memo_dependencies_track_through_other_memos() {
    let owner = Owner::new();
    owner.with(|| {
        let first = signal(1);
        let second = signal(1);
        let total = memo(move || first.get() + second.get());
        let computed = Rc::new(Cell::new(0));
        let counter = Rc::clone(&computed);
        let triple = memo(move || {
            counter.set(counter.get() + 1);
            total.get() * 3
        });
        assert_eq!(triple.get(), 6);
        second.set(4);
        assert_eq!(triple.get(), 15);
        assert_eq!(computed.get(), 2);
    });
    owner.dispose();
}

#[test]
fn disposing_an_owner_frees_its_nodes() {
    let owner = Owner::new();
    let count = owner.with(|| {
        let count = signal(1);
        let runs = Rc::new(Cell::new(0));
        let captured = Rc::clone(&runs);
        let _handle = effect(move || {
            captured.set(captured.get() + 1);
            let _ = count.get();
        });
        assert_eq!(runs.get(), 1);
        count
    });
    assert_eq!(count.get(), 1);
    owner.dispose();
    let result = std::panic::catch_unwind(AssertUnwindSafe(|| count.get()));
    assert!(result.is_err(), "disposed signal must not be readable");
}

#[test]
fn disposing_a_parent_owner_disposes_child_scopes() {
    let parent = Owner::new();
    let (child_count, child_owner) = parent.with(|| {
        let child = Owner::new();
        let count = child.with(|| signal(5));
        (count, child)
    });
    assert_eq!(child_count.get(), 5);
    let unrelated = Owner::new();
    unrelated.with(|| {
        let other = signal(9);
        assert_eq!(other.get(), 9);
        parent.dispose();
        let result = std::panic::catch_unwind(AssertUnwindSafe(|| child_count.get()));
        assert!(result.is_err());
        child_owner.dispose();
        assert_eq!(other.get(), 9, "an unrelated scope stays alive");
    });
    unrelated.dispose();
}
