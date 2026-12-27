# ayas

Facade crate for the Ayas framework (M0). One dependency re-exports the pieces a project
uses directly:

- `Node`, `NodeData`, `Attr`, `AttrValue`, `Listener`, `Event`, `Key` (`ayas-core`)
- `rsx!` and `rsx_file!` (`ayas-macros`)
- `signal`, `Signal`, `memo`, `Memo`, `effect`, `Effect`, `Owner`, `batch`, `untrack`
  (`ayas-reactive`)
- `primitives::dialog::Dialog` and `primitives::menu::Menu` (`ayas-primitives`)
- `render`, `render_document`, `write_node` (`ayas-render-ssr`)
- `Router`, `Server`, `RequestContext`, `Body`, `ServerError`, the `http` vocabulary, and
  `openapi::{RouteDoc, document, response}` (`ayas-server`)

`ayas::prelude` re-exports the common set for application code.

## Example

```rust
use ayas::prelude::*;

let node = rsx! { <h1 class="text-2xl">"Ayas"</h1> };
assert!(ayas::render_document(&node).starts_with("<!DOCTYPE html>"));
```

`default = ["ssr"]`; the feature is presentational in M0 (the full surface is always
exported).
