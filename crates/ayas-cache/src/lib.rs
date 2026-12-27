//! Thread-safe in-memory cache with TTL expiry and tag invalidation.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

/// Whether a lookup was served from cache or computed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheStatus {
    /// A valid cached value was returned.
    Hit,
    /// No valid cached value existed and a value was computed.
    Miss,
}

struct Entry {
    value: String,
    expires: Option<Instant>,
    tags: Vec<String>,
}

struct Inner {
    entries: HashMap<String, Entry>,
    order: VecDeque<String>,
}

/// A bounded, process-local cache safe to share between threads.
pub struct Cache {
    inner: Mutex<Inner>,
    capacity: usize,
}

impl Cache {
    /// Creates a cache with capacity for 1024 entries.
    pub fn new() -> Self {
        Self::with_capacity(1024)
    }

    /// Creates a cache with the specified maximum number of entries.
    pub fn with_capacity(max_entries: usize) -> Self {
        Self {
            inner: Mutex::new(Inner {
                entries: HashMap::new(),
                order: VecDeque::new(),
            }),
            capacity: max_entries,
        }
    }

    /// Returns a cloned value, removing it if its TTL has expired.
    pub fn get(&self, key: &str) -> Option<String> {
        let mut inner = self.lock();
        let expired = inner.entries.get(key).is_some_and(|entry| {
            entry
                .expires
                .is_some_and(|expires| expires <= Instant::now())
        });
        if expired {
            remove_entry(&mut inner, key);
            return None;
        }
        inner.entries.get(key).map(|entry| entry.value.clone())
    }

    /// Inserts or replaces a value, then evicts oldest insertions over capacity.
    pub fn insert(
        &self,
        key: &str,
        value: impl Into<String>,
        ttl: Option<Duration>,
        tags: &[&str],
    ) {
        let mut inner = self.lock();
        remove_entry(&mut inner, key);
        if self.capacity == 0 {
            return;
        }
        let expires = ttl.and_then(|duration| Instant::now().checked_add(duration));
        let tags = tags.iter().map(|tag| (*tag).to_owned()).collect();
        inner.entries.insert(
            key.to_owned(),
            Entry {
                value: value.into(),
                expires,
                tags,
            },
        );
        inner.order.push_back(key.to_owned());
        while inner.entries.len() > self.capacity {
            if let Some(oldest) = inner.order.pop_front() {
                inner.entries.remove(&oldest);
            }
        }
    }

    /// Returns a cached value or computes and inserts one without holding the lock during computation.
    pub fn get_or_compute(
        &self,
        key: &str,
        ttl: Option<Duration>,
        tags: &[&str],
        compute: impl FnOnce() -> String,
    ) -> (String, CacheStatus) {
        if let Some(value) = self.get(key) {
            return (value, CacheStatus::Hit);
        }
        let value = compute();
        self.insert(key, value.clone(), ttl, tags);
        (value, CacheStatus::Miss)
    }

    /// Removes an entry by key and reports whether it existed.
    pub fn remove(&self, key: &str) -> bool {
        remove_entry(&mut self.lock(), key)
    }

    /// Removes all entries carrying `tag` and returns the number removed.
    pub fn remove_tag(&self, tag: &str) -> usize {
        let mut inner = self.lock();
        let keys = inner
            .entries
            .iter()
            .filter(|(_, entry)| entry.tags.iter().any(|item| item == tag))
            .map(|(key, _)| key.clone())
            .collect::<Vec<_>>();
        for key in &keys {
            remove_entry(&mut inner, key);
        }
        keys.len()
    }

    /// Removes all entries.
    pub fn clear(&self) {
        let mut inner = self.lock();
        inner.entries.clear();
        inner.order.clear();
    }

    /// Returns the number of currently stored entries.
    pub fn len(&self) -> usize {
        self.lock().entries.len()
    }

    /// Returns whether the cache contains no entries.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl Default for Cache {
    fn default() -> Self {
        Self::new()
    }
}

fn remove_entry(inner: &mut Inner, key: &str) -> bool {
    let removed = inner.entries.remove(key).is_some();
    if removed {
        inner.order.retain(|item| item != key);
    }
    removed
}

/// Returns the process-global cache with capacity for 1024 entries.
pub fn global() -> &'static Cache {
    static GLOBAL: OnceLock<Cache> = OnceLock::new();
    GLOBAL.get_or_init(Cache::new)
}

/// Invalidates every cache entry tagged with `tag` and returns the removal count.
pub fn revalidate_tag(tag: &str) -> usize {
    global().remove_tag(tag)
}

/// Invalidates entries tagged `path:<path>` and returns the removal count.
pub fn revalidate_path(path: &str) -> usize {
    global().remove_tag(&format!("path:{path}"))
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn supports_hit_and_miss() {
        let cache = Cache::new();
        assert_eq!(cache.get("absent"), None);
        cache.insert("key", "value", None, &[]);
        assert_eq!(cache.get("key").as_deref(), Some("value"));
    }

    #[test]
    fn expires_values() {
        let cache = Cache::new();
        cache.insert("key", "value", Some(Duration::from_millis(20)), &[]);
        std::thread::sleep(Duration::from_millis(35));
        assert_eq!(cache.get("key"), None);
    }

    #[test]
    fn removes_tagged_and_path_entries() {
        let cache = Cache::new();
        cache.insert("a", "a", None, &["items"]);
        cache.insert("b", "b", None, &["items", "other"]);
        assert_eq!(cache.remove_tag("items"), 2);
        global().insert("path:/x", "x", None, &["path:/x"]);
        assert_eq!(revalidate_path("/x"), 1);
    }

    #[test]
    fn evicts_oldest_and_clears() {
        let cache = Cache::with_capacity(2);
        for key in ["k1", "k2", "k3"] {
            cache.insert(key, key, None, &[]);
        }
        assert_eq!(cache.get("k1"), None);
        cache.clear();
        assert!(cache.is_empty());
    }
}
