//! Opt-in JSON persistence for island signals.
//!
//! Use [`persisted_signal`] through `ayas::persisted_signal` (or the prelude)
//! from both server and island code. It uses browser `sessionStorage` on wasm
//! and is a plain signal on native targets. Browser values survive reloads,
//! including HMR reloads, for the current page and tab only. The tab closing
//! clears them. Do not store secrets. Keys use the prefix
//! `ayas:state:<pathname>:<key>`.
//!
//! Use [`persisted_signal_with`] with a custom [`StateStore`] for tests or
//! application-controlled storage. Calls must happen inside the island's
//! current fiber so its signal and persistence effect share that lifetime.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use ayas_reactive::{effect, signal};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// Minimal string storage contract used by persisted signals.
pub trait StateStore {
    /// Returns the stored value for `key`, if present.
    fn get(&self, key: &str) -> Option<String>;

    /// Stores `value` under `key`.
    fn set(&self, key: &str, value: &str);

    /// Removes the value under `key`.
    fn remove(&self, key: &str);
}

/// In-memory storage suitable for tests and native callers.
#[derive(Default)]
pub struct MemoryStore {
    values: RefCell<HashMap<String, String>>,
    writes: RefCell<usize>,
}

impl MemoryStore {
    /// Creates an empty in-memory store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the number of calls to [`StateStore::set`].
    pub fn write_count(&self) -> usize {
        *self.writes.borrow()
    }
}

impl StateStore for MemoryStore {
    fn get(&self, key: &str) -> Option<String> {
        self.values.borrow().get(key).cloned()
    }

    fn set(&self, key: &str, value: &str) {
        self.values
            .borrow_mut()
            .insert(key.to_owned(), value.to_owned());
        *self.writes.borrow_mut() += 1;
    }

    fn remove(&self, key: &str) {
        self.values.borrow_mut().remove(key);
    }
}

/// Creates a signal backed by the supplied store in the current fiber.
///
/// Stored JSON is restored when it deserializes as `T`. Missing or invalid
/// values fall back to `default` and are immediately written. Subsequent
/// signal changes are serialized and stored by a fiber-owned effect.
pub fn persisted_signal_with<T>(
    store: Rc<dyn StateStore>,
    storage_key: &str,
    default: T,
) -> ayas_reactive::Signal<T>
where
    T: Clone + Serialize + DeserializeOwned + 'static,
{
    let (initial, serialized) = restore_value(store.as_ref(), storage_key, default);
    let value = signal(initial);
    let last = Rc::new(RefCell::new(serialized));
    let effect_store = store;
    let key = storage_key.to_owned();
    let effect_last = Rc::clone(&last);
    let _effect = effect(move || {
        let current = value.get();
        let Ok(serialized) = serde_json::to_string(&current) else {
            return;
        };
        if effect_last.borrow().as_deref() == Some(serialized.as_str()) {
            return;
        }
        effect_store.set(&key, &serialized);
        *effect_last.borrow_mut() = Some(serialized);
    });
    value
}

fn restore_value<T>(store: &dyn StateStore, key: &str, default: T) -> (T, Option<String>)
where
    T: Serialize + DeserializeOwned,
{
    let Some(stored) = store.get(key) else {
        return (default, None);
    };
    let Ok(value) = serde_json::from_str::<T>(&stored) else {
        return (default, None);
    };
    let serialized = serde_json::to_string(&value)
        .ok()
        .filter(|encoded| encoded == &stored);
    (value, serialized)
}

/// Clears a value from the supplied storage backend.
pub fn clear_persisted_with(store: Rc<dyn StateStore>, storage_key: &str) {
    store.remove(storage_key);
}

/// Creates a signal persisted in the current tab on wasm.
///
/// On native targets this returns a regular signal and does not persist data.
/// Call inside the island function before returning its node. Browser storage
/// is scoped to the current pathname, survives reloads in the tab, and is
/// cleared when the tab closes. Never store secrets.
pub fn persisted_signal<T>(storage_key: &str, default: T) -> ayas_reactive::Signal<T>
where
    T: Clone + Serialize + DeserializeOwned + 'static,
{
    #[cfg(target_arch = "wasm32")]
    {
        persisted_signal_with(Rc::new(SessionStore), storage_key, default)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = storage_key;
        signal(default)
    }
}

/// Clears a browser-persisted value; this is a no-op on native targets.
pub fn clear_persisted(storage_key: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        SessionStore.remove(&session_key(storage_key));
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = storage_key;
    }
}

#[cfg(target_arch = "wasm32")]
struct SessionStore;

#[cfg(target_arch = "wasm32")]
impl StateStore for SessionStore {
    fn get(&self, key: &str) -> Option<String> {
        let storage_key = session_key(key);
        web_sys::window()?
            .session_storage()
            .ok()
            .flatten()?
            .get_item(&storage_key)
            .ok()
            .flatten()
    }

    fn set(&self, key: &str, value: &str) {
        if let Some(storage) = browser_storage() {
            let _ = storage.set_item(&session_key(key), value);
        }
    }

    fn remove(&self, key: &str) {
        if let Some(storage) = browser_storage() {
            let _ = storage.remove_item(&session_key(key));
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn browser_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.session_storage().ok().flatten()
}

#[cfg(target_arch = "wasm32")]
fn session_key(key: &str) -> String {
    let pathname = web_sys::window()
        .and_then(|window| window.location().pathname().ok())
        .unwrap_or_default();
    format!("ayas:state:{pathname}:{key}")
}
