# ayas-core

The `Node` IR shared by every Ayas renderer, plus the accessibility tree model.

- `Node` and `NodeData`: element, text, fragment, static subtree, dynamic slot and suspense boundary.
- `Element` builder: attributes, listeners, children and keys.
- `Attr`, `AttrValue`, `Listener`, `Event` and `Key`.
- `a11y`: `A11yNode`, `A11yState` and `build_a11y_tree`, derived from the
  `ayas-elements` schema (implicit roles, ARIA attributes).

The crate has no platform code (`cfg(target_os)` is rejected by `check-deps`) and no
async dependency; it depends only on `ayas-elements` and `ayas-reactive`.

## Example

```rust
use ayas_core::{Node, a11y};

let page = Node::element("button")
    .attr_text("aria-label", "Increment")
    .child("Clicks: 0")
    .build();
let tree = a11y::build_a11y_tree(&page).expect("button is visible");
assert_eq!(tree.role, Some("button"));
assert_eq!(tree.name.as_deref(), Some("Increment"));
```

## Accessibility tree

`build_a11y_tree` resolves the role (explicit `role` first, implicit role from the
element schema second), derives the accessible name (`aria-label`, `alt`, text
content, `title`, `placeholder`), reads the state (`disabled`, `required`, `checked`,
`expanded`, `selected`, `pressed`, `level`) and skips `aria-hidden` subtrees. Nodes
with `role="presentation"` or `role="none"` splice their children into the parent.
