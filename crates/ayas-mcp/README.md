# ayas-mcp

Authenticated, read-only MCP tools for an Ayas development server. The server mounts at `/__ayas/mcp` and reads its bearer secret from `.ayas/agent/token` on every request.

The library exposes `http::router`, an `AgentProvider` trait, token lifecycle helpers, and JSONL audit helpers. The token is private to the project and should not be shared.

```rust
use ayas_mcp::http;
use std::sync::Arc;
// Mount `http::router(provider, project_root)` on a loopback Axum server.
let _router = http::router(Arc::new(MyProvider), std::path::PathBuf::from("."));
# struct MyProvider;
# impl ayas_mcp::provider::AgentProvider for MyProvider {
#   fn call(&self, _: &str, _: &serde_json::Value) -> Result<serde_json::Value, String> { Ok(serde_json::json!({})) }
# }
```
