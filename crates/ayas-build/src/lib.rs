//! Build orchestration for Ayas: app graph scanning and route code generation.

#![forbid(unsafe_code)]

mod error;
mod routes;

pub use error::BuildError;
pub use routes::{ROUTES_FILE, generate_routes, write_routes};
