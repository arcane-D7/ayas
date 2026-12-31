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
    /// Whether this stylesheet was restored from the content cache.
    pub cache_hit: bool,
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
        cache_hit: false,
    })
}

/// Compiles CSS, using the configured content-addressed cache.
pub fn generate(root: &Path, config: &Config) -> Result<CssOutput> {
    generate_with_cache(root, config, &ayas_build::cache::cache_root())
}

/// Compiles CSS using an injectable cache directory for deterministic tests.
pub fn generate_with_cache(root: &Path, config: &Config, cache_dir: &Path) -> Result<CssOutput> {
    let key = css_cache_key(root, config)?;
    if let Some(bytes) = ayas_build::cache::load_in(cache_dir, &key) {
        let output = CssOutput {
            css: String::from_utf8_lossy(&bytes).into_owned(),
            unknown: Vec::new(),
            scanned_files: 0,
            cache_hit: true,
        };
        write_css(root, &output.css)?;
        return Ok(output);
    }
    let mut output = compile(root, config)?;
    write_css(root, &output.css)?;
    if let Err(error) = ayas_build::cache::store_with_quota_in(
        cache_dir,
        &key,
        output.css.as_bytes(),
        ayas_build::cache::default_quota_bytes(),
    ) {
        eprintln!("warning: cache store failed: {error}");
    }
    output.cache_hit = false;
    for class in &output.unknown {
        eprintln!("warning: unknown class `{class}`");
    }
    Ok(output)
}

fn write_css(root: &Path, css: &str) -> Result<()> {
    let dir = root.join(".ayas/public");
    fs::create_dir_all(&dir).with_context(|| format!("failed to create {}", dir.display()))?;
    let path = dir.join("style.css");
    fs::write(&path, css).with_context(|| format!("failed to write {}", path.display()))
}

fn css_cache_key(root: &Path, config: &Config) -> Result<String> {
    let theme = fs::read(root.join(&config.css)).unwrap_or_default();
    let mut paths = Vec::new();
    for dir in [config.app_dir.as_str(), "src", "components"] {
        collect_cache_sources(&root.join(dir), &mut paths);
    }
    paths.sort();
    let mut owned = vec![theme];
    for path in paths {
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .into_owned();
        owned.push(relative.into_bytes());
        owned.push(fs::read(path)?);
    }
    let parts: Vec<&[u8]> = owned.iter().map(Vec::as_slice).collect();
    Ok(ayas_build::cache::hash_bytes(&parts))
}

fn collect_cache_sources(dir: &Path, paths: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if !matches!(
                path.file_name().and_then(|name| name.to_str()),
                Some("target" | ".ayas" | ".git")
            ) {
                collect_cache_sources(&path, paths);
            }
        } else if matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("rs" | "css")
        ) {
            paths.push(path);
        }
    }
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
            use std::sync::atomic::{AtomicU64, Ordering};
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            let root = std::env::temp_dir().join(format!(
                "ayas-cli-css-{tag}-{}-{nanos}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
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
    fn generate_cache_hits_and_invalidates_inputs() {
        let project = TempProject::new("cache");
        let cache = project.root.join("cache");
        project.write("theme.css", "@theme { --color-primary: red; }");
        project.write("app/page.rs", r#"<div class="p-2"></div>"#);
        let first = generate_with_cache(&project.root, &config(), &cache).expect("first");
        let second = generate_with_cache(&project.root, &config(), &cache).expect("second");
        assert!(!first.cache_hit);
        assert!(second.cache_hit);
        assert_eq!(first.css, second.css);
        project.write("theme.css", "@theme { --color-primary: blue; }");
        assert!(
            !generate_with_cache(&project.root, &config(), &cache)
                .expect("theme change")
                .cache_hit
        );
        project.write("app/page.rs", r#"<div class="p-3"></div>"#);
        assert!(
            !generate_with_cache(&project.root, &config(), &cache)
                .expect("source change")
                .cache_hit
        );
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
