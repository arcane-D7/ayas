//! Provider contract for read-only Ayas agent tools.

/// Executes one registered read-only tool with JSON arguments.
pub trait AgentProvider: Send + Sync + 'static {
    /// Calls a tool, returning JSON data or a human-readable error.
    fn call(&self, tool: &str, args: &serde_json::Value) -> Result<serde_json::Value, String>;
}
