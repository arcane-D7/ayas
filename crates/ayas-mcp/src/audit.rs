//! Append-only JSONL records for agent tool calls.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

/// Appends a minimal audit record without storing tool arguments or secrets.
pub fn append(
    root: &Path,
    tool: &str,
    args: &serde_json::Value,
    status: &str,
    duration_ms: u64,
) -> io::Result<()> {
    let path = root.join(".ayas/agent/audit.jsonl");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let hash = format!("{:x}", Sha256::digest(args.to_string().as_bytes()));
    let row = serde_json::json!({"time":time,"tool":tool,"args_hash":hash,"status":status,"duration_ms":duration_ms});
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "{row}")
}

/// Reads audit records, returning an empty list when no audit file exists.
pub fn read_lines(root: &Path) -> Vec<String> {
    fs::read_to_string(root.join(".ayas/agent/audit.jsonl"))
        .map(|text| text.lines().map(str::to_owned).collect())
        .unwrap_or_default()
}
