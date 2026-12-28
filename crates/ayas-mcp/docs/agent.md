# Agent and MCP

Run `ayas agent init` to install managed instructions in `AGENTS.md` and configure `.mcp.json`. Start `ayas dev` before querying project state. Run `ayas mcp` as a stdio JSON-RPC server for MCP clients.

The bridge exposes `ayas_index`, `ayas_call`, and `ayas_docs`. `ayas_index` reports dev-server state and available tools. `ayas_call` forwards one read-only tool request to the authenticated dev MCP endpoint. `ayas_docs` returns this guide or a named topic. The forwarded tools are `get_errors`, `get_compilation_issues`, `compile_route`, `get_routes`, `get_logs`, `get_project_metadata`, `get_component_catalog`, `get_design_tokens`, `get_cache_state`, and `get_request_insights`. Never reveal or copy the bearer token.
