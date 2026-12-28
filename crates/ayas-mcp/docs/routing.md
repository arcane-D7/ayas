# Routing

Routes are discovered under `app/`. `app/page.rs` is the root page, and nested directories define nested paths, such as `app/about/page.rs` for `/about`. Dynamic segments use bracketed directory names such as `app/posts/[slug]/page.rs`.

Rendering and build output can identify routes as PPR, ISR, or STATIC when those modes apply. Static output is suitable for content that can be generated at build time. Request-dependent data requires dynamic rendering rather than an incompatible prerendered route. PPR handlers and hole closures run synchronously, with hole content evaluated eagerly before the response stream sends chunks; async hole data is deferred to M4. Use the agent `get_routes` and `compile_route` tools to inspect route discovery.
