# ayas-macros

Procedural macros for Ayas.

- `rsx! { ... }`: JSX-like view syntax that produces a `Node` tree from `ayas-core`.
  Elements, attributes, ARIA attributes, events and text are validated against the
  `ayas-elements` schema at compile time; errors carry spans and nearest-name
  suggestions.
- `rsx_file!("path.rsx")`: reads an `.rsx` file (relative to `CARGO_MANIFEST_DIR`) and
  parses it with the same parser.

## Surface

```text
rsx! {
    <main class="mx-auto max-w-3xl p-6">
        <h1 class="text-2xl">"Ayas"</h1>
        <p>{move || format!("clicks: {}", count.get())}</p>
        <button class="btn" onclick={move |_| count.update(|n| *n += 1)}>"+"</button>
    </main>
}
```

- Elements use lowercase HTML names from the schema; components (PascalCase) are not
  supported in M0.
- Attributes: `name="literal"`, `name={expr}`, boolean `disabled`, spreads
  `{..attrs}`, repeated `class` (concatenated).
- Children: elements, string literals, `{expr}` (`impl IntoNode`), or a closure which
  becomes a `Node::dynamic` slot. A closure typed as `Fn() -> impl IntoNode` is
  re-evaluated by renderers, so signals read inside it subscribe to the slot.
- Event attributes (`onclick`, `oninput`, ...) take a closure `Fn(&Event)`.
- ARIA validation: `role` must be a known concrete role and each `aria-*` attribute
  must exist and be allowed on the explicit role (or the element's fixed implicit
  role, or only global ARIA attributes when the role is unknown). Dynamic roles skip
  the role-specific check.

## Limits (M0)

- No component tags, no `for` statement sugar (use iterator expressions with
  `Vec<Node>` / `Option<T>` via `IntoNode`).
- Dynamic `aria-*`/`role` values are not checked against the role at compile time.

## Errors

`trybuild` snapshots under `tests/ui/` pin the diagnostics. Update them with
`TRYBUILD=overwrite cargo test -p ayas-macros --test ui`.
