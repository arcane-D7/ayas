//! Authenticated, read-only MCP support for Ayas development.
//!
//! The crate exposes a bearer-token protected HTTP router and filesystem helpers.

#![forbid(unsafe_code)]

pub mod agent;
pub mod audit;
pub mod http;
pub mod provider;
pub mod token;
