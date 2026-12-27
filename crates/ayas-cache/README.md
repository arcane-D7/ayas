# ayas-cache

A bounded, process-local cache with optional TTL expiry and tag invalidation.

```rust
use ayas_cache::{Cache, CacheStatus};
use std::time::Duration;

let cache = Cache::new();
let (value, status) = cache.get_or_compute("answer", Some(Duration::from_secs(30)), &["answers"], || "42".to_owned());
assert_eq!(value, "42");
assert_eq!(status, CacheStatus::Miss);
cache.remove_tag("answers");
```

The global cache has 1024 entries. `revalidate_tag` and `revalidate_path` remove matching entries and return the number removed.
