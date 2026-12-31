//! Integration tests for MCP token, audit, and agent setup behavior.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use ayas_mcp::{agent, audit, token};
use serde_json::{Value, json};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "ayas-mcp-agent-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn token_roundtrip_removal_and_private_mode() {
    let root = Temp::new();
    let value = token::write_token(&root.0).unwrap();
    assert_eq!(value.len(), 64);
    assert_eq!(
        token::read_token(&root.0).unwrap().as_deref(),
        Some(value.as_str())
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(token::token_path(&root.0))
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
    token::remove_token(&root.0).unwrap();
    assert_eq!(token::read_token(&root.0).unwrap(), None);
}

#[test]
fn audit_appends_json_lines_with_hash_and_status() {
    let root = Temp::new();
    let args = json!({"route":"/private"});
    audit::append(&root.0, "get_routes", &args, "ok", 7).unwrap();
    audit::append(&root.0, "get_errors", &json!({}), "error", 3).unwrap();
    let lines = audit::read_lines(&root.0);
    assert_eq!(lines.len(), 2);
    let first: Value = serde_json::from_str(&lines[0]).unwrap();
    assert_eq!(first["tool"], "get_routes");
    assert_eq!(first["status"], "ok");
    assert_eq!(first["duration_ms"], 7);
    assert_eq!(first["args_hash"].as_str().unwrap().len(), 64);
    assert!(first["time"].is_u64());
}

#[test]
fn invalid_mcp_json_leaves_existing_agents_unchanged_and_creates_no_temp_files() {
    let root = Temp::new();
    let original = "keep exact whitespace\n";
    fs::write(root.0.join("AGENTS.md"), original).unwrap();
    fs::write(root.0.join(".mcp.json"), "not json").unwrap();
    assert!(agent::init(&root.0, PathBuf::from("ayas").as_path()).is_err());
    assert_eq!(
        fs::read(root.0.join("AGENTS.md")).unwrap(),
        original.as_bytes()
    );
    let names = fs::read_dir(&root.0)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    assert!(!names.iter().any(|name| name.ends_with(".tmp")));
    assert_eq!(names.len(), 2);
}

#[test]
fn invalid_mcp_json_without_agents_creates_neither_file() {
    let root = Temp::new();
    fs::write(root.0.join(".mcp.json"), "[]").unwrap();
    assert!(agent::init(&root.0, PathBuf::from("ayas").as_path()).is_err());
    assert!(!root.0.join("AGENTS.md").exists());
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 1);
}

#[test]
fn agent_init_writes_both_outputs_and_is_idempotent() {
    let root = Temp::new();
    fs::write(root.0.join("AGENTS.md"), "top text\n\nkeep this bottom\n").unwrap();
    fs::write(
        root.0.join(".mcp.json"),
        r#"{"mcpServers":{"other":{"command":"other","args":[]}}}"#,
    )
    .unwrap();
    let exe = PathBuf::from("/usr/bin/ayas");
    agent::init(&root.0, &exe).unwrap();
    let first_agents = fs::read(root.0.join("AGENTS.md")).unwrap();
    let first_config = fs::read(root.0.join(".mcp.json")).unwrap();
    agent::init(&root.0, &exe).unwrap();
    assert_eq!(fs::read(root.0.join("AGENTS.md")).unwrap(), first_agents);
    assert_eq!(fs::read(root.0.join(".mcp.json")).unwrap(), first_config);
    let text = String::from_utf8(first_agents).unwrap();
    assert!(text.starts_with("top text\n\n"));
    assert!(text.contains("keep this bottom\n"));
    let config: Value = serde_json::from_slice(&first_config).unwrap();
    assert_eq!(config["mcpServers"]["ayas"]["command"], "/usr/bin/ayas");
    assert_eq!(config["mcpServers"]["other"]["command"], "other");
}

#[test]
fn agent_status_log_and_off_reflect_filesystem_state() {
    let root = Temp::new();
    fs::create_dir_all(root.0.join(".ayas/dev")).unwrap();
    fs::write(
        root.0.join(".ayas/dev/lock"),
        r#"{"pid":7,"host":"127.0.0.1","port":3000,"hmr_port":4567,"mcp_port":4567}"#,
    )
    .unwrap();
    token::write_token(&root.0).unwrap();
    audit::append(&root.0, "get_routes", &json!({}), "ok", 1).unwrap();
    let status = agent::status(&root.0);
    assert!(status.contains("running: host=127.0.0.1"));
    assert!(status.contains("mcp_port=4567"));
    #[cfg(unix)]
    assert!(status.contains("mode 600"));
    #[cfg(not(unix))]
    assert!(status.contains("token: present"));
    assert!(status.contains("audit entries: 1"));
    assert!(agent::log(&root.0).contains("get_routes"));
    agent::off(&root.0).unwrap();
    assert_eq!(token::read_token(&root.0).unwrap(), None);
}
