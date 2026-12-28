# Agent and MCP

Run `ayas agent init` to install managed instructions in `AGENTS.md` and configure `.mcp.json`. Start `ayas dev` before querying project state. Run `ayas mcp` as a stdio JSON-RPC server for MCP clients.

The bridge exposes `ayas_index`, `ayas_call`, and `ayas_docs`. `ayas_index` reports dev-server state and available tools. `ayas_call` forwards one read-only tool request to the authenticated dev MCP endpoint. `ayas_docs` returns this guide or a named topic. The `get_request_insights` tool reads the bounded, per-server development request ring. It reports request method, path without query strings, final status, duration, and timestamp. The ring is available only when the app is running with development insights enabled; it never stores headers, cookies, or bodies.

## Persisted island signals

Use `ayas::dom::persisted_signal("key", default)` inside an island function before returning its node to opt in to JSON state persistence. On wasm, values use `sessionStorage` with the prefix `ayas:state:<pathname>:<key>`, survive reloads and HMR reloads within the same tab, and are cleared when the tab closes. Native builds return a regular signal without persistence. Never store secrets. Use `ayas::dom::clear_persisted("key")` to remove a wasm value.
