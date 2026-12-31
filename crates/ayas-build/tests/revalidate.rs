//! Integration tests for generated ISR and static page routes.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use ayas_build::generate_routes;

struct AppDir(PathBuf);
impl AppDir {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "ayas-revalidate-{nonce}-{}",
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(root.join("app")).unwrap();
        Self(root)
    }
    fn page(&self, path: &str, source: &str) {
        let target = self.0.join("app").join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, source).unwrap();
    }
}
impl Drop for AppDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn emits_cached_route_for_revalidate_marker() {
    let app = AppDir::new();
    app.page(
        "page.rs",
        "pub const REVALIDATE: u64 = 30; pub fn page(_ctx: &RequestContext) -> Node { todo!() }",
    );
    let generated = generate_routes(&app.0, "app").unwrap();
    assert!(generated.contains(".page_cached(\"/\", ::std::time::Duration::from_secs(30), |ctx|"));
}

#[test]
fn static_pages_override_revalidate_marker() {
    let app = AppDir::new();
    app.page("page.rs", "pub const STATIC: bool = true; pub const REVALIDATE: u64 = 30; pub fn page(_ctx: &RequestContext) -> Node { todo!() }");
    let generated = generate_routes(&app.0, "app").unwrap();
    assert!(generated.contains(".page(\"/\""));
    assert!(!generated.contains(".page_cached("));
    assert!(generated.contains("&[\"/\"]"));
}

#[test]
fn leaves_pages_without_revalidate_uncached() {
    let app = AppDir::new();
    app.page(
        "page.rs",
        "pub fn page(_ctx: &RequestContext) -> Node { todo!() }",
    );
    let generated = generate_routes(&app.0, "app").unwrap();
    assert!(generated.contains(".page(\"/\""));
    assert!(!generated.contains(".page_cached("));
}
