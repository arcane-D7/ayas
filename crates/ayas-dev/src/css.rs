//! CSS compilation for a project: theme parsing, class scanning, output.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use ayas_style::{StyleEngine, Theme, scan_source};

use crate::config::Config;

/// Result of one CSS compilation pass.
pub struct CssOutput {
    /// Compiled stylesheet.
    pub css: String,
    /// Classes the engine did not understand (sorted).
    pub unknown: Vec<String>,
    /// Number of source files scanned.
    pub scanned_files: usize,
}

/// Compiles `theme.css` and every scanned class attribute of the project.
pub fn compile(root: &Path, config: &Config) -> Result<CssOutput> {
    let theme_path = root.join(&config.css);
    let theme = if theme_path.exists() {
        let text = fs::read_to_string(&theme_path)
            .with_context(|| format!("failed to read {}", theme_path.display()))?;
        Theme::parse(&text).with_context(|| format!("failed to parse {}", theme_path.display()))?
    } else {
        Theme::new()
    };
    let mut classes = BTreeSet::new();
    let mut scanned_files = 0usize;
    for relative in [config.app_dir.as_str(), "src", "components"] {
        walk_sources(&root.join(relative), &mut |path| {
            let Ok(source) = fs::read_to_string(path) else {
                return;
            };
            scanned_files += 1;
            for class in scan_source(&source) {
                classes.insert(class);
            }
        });
    }
    let list: Vec<String> = classes.into_iter().collect();
    let compiled = StyleEngine::new(theme).compile(&list);
    Ok(CssOutput {
        css: compiled.css,
        unknown: compiled.unknown,
        scanned_files,
    })
}

/// Compiles the CSS, writes `.ayas/style.css` and prints unknown-class warnings.
pub fn generate(root: &Path, config: &Config) -> Result<CssOutput> {
    let output = compile(root, config)?;
    let dir = root.join(".ayas/public");
    fs::create_dir_all(&dir).with_context(|| format!("failed to create {}", dir.display()))?;
    let path = dir.join("style.css");
    fs::write(&path, &output.css).with_context(|| format!("failed to write {}", path.display()))?;
    for class in &output.unknown {
        eprintln!("warning: unknown class `{class}`");
    }
    Ok(output)
}

fn walk_sources(dir: &Path, visit: &mut impl FnMut(&Path)) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().and_then(|name| name.to_str()) == Some("target") {
                continue;
            }
            walk_sources(&path, visit);
        } else if matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("rs" | "rsx")
        ) {
            visit(&path);
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempProject {
        root: PathBuf,
    }

    impl TempProject {
        fn new(tag: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            let root = std::env::temp_dir()
                .join(format!("ayas-cli-css-{tag}-{}-{nanos}", std::process::id()));
            fs::create_dir_all(&root).expect("temp dir");
            Self { root }
        }

        fn write(&self, relative: &str, content: &str) {
            let path = self.root.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("parent");
            }
            fs::write(path, content).expect("write");
        }
    }

    impl Drop for TempProject {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn config() -> Config {
        Config {
            name: "hello".to_owned(),
            app_dir: "app".to_owned(),
            css: "theme.css".to_owned(),
            dev_host: "127.0.0.1".to_owned(),
            dev_port: 3000,
            debounce_ms: 80,
            budget: crate::config::BudgetConfig::default(),
        }
    }

    #[test]
    fn compiles_theme_and_scanned_classes() {
        let project = TempProject::new("compile");
        project.write(
            "theme.css",
            "@theme { --color-primary: oklch(0.6 0.2 250); }",
        );
        project.write(
            "app/page.rs",
            r#"rsx! { <main class="p-6 bg-primary"><h1 class="text-2xl">"Hi"</h1></main> }"#,
        );
        let output = compile(&project.root, &config()).expect("compile");
        assert_eq!(output.scanned_files, 1);
        assert!(output.unknown.is_empty(), "{:?}", output.unknown);
        assert!(output.css.contains("--color-primary"));
        assert!(output.css.contains("padding: 1.5rem;"));
        assert!(
            output
                .css
                .contains("background-color: var(--color-primary);")
        );
    }

    #[test]
    fn reports_unknown_classes() {
        let project = TempProject::new("unknown");
        project.write("src/main.rs", r#"<div class="made-up p-2"></div>"#);
        let output = compile(&project.root, &config()).expect("compile");
        assert_eq!(output.unknown, vec!["made-up".to_owned()]);
        assert!(output.css.contains("padding: 0.5rem;"));
    }

    #[test]
    fn generate_writes_the_stylesheet() {
        let project = TempProject::new("generate");
        project.write("app/page.rs", r#"<div class="mx-auto"></div>"#);
        generate(&project.root, &config()).expect("generate");
        let css = fs::read_to_string(project.root.join(".ayas/public/style.css")).expect("css");
        assert!(css.contains(".mx-auto"));
        assert!(css.contains("margin-inline: auto;"));
    }

    #[test]
    fn missing_theme_file_uses_an_empty_theme() {
        let project = TempProject::new("notheme");
        project.write("app/page.rs", r#"<div class="p-4"></div>"#);
        let output = compile(&project.root, &config()).expect("compile");
        assert!(!output.css.contains(":root"));
        assert!(output.css.contains("padding: 1rem;"));
    }
}
