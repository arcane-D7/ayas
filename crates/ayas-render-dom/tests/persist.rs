//! Tests for opt-in persisted island state.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::rc::Rc;

use ayas_reactive::Owner;
use ayas_render_dom::persist::{
    MemoryStore, StateStore, clear_persisted_with, persisted_signal_with,
};

fn owner() -> Owner {
    Owner::new()
}

#[test]
fn restores_stored_json_and_writes_signal_updates() {
    let store = Rc::new(MemoryStore::default());
    store.set("count", "7");
    let storage: Rc<dyn StateStore> = store.clone();
    let scope = owner();
    scope.with(|| {
        let count = persisted_signal_with(storage, "count", 0_i32);
        assert_eq!(count.get(), 7);
        count.set(9);
        assert_eq!(store.get("count").as_deref(), Some("9"));
    });
    scope.dispose();
}

#[test]
fn invalid_and_missing_values_use_default_and_are_written() {
    let store = Rc::new(MemoryStore::default());
    store.set("bad", "not json");
    let storage: Rc<dyn StateStore> = store.clone();
    let scope = owner();
    scope.with(|| {
        let invalid = persisted_signal_with(storage.clone(), "bad", 4_i32);
        let missing = persisted_signal_with(storage, "missing", 6_i32);
        assert_eq!(invalid.get(), 4);
        assert_eq!(missing.get(), 6);
    });
    assert_eq!(store.get("bad").as_deref(), Some("4"));
    assert_eq!(store.get("missing").as_deref(), Some("6"));
    scope.dispose();
}

#[test]
fn keys_are_independent_and_clear_removes_one_key() {
    let store = Rc::new(MemoryStore::default());
    let storage: Rc<dyn StateStore> = store.clone();
    let scope = owner();
    scope.with(|| {
        let first = persisted_signal_with(storage.clone(), "first", String::from("a"));
        let second = persisted_signal_with(storage, "second", String::from("b"));
        first.set(String::from("updated"));
        assert_eq!(second.get(), "b");
    });
    clear_persisted_with(store.clone(), "first");
    assert_eq!(store.get("first"), None);
    assert_eq!(store.get("second"), serde_json::to_string("b").ok());
    scope.dispose();
    let next_scope = owner();
    next_scope.with(|| {
        let reset = persisted_signal_with(
            store.clone() as Rc<dyn StateStore>,
            "first",
            String::from("default"),
        );
        assert_eq!(reset.get(), "default");
    });
    next_scope.dispose();
}

#[test]
fn unchanged_initial_state_does_not_rewrite_storage() {
    let store = Rc::new(MemoryStore::default());
    store.set("stable", "12");
    let initial_writes = store.write_count();
    let storage: Rc<dyn StateStore> = store.clone();
    let scope = owner();
    scope.with(|| {
        let value = persisted_signal_with(storage, "stable", 0_i32);
        assert_eq!(value.get(), 12);
    });
    assert_eq!(store.write_count(), initial_writes);
    scope.dispose();
}

#[test]
fn native_persisted_signal_is_a_plain_signal() {
    let scope = owner();
    scope.with(|| {
        let value = ayas_render_dom::persist::persisted_signal("local", 3_u32);
        assert_eq!(value.get(), 3);
        value.set(5);
        assert_eq!(value.get(), 5);
    });
    scope.dispose();
}
