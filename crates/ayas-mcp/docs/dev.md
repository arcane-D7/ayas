# Development server

`ayas dev` watches project source and rebuilds or reloads the app when files change. Browser updates use HMR where supported. A development overlay can show build failures in the browser while the server is running.

The server records connection details in `.ayas/dev/lock`, including host, app port, HMR port, MCP port, and process id. Agent access uses `.ayas/agent/token`; treat this file as a secret. The MCP endpoint listens on loopback and requires its bearer token. Stop the dev server to remove its lock and token.
