//! File-based routing for Ayas.
//!
//! ```
//! use ayas_router::build_routes;
//!
//! let table = build_routes(&[
//!     "page.rs".to_owned(),
//!     "blog/[slug]/page.rs".to_owned(),
//!     "docs/[...path]/page.rs".to_owned(),
//! ])
//! .expect("valid fixture");
//!
//! let hit = table.match_path("/blog/hello").expect("dynamic route");
//! assert_eq!(hit.param("slug"), Some("hello"));
//! ```

#![forbid(unsafe_code)]

mod error;
mod pattern;
mod route;

pub use error::RouteError;
pub use pattern::{Segment, percent_decode, percent_encode};
pub use route::{Match, Route, RouteKind, RoutePattern, RouteTable, build_routes, scan_dir};
