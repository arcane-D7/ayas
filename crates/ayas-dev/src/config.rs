//! `ayas.toml` parsing.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// Disk budget thresholds in megabytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BudgetConfig {
    /// Maximum project output size, default 1536 MB.
    pub max_mb: u64,
    /// Warning threshold, default 1024 MB.
    pub warn_mb: u64,
}

impl Default for BudgetConfig {
    fn default() -> Self {
        Self {
            max_mb: 1536,
            warn_mb: 1024,
        }
    }
}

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
    /// Build output disk thresholds.
    pub budget: BudgetConfig,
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
        let app_dir = string_or(&value, "app_dir", "app")?;
        let css = string_or(&value, "css", "theme.css")?;
        let dev_host = string_or(&value, "dev_host", "127.0.0.1")?;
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
        let budget = parse_budget(value.get("budget"))?;
        Ok(Self {
            name,
            app_dir,
            css,
            dev_host,
            dev_port,
            debounce_ms,
            budget,
        })
    }
}

fn string_or(value: &toml::Value, key: &str, default: &str) -> Result<String> {
    match value.get(key) {
        None => Ok(default.to_owned()),
        Some(value) => value
            .as_str()
            .map(str::to_owned)
            .with_context(|| format!("ayas.toml: {key} must be a string")),
    }
}

fn parse_budget(value: Option<&toml::Value>) -> Result<BudgetConfig> {
    let Some(value) = value else {
        return Ok(BudgetConfig::default());
    };
    let table = value
        .as_table()
        .context("ayas.toml: budget must be a table")?;
    for key in table.keys() {
        if key != "max_mb" && key != "warn_mb" {
            anyhow::bail!("ayas.toml: unknown budget key `{key}`");
        }
    }
    let defaults = BudgetConfig::default();
    let max_mb = positive_budget_value(table.get("max_mb"), "max_mb", defaults.max_mb)?;
    let warn_mb = positive_budget_value(table.get("warn_mb"), "warn_mb", defaults.warn_mb)?;
    anyhow::ensure!(
        warn_mb <= max_mb,
        "ayas.toml: budget warn_mb ({warn_mb}) must be <= max_mb ({max_mb})"
    );
    Ok(BudgetConfig { max_mb, warn_mb })
}

fn positive_budget_value(value: Option<&toml::Value>, key: &str, default: u64) -> Result<u64> {
    let Some(value) = value else {
        return Ok(default);
    };
    let integer = value
        .as_integer()
        .with_context(|| format!("ayas.toml: budget {key} must be a positive integer"))?;
    u64::try_from(integer)
        .ok()
        .filter(|number| *number >= 1)
        .with_context(|| format!("ayas.toml: budget {key} must be a positive integer"))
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
        assert_eq!(config.budget.max_mb, 1536);
        assert_eq!(config.budget.warn_mb, 1024);
    }

    #[test]
    fn parses_custom_budget() {
        let config =
            Config::parse("name = \"x\"\n[budget]\nmax_mb = 512\nwarn_mb = 256\n").expect("config");
        assert_eq!(config.budget.max_mb, 512);
        assert_eq!(config.budget.warn_mb, 256);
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

    #[test]
    fn rejects_non_string_path_fields_with_key_names() {
        for (key, value) in [("app_dir", "7"), ("css", "false"), ("dev_host", "[]")] {
            let error = Config::parse(&format!("name = \"x\"\n{key} = {value}\n"))
                .expect_err("wrong type should fail");
            assert!(
                error
                    .to_string()
                    .contains(&format!("{key} must be a string"))
            );
        }
    }

    #[test]
    fn rejects_unknown_and_invalid_budget_values() {
        for budget in [
            "extra = 1",
            "max_mb = 0",
            "max_mb = -1",
            "max_mb = \"large\"",
            "warn_mb = 0",
            "warn_mb = -2",
            "warn_mb = \"small\"",
        ] {
            let error = Config::parse(&format!("name = \"x\"\n[budget]\n{budget}\n"))
                .expect_err("invalid budget should fail");
            assert!(error.to_string().contains("budget"), "{error}");
        }
    }

    #[test]
    fn rejects_warning_above_max_and_accepts_equal_boundary() {
        let error = Config::parse("name = \"x\"\n[budget]\nmax_mb = 8\nwarn_mb = 9\n")
            .expect_err("warn above max should fail");
        assert!(error.to_string().contains("warn_mb (9)"));
        assert!(error.to_string().contains("max_mb (8)"));
        let config = Config::parse("name = \"x\"\n[budget]\nmax_mb = 8\nwarn_mb = 8\n")
            .expect("equal values are valid");
        assert_eq!(config.budget.max_mb, config.budget.warn_mb);
    }

    #[test]
    fn ignores_unknown_top_level_keys_and_keeps_partial_budget_defaults() {
        let config = Config::parse("name = \"x\"\ncustom = 1\n[budget]\nmax_mb = 2048\n")
            .expect("unknown top-level key is ignored");
        assert_eq!(config.budget.max_mb, 2048);
        assert_eq!(config.budget.warn_mb, 1024);
    }
}
