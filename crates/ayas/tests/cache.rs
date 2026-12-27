//! Integration coverage for the `#[cache]` facade macro.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::sync::atomic::{AtomicUsize, Ordering};

use ayas::{cache, revalidate_tag};

static COUNTER: AtomicUsize = AtomicUsize::new(0);
static FIXED_COUNTER: AtomicUsize = AtomicUsize::new(0);

#[cache(ttl = 60, tags = ["items-s23-test"])]
fn doubled(n: u32) -> u32 {
    COUNTER.fetch_add(1, Ordering::SeqCst);
    n * 2
}

#[cache(ttl = 60, key = "fixed-key-s23-test")]
fn fixed() -> u32 {
    FIXED_COUNTER.fetch_add(1, Ordering::SeqCst);
    7
}

#[test]
fn caches_argument_keys_and_revalidates_tags() {
    COUNTER.store(0, Ordering::SeqCst);
    revalidate_tag("items-s23-test");
    assert_eq!(doubled(3), 6);
    assert_eq!(doubled(3), 6);
    assert_eq!(COUNTER.load(Ordering::SeqCst), 1);
    assert_eq!(doubled(4), 8);
    assert_eq!(COUNTER.load(Ordering::SeqCst), 2);
    assert_eq!(revalidate_tag("items-s23-test"), 2);
    assert_eq!(doubled(3), 6);
    assert_eq!(COUNTER.load(Ordering::SeqCst), 3);
}

#[test]
fn fixed_key_caches_across_calls() {
    FIXED_COUNTER.store(0, Ordering::SeqCst);
    ayas::cache::global().remove("fixed-key-s23-test");
    assert_eq!(fixed(), 7);
    assert_eq!(fixed(), 7);
    assert_eq!(FIXED_COUNTER.load(Ordering::SeqCst), 1);
    ayas::cache::global().remove("fixed-key-s23-test");
}
