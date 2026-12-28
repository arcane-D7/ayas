//! DOM hydration for Ayas islands: pure Rust engine plus a wasm32 web backend.

#![forbid(unsafe_code)]

mod binder;
pub mod dom;
mod error;
#[cfg(target_arch = "wasm32")]
mod events;
pub mod executor;
pub mod hydrate;
pub mod persist;
#[cfg(target_arch = "wasm32")]
mod web;

pub use dom::{Dom, NodeKind};
pub use error::ServerError;
pub use hydrate::hydrate_root;
pub use persist::{clear_persisted, persisted_signal};

#[cfg(target_arch = "wasm32")]
pub use web::{fetch, fetch_text, hydrate_component, hydrate_island, spawn};
