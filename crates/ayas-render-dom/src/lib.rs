//! DOM hydration for Ayas islands: pure Rust engine plus a wasm32 web backend.

#![forbid(unsafe_code)]

pub mod dom;
pub mod hydrate;
#[cfg(target_arch = "wasm32")]
mod web;

pub use dom::{Dom, NodeKind};
pub use hydrate::hydrate_root;

#[cfg(target_arch = "wasm32")]
pub use web::hydrate_component;
