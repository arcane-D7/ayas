# Command line

`ayas new <name> [--template hello|blog|todo]` creates a project. `ayas dev [--port N] [--host H]` starts the development server and watches source changes. `ayas build [--release] [--report json|PATH]` builds the project and may write a build report. `ayas doctor [--json] [--why CRATE]` reports project disk usage. `ayas clean [--all] [--older-than SPEC] [--cache]` removes generated files.

`ayas agent init|status|log|off` manages agent configuration and access. `ayas docs [topic]` prints this bundled guide or one topic. `ayas explain <code>` explains a known Ayas or Rust diagnostic. `ayas mcp` starts the stdio MCP bridge for an already running dev server.
