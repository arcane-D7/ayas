# ayas-render-ssr

HTML renderer for `ayas-core` nodes, with escaping on by default.

- `render(&Node) -> String`: renders a node tree to an HTML string.
- `render_document(&Node) -> String`: same, prefixed with `<!DOCTYPE html>`.
- `write_node(&Node, &mut impl fmt::Write)`: streaming write into any `fmt::Write`
  sink (the server streams with this).
- `render_stream` and `render_shell`: render suspense fallbacks into a shell and
  resolve deferred holes; shell-only rendering never calls suspense content closures.
- `hole_swap_chunk`: emits the template-and-script chunk that replaces one shell hole.
  The chunk is exactly `<template data-ayas-ppr="ID">HTML</template><script>(function(){var t=document.currentScript&&document.currentScript.previousElementSibling;var h=document.querySelector('ayas-suspense[data-ayas-hole="ID"]');if(h&&t){h.replaceWith(t.content);}if(t){t.remove();}})()</script>`.
  The supplied HTML must already be renderer-produced content.
- `render_shell` and `render_document_shell` never evaluate suspense content closures.
  `render_stream` and `render_document_stream` resolve each outside-island hole
  after building the shell; suspense boundaries inside islands resolve in place.

## Escaping

Text escapes `&`, `<` and `>`. Attribute values also escape `"` to `&quot;` and `'`
to `&#x27;`. Dynamic attribute values are escaped the same way; a dynamic attribute
resolving to `None` is omitted and a boolean attribute renders as a bare name.

## HTML rules

- Void elements from `ayas-elements` (`br`, `img`, `input`, `hr`, ...) render without
  a closing tag and ignore children.
- Fragments concatenate children with no wrapper; static subtrees render their inner
  node; dynamic slots evaluate their closure once while writing.
- Keys are not rendered.

## Limits (M0)

- No hydration markers or slot ids yet (M1, with `ayas-render-dom`).
- No raw HTML escape hatch yet; every text and attribute is escaped.

## Example

```rust
use ayas_core::Node;
use ayas_render_ssr::render;

let node = Node::element("button")
    .attr_text("class", "btn")
    .child("Click <here>")
    .build();
assert_eq!(
    render(&node),
    "<button class=\"btn\">Click &lt;here&gt;</button>"
);
```
