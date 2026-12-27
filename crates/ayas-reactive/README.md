# ayas-reactive

Fine-grained reactive primitives for Ayas, with no dependencies.

- `Signal<T>`: a `Copy` handle to a mutable value. `get`, `set`, `update`, `with`.
- `Memo<T>`: a derived value that recomputes lazily when one of its dependencies changes.
- `effect`: runs now and reruns after its dependencies change.
- `Owner`: a scope that owns every signal, memo and effect created inside it and frees
  them on `dispose`.
- `batch` and `untrack` for controlling notifications and dependency tracking.

All values live in one thread-local runtime. Handles are thread-local: create, read and
dispose them on the same thread.

## Example

```rust
use ayas_reactive::{Owner, effect, memo, signal};

let owner = Owner::new();
owner.with(|| {
    let count = signal(1);
    let doubled = memo(move || count.get() * 2);
    assert_eq!(doubled.get(), 2);

    count.set(5);
    assert_eq!(doubled.get(), 10);
});
owner.dispose();
```

## Disposal

Every node belongs to the current `Owner` scope. Disposing a scope drops its signals,
memos and effects and removes their dependency edges; using a disposed handle panics.
Create one owner per request, window or component tree and dispose it when it ends.
