# Cache

Ayas build artifacts use the `ayas-cache/` cache directory. Cache-aware code can use `#[cache]` to reuse results. Revalidation controls how cached data is refreshed, and page caching can reuse generated page output where the route mode permits it.

Page cache keys use the path plus the raw query string, when present, and path revalidation removes all query variants. Pages that vary by request headers or cookies must not use the page cache. TTL and tag revalidation remain available. Inspect cache usage with `ayas doctor` and the read-only MCP tool `get_cache_state`. `ayas clean --cache` removes cache data.
