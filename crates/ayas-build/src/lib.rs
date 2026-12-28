//! Build orchestration for Ayas: app graph scanning and route code generation.

#![forbid(unsafe_code)]

pub mod cache;
mod controllers;
mod error;
mod fns;
mod islands;
mod markers;
mod middlewares;
mod routes;

pub use controllers::{ControllerFile, scan_controllers};
pub use error::BuildError;
pub use fns::{ServerFn, scan_server_fns};
pub use islands::{
    Island, IslandsOutcome, build_islands, generate_islands_source, scan_islands, scan_source,
};
pub use middlewares::{MiddlewareFile, scan_middlewares};
pub use routes::{ROUTES_FILE, generate_routes, write_routes};
