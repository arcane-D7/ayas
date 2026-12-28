# ayas-fiber

`ayas-fiber` provides an explicit, single-thread `Runtime` with isolated reactive graphs,
local signals, lazy memos, effects, batching, untracked reads, and recursive fiber owner
scopes. Handles retain their runtime, so multiple runtimes can coexist without thread-local
state. Dropping a handle does not dispose its node; dispose an effect or fiber explicitly.

Local signals belong to one runtime and are accessed on its owner thread. `SharedSignal`
values are `Send + Sync` and can be changed by worker threads. A runtime waker notifies its
owner, which calls `sync_external` to apply shared changes and run effects on that thread.

`Runtime::new()` uses `ImmediateExecutor` and keeps synchronous effect updates.
`QueueExecutor` provides FIFO deferred tasks and deterministic draining for tests or an
owner event loop. Effects are coalesced per pending batch. `ThreadPool` runs independent
`Send` compute jobs on native worker threads; worker jobs must not access local runtime
state or DOM values directly. Use shared state plus the runtime waker bridge to return
updates to the owner thread. The pool API compiles for wasm32, but worker creation is
intended for native runtimes.

The `ayas-render-dom` crate supplies `WebExecutor`, which defers wasm32 runtime commits
to the browser event loop as microtasks. DOM access remains on the document's main thread.
Wasm threads are optional future work and require cross-origin isolation; they are not
required for the default web build.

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
