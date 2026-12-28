//! Project-level agent configuration and status commands.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

const BEGIN: &str = "<!-- BEGIN:ayas-agent-rules -->";
const END: &str = "<!-- END:ayas-agent-rules -->";
const RULES: &str = "Use `ayas dev` to start the development server.\nUse only read-only Ayas agent tools: get_errors, get_compilation_issues, compile_route, get_routes, get_logs, get_project_metadata, get_component_catalog, get_design_tokens, get_cache_state, and get_request_insights.\nTreat `.ayas/agent/token` as a private secret and never copy or disclose it.\nConnect using the `ayas mcp` command configured in `.mcp.json`.";

/// Installs managed agent instructions and merges the Ayas MCP server configuration.
pub fn init(root: &Path, exe: &Path) -> Result<String, String> {
    let agents_path = root.join("AGENTS.md");
    let existing_agents = read_optional(&agents_path, "AGENTS.md")?;
    let config_path = root.join(".mcp.json");
    let existing_config = read_optional(&config_path, ".mcp.json")?;
    let agents = managed_block(existing_agents.as_deref().unwrap_or_default());
    let config = merged_config(existing_config.as_deref(), exe)?;
    atomic_write(&agents_path, agents.as_bytes())
        .map_err(|err| format!("write AGENTS.md: {err}"))?;
    atomic_write(&config_path, config.as_bytes())
        .map_err(|err| format!("write .mcp.json: {err}"))?;
    Ok(
        "Ayas agent instructions and MCP server configured. Start `ayas dev`; use read-only tools."
            .into(),
    )
}

fn read_optional(path: &Path, label: &str) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(format!("read {label}: {err}")),
    }
}

fn merged_config(existing: Option<&str>, exe: &Path) -> Result<String, String> {
    let mut config = match existing {
        Some(text) => serde_json::from_str::<Value>(text)
            .map_err(|err| format!("invalid .mcp.json: {err}"))?,
        None => json!({}),
    };
    if !config.is_object() {
        return Err("invalid .mcp.json: expected an object".into());
    }
    if !config.get("mcpServers").is_some_and(Value::is_object) {
        config["mcpServers"] = json!({});
    }
    config["mcpServers"]["ayas"] = json!({"command":exe.to_string_lossy(),"args":["mcp"]});
    serde_json::to_string_pretty(&config)
        .map(|text| format!("{text}\n"))
        .map_err(|err| format!("serialize .mcp.json: {err}"))
}

static TEMP_ID: AtomicU64 = AtomicU64::new(0);

fn atomic_write(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    let temp = unique_temp_path(path);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    let result = write_temp(path, &temp, contents, &mut file);
    drop(file);
    let result = result.and_then(|()| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

fn unique_temp_path(path: &Path) -> PathBuf {
    let id = TEMP_ID.fetch_add(1, Ordering::Relaxed);
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!(".{name}.{}.{}.tmp", std::process::id(), id))
}

fn write_temp(
    path: &Path,
    temp: &Path,
    contents: &[u8],
    file: &mut fs::File,
) -> std::io::Result<()> {
    file.write_all(contents)?;
    file.sync_all()?;
    if let Ok(metadata) = fs::metadata(path) {
        fs::set_permissions(temp, metadata.permissions())?;
    }
    Ok(())
}

fn managed_block(existing: &str) -> String {
    let block = format!("{BEGIN}\n{RULES}\n{END}");
    if let (Some(start), Some(end)) = (existing.find(BEGIN), existing.find(END))
        && end >= start
    {
        return format!(
            "{}{}{}",
            &existing[..start],
            block,
            &existing[end + END.len()..]
        );
    }
    if existing.is_empty() {
        block
    } else {
        let separator = if existing.ends_with('\n') {
            "\n"
        } else {
            "\n\n"
        };
        format!("{existing}{separator}{block}")
    }
}

/// Reports dev lock, token permissions, and audit count.
pub fn status(root: &Path) -> String {
    let lock = fs::read_to_string(root.join(".ayas/dev/lock"))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok());
    let dev = lock
        .map(|value| {
            let host = value["host"].as_str().unwrap_or("unknown");
            let port = value["port"].as_u64().unwrap_or(0);
            let hmr_port = value["hmr_port"].as_u64().unwrap_or(0);
            let mcp_port = value["mcp_port"].as_u64().unwrap_or(0);
            let pid = value["pid"].as_u64().unwrap_or(0);
            format!(
                "running: host={host} port={port} hmr_port={hmr_port} mcp_port={mcp_port} pid={pid}"
            )
        })
        .unwrap_or_else(|| "not running: dev lock missing".into());
    let token_path = crate::token::token_path(root);
    let token_state = if token_path.exists() {
        token_mode(&token_path)
    } else {
        "missing".into()
    };
    format!(
        "{dev}\ntoken: {token_state}\naudit entries: {}",
        crate::audit::read_lines(root).len()
    )
}

#[cfg(unix)]
fn token_mode(path: &Path) -> String {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path)
        .map(|meta| format!("present (mode {:o})", meta.permissions().mode() & 0o777))
        .unwrap_or_else(|_| "unreadable".into())
}

#[cfg(not(unix))]
fn token_mode(_path: &Path) -> String {
    "present".into()
}

/// Returns the JSONL audit log or a no-calls message.
pub fn log(root: &Path) -> String {
    let lines = crate::audit::read_lines(root);
    if lines.is_empty() {
        "no agent tool calls recorded".into()
    } else {
        lines.join("\n")
    }
}

/// Disables agent access by removing the bearer token.
pub fn off(root: &Path) -> Result<String, String> {
    crate::token::remove_token(root).map_err(|err| format!("remove agent token: {err}"))?;
    Ok("Ayas agent access disabled; token removed.".into())
}
