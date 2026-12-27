# ayas-primitives

Unstyled, signal-backed Dialog and Menu building blocks. The crate provides ARIA
roles, expanded state, data-state attributes and click behavior without imposing CSS.

```rust
use ayas_core::Node;
use ayas_primitives::dialog::Dialog;
use ayas_reactive::{Owner, signal};

let owner = Owner::new();
owner.with(|| {
    let dialog = Dialog::new(signal(false));
    let _trigger = dialog.trigger(Node::text("Open dialog"));
    let _content = dialog.content(Node::text("Dialog contents"));
});
```

The Menu keyboard handler reports common navigation keys as handled while open,
but roving focus is not connected to DOM events in M2. Applications may use
`handle_key` as a state-level placeholder until focus management is implemented.
