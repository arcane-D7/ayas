# ayas-cli

The `ayas` command line (M0).

`ayas new <name> [--template hello|blog|todo]`: scaffolds a project. The todo template includes a CRUD API, cache headers, SSE, OpenAPI and a click-controlled island.
- `ayas dev [--port N] [--host H]`: compiles the project CSS from `theme.css` and the
  scanned class attributes into `.ayas/style.css`, builds the app with `cargo build`,
  runs it with `AYAS_ADDR`, and restarts it when files change. Ctrl-C stops the app.
- `ayas build [--release]`: regenerates the CSS and runs `cargo build [--release]`.

The dev loop is watcher based (polling) in M0: no HMR and no browser reload yet; once
CSS or source changes, the stylesheet is rebuilt and the app process restarts.

## Template dependencies

`ayas new` writes a path dependency to the local `ayas` facade crate next to the
installed CLI (`<cli manifest dir>/../ayas`). Set `AYAS_FACADE_PATH` to point at another
checkout. A published crate version arrives after the M0 crates are reserved on
crates.io.
