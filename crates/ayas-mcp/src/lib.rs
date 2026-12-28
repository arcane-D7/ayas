//! Authenticated, read-only MCP support for Ayas development.
//!
//! The crate exposes a bearer-token protected HTTP router and filesystem helpers.

#![forbid(unsafe_code)]

pub mod agent;
pub mod audit;
pub mod client;
pub mod docs;
pub mod http;
pub mod provider;
pub mod stdio;
pub mod token;
