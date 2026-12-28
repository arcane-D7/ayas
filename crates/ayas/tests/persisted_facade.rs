//! Compile and behavior checks for the facade persistence API.

use ayas::{clear_persisted, persisted_signal};

#[test]
fn ssr_persisted_facade_is_a_working_signal() {
    let value = persisted_signal("k", String::from("initial"));
    assert_eq!(value.get(), "initial");
    value.set(String::from("updated"));
    assert_eq!(value.get(), "updated");
    clear_persisted("k");
}

#[test]
fn prelude_exposes_persisted_facade_for_unconditional_island_calls() {
    use ayas::prelude::{clear_persisted, persisted_signal};

    let draft = persisted_signal("draft", String::new());
    draft.set(String::from("saved"));
    assert_eq!(draft.get(), "saved");
    clear_persisted("draft");
}
