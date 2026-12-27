//! `ayas.toml` parsing.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

/// Project configuration from `ayas.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Package and binary name.
    pub name: String,
    /// Directory that holds `page.rs`, `layout.rs`, ... (default `app`).
    pub app_dir: String,
    /// Theme CSS file that holds `@theme` (default `theme.css`).
    pub css: String,
    /// Dev bind host (default `127.0.0.1`).
    pub dev_host: String,
    /// Dev bind port (default `3000`).
    pub dev_port: u16,
    /// Watcher debounce window in milliseconds (default `80`).
    pub debounce_ms: u64,
}

impl Config {
    /// Loads `ayas.toml` from `root`.
    pub fn load(root: &Path) -> Result<Self> {
        let path = root.join("ayas.toml");
        let text = fs::read_to_string(&path)
            .with_context(|| format!("not an Ayas project: {} was not found", path.display()))?;
        Self::parse(&text).with_context(|| format!("invalid {}", path.display()))
    }

    /// Parses the TOML text of `ayas.toml`.
    pub fn parse(text: &str) -> Result<Self> {
        let value: toml::Value = toml::from_str(text)?;
        let name = value
            .get("name")
            .and_then(toml::Value::as_str)
            .context("ayas.toml needs a `name` string")?
            .to_owned();
        let app_dir = string_or(&value, "app_dir", "app");
        let css = string_or(&value, "css", "theme.css");
        let dev_host = string_or(&value, "dev_host", "127.0.0.1");
        let dev_port = match value.get("dev_port") {
            Some(port) => {
                let port = port.as_integer().context("dev_port must be an integer")?;
                u16::try_from(port).context("dev_port must fit in 0..=65535")?
            }
            None => 3000,
        };
        let debounce_ms = match value.get("debounce_ms") {
            Some(value) => u64::try_from(
                value
                    .as_integer()
                    .context("debounce_ms must be an integer")?,
            )
            .context("debounce_ms must not be negative")?,
            None => 80,
        };
        Ok(Self {
            name,
            app_dir,
            css,
            dev_host,
            dev_port,
            debounce_ms,
        })
    }
}

fn string_or(value: &toml::Value, key: &str, default: &str) -> String {
    value
        .get(key)
        .and_then(toml::Value::as_str)
        .unwrap_or(default)
        .to_owned()
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_manifest_with_defaults() {
        let config = Config::parse("name = \"hello\"\n").expect("config");
        assert_eq!(config.name, "hello");
        assert_eq!(config.app_dir, "app");
        assert_eq!(config.css, "theme.css");
        assert_eq!(config.dev_host, "127.0.0.1");
        assert_eq!(config.dev_port, 3000);
        assert_eq!(config.debounce_ms, 80);
    }

    #[test]
    fn reads_all_fields() {
        let config = Config::parse(
            "name = \"blog\"\napp_dir = \"pages\"\ncss = \"tokens.css\"\ndev_host = \"0.0.0.0\"\ndev_port = 4321\n",
        )
        .expect("config");
        assert_eq!(config.app_dir, "pages");
        assert_eq!(config.css, "tokens.css");
        assert_eq!(config.dev_host, "0.0.0.0");
        assert_eq!(config.dev_port, 4321);
        assert_eq!(config.debounce_ms, 80);
    }

    #[test]
    fn reads_custom_debounce_ms() {
        let config = Config::parse("name = \"x\"\ndebounce_ms = 120\n").expect("config");
        assert_eq!(config.debounce_ms, 120);
    }

    #[test]
    fn requires_a_name() {
        assert!(Config::parse("app_dir = \"app\"\n").is_err());
    }

    #[test]
    fn rejects_a_bad_port() {
        assert!(Config::parse("name = \"x\"\ndev_port = -1\n").is_err());
        assert!(Config::parse("name = \"x\"\ndev_port = 70000\n").is_err());
    }
}
