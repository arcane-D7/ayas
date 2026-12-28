//! Development-time project preparation, builds and process orchestration.
//!
//! ```no_run
//! use ayas_dev::config::Config;
//! use std::path::Path;
//! let config = Config::load(Path::new("."))?;
//! # Ok::<(), anyhow::Error>(())
//! ```

pub mod agent_provider;
pub mod assets;
pub mod build;
pub mod clean;
pub mod config;
pub mod css;
pub mod dev;
pub mod diagnostics;
pub mod doctor;
pub mod generate;
pub mod hmr;
pub mod overlay;
pub mod owner;
pub mod paths;
pub mod watcher;
