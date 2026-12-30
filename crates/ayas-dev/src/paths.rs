//! Paths shared by the CLI commands.

use std::path::{Path, PathBuf};

/// Absolute path of the `ayas` facade crate used by new projects.
pub fn facade_path() -> PathBuf {
    if let Ok(explicit) = std::env::var("AYAS_FACADE_PATH") {
        return PathBuf::from(explicit);
    }
    let local = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ayas");
    local
        .canonicalize()
        .map(|canonical| PathBuf::from(strip_verbatim_prefix(&canonical.to_string_lossy())))
        .unwrap_or(local)
}

fn strip_verbatim_prefix(path: &str) -> &str {
    path.strip_prefix("\\\\?\\")
        .or_else(|| path.strip_prefix("//?/"))
        .unwrap_or(path)
}

/// Path of the project binary for the debug or release profile.
pub fn app_binary(root: &Path, name: &str, release: bool) -> PathBuf {
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => {
            let path = PathBuf::from(dir);
            if path.is_absolute() {
                path
            } else {
                root.join(path)
            }
        }
        None => root.join("target"),
    };
    target
        .join(if release { "release" } else { "debug" })
        .join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_windows_verbatim_prefix() {
        assert_eq!(
            strip_verbatim_prefix(r"\\?\C:\repo\crates\ayas"),
            r"C:\repo\crates\ayas"
        );
    }

    #[test]
    fn app_binary_uses_platform_executable_suffix_for_both_profiles() {
        let root = Path::new("synthetic-project-root");
        let expected_name = format!("hello{}", std::env::consts::EXE_SUFFIX);

        for (release, profile) in [(false, "debug"), (true, "release")] {
            let path = app_binary(root, "hello", release);
            assert!(path.ends_with(Path::new(profile).join(&expected_name)));
        }
    }

    #[test]
    fn facade_path_has_no_windows_verbatim_prefix() {
        let path = facade_path();
        let text = path.to_string_lossy();
        assert!(!text.starts_with(r"\\?\"));
        assert!(!text.starts_with("//?/"));
    }
}
