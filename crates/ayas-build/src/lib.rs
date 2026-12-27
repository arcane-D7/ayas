//! Build orchestration for Ayas: app graph scanning and route code generation.

#![forbid(unsafe_code)]

mod error;
mod islands;
mod routes;

pub use error::BuildError;
pub use islands::{
    Island, IslandsOutcome, build_islands, generate_islands_source, scan_islands, scan_source,
};
pub use routes::{ROUTES_FILE, generate_routes, write_routes};
