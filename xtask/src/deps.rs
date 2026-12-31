//! `check-deps`: the crate layer law (review section 4.1 to 4.2, charter section 3).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde_json::Value;

use crate::check::Outcome;
use crate::walk::collect_files;
use crate::workspace;

/// Layer of every `ayas-*` crate. A new crate joins this table in the same PR.
pub fn layer(name: &str) -> Option<u8> {
    match name {
        "ayas-elements" | "ayas-reactive" | "ayas-core" | "ayas-platform" | "ayas-fiber" => Some(0),
        "ayas-macros" | "ayas-router" | "ayas-render-ssr" | "ayas-render-dom" | "ayas-scene"
        | "ayas-gpu" | "ayas-style" | "ayas-primitives" | "ayas-cache" | "ayas-assets"
        | "ayas-test-support" => Some(1),
        "ayas-server" | "ayas-mcp" | "ayas-build" | "ayas-dev" | "ayas-cli" | "ayas"
        | "ayas-native" => Some(2),
        "ayas-desktop" | "ayas-android" | "ayas-ios" | "ayas-edge" => Some(3),
        _ => None,
    }
}

/// Same-layer edges reviewed and allowed (charter section 3).
pub const ALLOWED_SAME_LAYER: &[(&str, &str)] = &[
    // ayas-core builds on the element schema and the reactive runtime (review 4.1).
    ("ayas-core", "ayas-elements"),
    ("ayas-core", "ayas-reactive"),
    ("ayas-reactive", "ayas-fiber"),
    // The facade re-exports the server alongside the core crates (review 4.1).
    ("ayas", "ayas-server"),
    // The L1 primitives crate intentionally includes the peer macro dependency.
    ("ayas-primitives", "ayas-macros"),
    // The DOM renderer schedules runtime effects through the fiber executor.
    ("ayas-render-dom", "ayas-fiber"),
    // Scene operations consume native style values from the style peer crate.
    ("ayas-scene", "ayas-style"),
    // The GPU renderer consumes ordered scene display lists.
    ("ayas-gpu", "ayas-scene"),
    // The CLI calls into the build crate (review 4.1: CLI depends on build).
    ("ayas-cli", "ayas-build"),
    // CLI orchestration is housed separately from argument parsing and scaffolding.
    ("ayas-cli", "ayas-dev"),
    // The dev orchestrator uses the shared build pipeline.
    ("ayas-dev", "ayas-build"),
    ("ayas-dev", "ayas-mcp"),
    ("ayas-cli", "ayas-mcp"),
];

/// Crates that L0/L1 crates must not depend on: async and HTTP live in L2.
const FORBIDDEN_LOW_LAYER: &[&str] = &[
    "tokio",
    "axum",
    "hyper",
    "tower",
    "tower-http",
    "async-std",
    "reqwest",
];

/// Package facts extracted from `cargo metadata`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub name: String,
    pub manifest_dir: PathBuf,
    pub dependencies: Vec<String>,
}

pub fn check_workspace(_root: &Path) -> Result<Outcome> {
    let meta = workspace::metadata()?;
    let packages: Vec<Package> = packages_from_metadata(&meta)
        .into_iter()
        .filter(|pkg| pkg.name.starts_with("ayas-") || pkg.name == "ayas")
        .collect();
    if packages.is_empty() {
        return Ok(Outcome::pass(vec![
            "no ayas-* crates in the workspace yet".to_owned(),
        ]));
    }
    let mut lines = check_packages(&packages);
    lines.extend(check_core_sources(&packages));
    if lines.is_empty() {
        Ok(Outcome::pass(vec![format!(
            "{} ayas-* crates respect the layer law",
            packages.len()
        )]))
    } else {
        Ok(Outcome::fail(lines))
    }
}

/// Parses packages and their direct dependency names from metadata JSON.
///
/// Dev-dependencies are skipped: the layer law governs normal and build dependencies.
pub fn packages_from_metadata(meta: &Value) -> Vec<Package> {
    let Some(items) = meta["packages"].as_array() else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|pkg| {
            let name = pkg["name"].as_str()?.to_owned();
            let manifest = pkg["manifest_path"].as_str()?;
            let manifest_dir = Path::new(manifest).parent()?.to_path_buf();
            let dependencies = pkg["dependencies"]
                .as_array()
                .map(|deps| {
                    deps.iter()
                        .filter(|dep| dep["kind"].as_str() != Some("dev"))
                        .filter_map(|dep| dep["name"].as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            Some(Package {
                name,
                manifest_dir,
                dependencies,
            })
        })
        .collect()
}

/// Layer-law violations for a package set. Pure: no filesystem access.
pub fn check_packages(packages: &[Package]) -> Vec<String> {
    let mut violations = Vec::new();
    let by_name: BTreeMap<&str, &Package> = packages
        .iter()
        .map(|pkg| (pkg.name.as_str(), pkg))
        .collect();
    for pkg in packages {
        let Some(source_layer) = layer(&pkg.name) else {
            violations.push(format!(
                "{}: no layer assigned in xtask/src/deps.rs",
                pkg.name
            ));
            continue;
        };
        for dep in &pkg.dependencies {
            if let Some(target) = by_name.get(dep.as_str()) {
                check_edge(pkg, source_layer, target, &mut violations);
            } else if source_layer <= 1 && FORBIDDEN_LOW_LAYER.contains(&dep.as_str()) {
                violations.push(format!(
                    "{} (L{source_layer}) depends on `{dep}`: async/HTTP crates are forbidden in L0/L1",
                    pkg.name
                ));
            }
        }
    }
    violations
}

fn check_edge(pkg: &Package, source_layer: u8, target: &Package, violations: &mut Vec<String>) {
    let Some(target_layer) = layer(&target.name) else {
        violations.push(format!(
            "{}: dependency `{}` has no layer assigned in xtask/src/deps.rs",
            pkg.name, target.name
        ));
        return;
    };
    if target_layer > source_layer {
        violations.push(format!(
            "{} (L{source_layer}) depends on {} (L{target_layer}): upward edge",
            pkg.name, target.name
        ));
    } else if target_layer == source_layer && !is_allowed_same_layer(&pkg.name, &target.name) {
        violations.push(format!(
            "{} (L{source_layer}) depends on {} (L{target_layer}): sideways edge not in the allowed list",
            pkg.name, target.name
        ));
    }
}

fn is_allowed_same_layer(from: &str, to: &str) -> bool {
    ALLOWED_SAME_LAYER.contains(&(from, to))
}

/// `ayas-core` must stay platform-free (no `cfg(target_os` or `cfg(windows`).
pub fn check_core_sources(packages: &[Package]) -> Vec<String> {
    let mut violations = Vec::new();
    for pkg in packages.iter().filter(|pkg| pkg.name == "ayas-core") {
        let mut files = Vec::new();
        collect_files(&pkg.manifest_dir.join("src"), &["rs"], &mut files);
        files.sort();
        for file in files {
            let Ok(text) = fs::read_to_string(&file) else {
                continue;
            };
            for (index, line) in text.lines().enumerate() {
                if line.contains("cfg(target_os") || line.contains("cfg(windows") {
                    violations.push(format!(
                        "{}:{}: platform cfg in ayas-core (`{}`)",
                        file.display(),
                        index + 1,
                        line.trim()
                    ));
                }
            }
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{TempDir, write};

    fn pkg(name: &str, deps: &[&str]) -> Package {
        Package {
            name: name.to_owned(),
            manifest_dir: PathBuf::from("/nonexistent"),
            dependencies: deps.iter().map(|dep| (*dep).to_owned()).collect(),
        }
    }

    #[test]
    fn accepts_a_lower_layer_dependency() {
        let violations = check_packages(&[pkg("ayas-router", &["ayas-core"])]);
        assert!(violations.is_empty(), "{violations:?}");
    }

    #[test]
    fn accepts_the_reviewed_same_layer_edges() {
        let violations = check_packages(&[
            pkg("ayas-core", &["ayas-elements", "ayas-reactive"]),
            pkg("ayas-elements", &[]),
            pkg("ayas-reactive", &[]),
        ]);
        assert!(violations.is_empty(), "{violations:?}");
    }

    #[test]
    fn rejects_an_upward_edge() {
        let violations = check_packages(&[
            pkg("ayas-router", &["ayas-server"]),
            pkg("ayas-server", &[]),
        ]);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].contains("upward edge"), "{violations:?}");
    }

    #[test]
    fn rejects_an_unlisted_sideways_edge() {
        let violations =
            check_packages(&[pkg("ayas-style", &["ayas-cache"]), pkg("ayas-cache", &[])]);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].contains("sideways edge"), "{violations:?}");
    }

    #[test]
    fn rejects_async_crates_in_low_layers() {
        let violations =
            check_packages(&[pkg("ayas-server", &["tokio"]), pkg("ayas-core", &["axum"])]);
        assert_eq!(violations.len(), 1, "{violations:?}");
        assert!(violations[0].contains("ayas-core"));
        assert!(violations[0].contains("forbidden"));
    }

    #[test]
    fn allows_async_crates_in_layer_two() {
        let violations = check_packages(&[pkg("ayas-server", &["tokio", "axum", "tower"])]);
        assert!(violations.is_empty(), "{violations:?}");
    }

    #[test]
    fn rejects_an_unmapped_crate() {
        let violations = check_packages(&[pkg("ayas-unknown", &[])]);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].contains("no layer assigned"));
    }

    #[test]
    fn rejects_platform_cfg_in_ayas_core() {
        let temp = TempDir::new("deps-core");
        let core_dir = temp.path.join("crates/ayas-core");
        write(
            &core_dir.join("src/lib.rs"),
            "#[cfg(target_os = \"linux\")]\nfn platform_only() {}\n",
        );
        let packages = vec![Package {
            name: "ayas-core".to_owned(),
            manifest_dir: core_dir,
            dependencies: Vec::new(),
        }];
        let violations = check_core_sources(&packages);
        assert_eq!(violations.len(), 1, "{violations:?}");
        assert!(violations[0].contains("platform cfg in ayas-core"));
    }
}
