//! JSON report for `cargo xtask ci`.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde_json::{Value, json};

/// Maximum number of output lines kept per gate in the report.
pub const MAX_LINES: usize = 20;

/// One gate result: `lines` carries the tail of the output when the gate fails.
pub struct GateReport {
    pub name: &'static str,
    pub ok: bool,
    pub ms: u128,
    pub lines: Vec<String>,
}

impl GateReport {
    pub fn to_json(&self) -> Value {
        json!({
            "name": self.name,
            "ok": self.ok,
            "ms": self.ms,
            "lines": self.lines,
        })
    }
}

/// Checkpoint report written by `cargo xtask ci --report <path>`.
pub struct Report {
    pub generated_at: String,
    pub commit: String,
    pub gates: Vec<GateReport>,
}

impl Report {
    pub fn new(gates: Vec<GateReport>) -> Self {
        Self {
            generated_at: format_epoch(epoch_secs()),
            commit: git_commit(),
            gates,
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "generated_at": self.generated_at,
            "commit": self.commit,
            "gates": self.gates.iter().map(GateReport::to_json).collect::<Vec<_>>(),
        })
    }

    pub fn ok(&self) -> bool {
        self.gates.iter().all(|gate| gate.ok)
    }

    pub fn write(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
        }
        let text = serde_json::to_string_pretty(&self.to_json())?;
        fs::write(path, format!("{text}\n"))
            .with_context(|| format!("failed to write {}", path.display()))
    }
}

/// First and last [`MAX_LINES`] non-empty lines of a gate output.
pub fn tail(lines: &[String]) -> Vec<String> {
    let non_empty: Vec<String> = lines
        .iter()
        .map(|line| line.trim_end().to_owned())
        .filter(|line| !line.trim().is_empty())
        .collect();
    if non_empty.len() <= MAX_LINES {
        return non_empty;
    }

    let tail_start = non_empty.len() - (MAX_LINES - 1);
    std::iter::once(non_empty[0].clone())
        .chain(non_empty[tail_start..].iter().cloned())
        .collect()
}

fn epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Formats seconds since the Unix epoch as RFC 3339 UTC (`YYYY-MM-DDTHH:MM:SSZ`).
pub fn format_epoch(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Converts days since 1970-01-01 to (year, month, day), Hinnant algorithm.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

fn git_commit() -> String {
    Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| "unknown".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::TempDir;

    #[test]
    fn formats_the_unix_epoch() {
        assert_eq!(format_epoch(0), "1970-01-01T00:00:00Z");
    }

    #[test]
    fn formats_a_known_timestamp() {
        assert_eq!(format_epoch(1_700_000_000), "2023-11-14T22:13:20Z");
    }

    #[test]
    fn formats_a_leap_day() {
        assert_eq!(format_epoch(1_709_164_800), "2024-02-29T00:00:00Z");
    }

    #[test]
    fn keeps_first_and_last_lines_of_tail() {
        let lines: Vec<String> = (0..MAX_LINES + 5).map(|i| format!("line {i}")).collect();
        let kept = tail(&lines);
        assert_eq!(kept.len(), MAX_LINES);
        assert_eq!(kept[0], "line 0");
        assert_eq!(kept[1], "line 6");
        assert_eq!(kept[MAX_LINES - 1], format!("line {}", MAX_LINES + 4));
    }

    #[test]
    fn serializes_the_report_shape() {
        let report = Report {
            generated_at: "2026-12-27T00:00:00Z".to_owned(),
            commit: "abc123".to_owned(),
            gates: vec![GateReport {
                name: "FMT",
                ok: true,
                ms: 12,
                lines: vec![],
            }],
        };
        let json = report.to_json();
        assert_eq!(json["generated_at"], "2026-12-27T00:00:00Z");
        assert_eq!(json["commit"], "abc123");
        assert_eq!(json["gates"][0]["name"], "FMT");
        assert_eq!(json["gates"][0]["ok"], true);
        assert_eq!(json["gates"][0]["ms"], 12);
        assert_eq!(json["gates"][0]["lines"], json!([]));
        assert!(report.ok());
    }

    #[test]
    fn writes_the_report_and_creates_parent_directories() {
        let temp = TempDir::new("report");
        let path = temp.path.join("artifacts/m0/sprint-01.json");
        let report = Report {
            generated_at: "2026-12-27T00:00:00Z".to_owned(),
            commit: "abc123".to_owned(),
            gates: vec![GateReport {
                name: "SIZE",
                ok: false,
                ms: 5,
                lines: vec!["a file is too long".to_owned()],
            }],
        };
        report.write(&path).expect("write report");
        assert!(!report.ok());
        let parsed: Value =
            serde_json::from_str(&fs::read_to_string(path).expect("read report")).expect("json");
        assert_eq!(parsed["gates"][0]["lines"][0], "a file is too long");
    }
}
