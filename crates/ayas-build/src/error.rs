//! Build errors.

use std::io;

/// Errors produced by the build crate.
#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    /// The route scanner rejected the app directory or a route conflict.
    #[error("route error: {0}")]
    Routes(#[from] ayas_router::RouteError),
    /// An API route file does not export an HTTP method function.
    #[error(
        "API route `{0}` exports no HTTP method function (expected `pub fn GET/POST/...` in M2)"
    )]
    EmptyApiRoute(String),
    /// A middleware file is inside a dynamic route directory.
    #[error(
        "middleware file `{0}` is inside a dynamic route directory; middleware prefixes must be static"
    )]
    DynamicMiddleware(String),
    /// Island scanning, wasm compilation or wasm-bindgen failure.
    #[error("islands build failed: {0}")]
    Islands(String),
    /// A page marked `STATIC` has dynamic segments (unsupported in M1 SSG).
    #[error("static page `{0}` has dynamic segments; M1 SSG only supports static paths")]
    DynamicStaticRoute(String),
    /// Two `#[server]` functions share the same lowercase id.
    #[error("duplicate server function id `{0}`")]
    DuplicateServerFn(String),
    /// Filesystem failure while reading or writing build outputs.
    #[error("io error: {0}")]
    Io(#[from] io::Error),
}
