# ayas-fiber

`ayas-fiber` provides an explicit, single-thread `Runtime` with isolated reactive graphs,
local signals, lazy memos, effects, batching, untracked reads, and recursive fiber owner
scopes. Handles retain their runtime, so multiple runtimes can coexist without thread-local
state. Dropping a handle does not dispose its node; dispose an effect or fiber explicitly.

This crate currently implements local state only. The next planned layer adds shared
`Send + Sync` state and owner-thread scheduling, followed by executor abstractions and a
web adapter. Those features are not part of this release.

```rust
use ayas_fiber::Runtime;

let runtime = Runtime::new();
let root = runtime.fiber(None);
root.with(|| {
    let count = runtime.signal(1);
    let doubled = runtime.memo({
        let count = count.clone();
        move || count.get() * 2
    });
    assert_eq!(doubled.get(), 2);
    count.set(3);
    assert_eq!(doubled.get(), 6);
});
root.dispose();
```
