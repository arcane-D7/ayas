# ayas-render-dom

DOM hydration for Ayas islands (M1).

- `dom::Dom`: minimal DOM abstraction (elements, text, attributes, children, listeners).
- `hydrate::hydrate_root`: walks the SSR DOM against the island's `Node` tree, attaches
  event listeners, binds dynamic attributes and patches `<ayas-slot data-ay="N">` nodes
  on every reactive update (the initial slot content is rebuilt once, then patched).
- wasm32 backend (`web` module): implements `Dom` with `web-sys`; exports
  `hydrate_component(root, node)` used by `#[island]` hydration entries.
- `fetch(method, path, body)` sends a browser request and returns `(status, text)`;
  `fetch_text(path, body)` is the JSON POST helper for server functions.

M1 hydration keeps the static SSR DOM and re-renders only dynamic slots; mismatch falls
back to rebuilding the parent's children. Fine-grained keyed diffing is M2+.
