//! Integration tests for scanning, matching, conflicts and URL building.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use ayas_router::{
    RouteError, RouteKind, RoutePattern, build_routes, percent_decode, percent_encode, scan_dir,
};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = std::env::temp_dir().join(format!(
            "ayas-router-{tag}-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    fn touch(&self, relative: &str) {
        let path = self.path.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent");
        }
        fs::write(path, "").expect("write fixture");
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn files(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

fn fixture_app() -> TempDir {
    let temp = TempDir::new("app");
    for path in [
        "app/layout.rs",
        "app/loading.rs",
        "app/error.rs",
        "app/not_found.rs",
        "app/middleware.rs",
        "app/page.rs",
        "app/blog/page.rs",
        "app/blog/loading.rs",
        "app/blog/[slug]/page.rs",
        "app/blog/new/page.rs",
        "app/docs/[...path]/page.rs",
        "app/docs/intro/page.rs",
        "app/(marketing)/layout.rs",
        "app/(marketing)/pricing/page.rs",
        "app/api/todos/route.rs",
        "app/api/health/route.rs",
        "app/_components/card.rs",
        "app/notes/_private/page.rs",
        "app/lib.rs",
    ] {
        temp.touch(path);
    }
    temp
}

#[test]
fn scans_the_app_fixture() {
    let temp = fixture_app();
    let table = scan_dir(&temp.path, "app").expect("scan");
    let patterns: Vec<&str> = table.routes().iter().map(|route| route.pattern()).collect();
    assert_eq!(
        patterns,
        vec![
            "/",
            "/api/health",
            "/api/todos",
            "/blog",
            "/blog/new",
            "/docs/intro",
            "/pricing",
            "/blog/[slug]",
            "/docs/[...path]",
        ]
    );
    assert!(!table.is_empty());
    assert_eq!(table.len(), 9);
    assert!(table.route("/pricing").is_some());
    assert!(table.route("/nope").is_none());
}

#[test]
fn attaches_root_boundaries_and_middleware() {
    let temp = fixture_app();
    let table = scan_dir(&temp.path, "app").expect("scan");
    let root = table.route("/").expect("root");
    assert_eq!(root.kind(), RouteKind::Page);
    assert_eq!(root.file(), "page.rs");
    assert_eq!(root.layouts(), &["layout.rs".to_owned()]);
    assert_eq!(root.loading(), Some("loading.rs"));
    assert_eq!(root.error(), Some("error.rs"));
    assert_eq!(root.not_found(), Some("not_found.rs"));
    assert_eq!(root.middleware(), &["middleware.rs".to_owned()]);
}

#[test]
fn attaches_nested_loading_and_group_layouts() {
    let temp = fixture_app();
    let table = scan_dir(&temp.path, "app").expect("scan");
    let post = table.route("/blog/[slug]").expect("post");
    assert_eq!(post.file(), "blog/[slug]/page.rs");
    assert_eq!(post.layouts(), &["layout.rs".to_owned()]);
    assert_eq!(post.loading(), Some("blog/loading.rs"));
    assert_eq!(post.error(), Some("error.rs"));
    assert_eq!(post.middleware(), &["middleware.rs".to_owned()]);

    let pricing = table.route("/pricing").expect("pricing");
    assert_eq!(
        pricing.layouts(),
        &["layout.rs".to_owned(), "(marketing)/layout.rs".to_owned()]
    );
}

#[test]
fn marks_api_routes() {
    let temp = fixture_app();
    let table = scan_dir(&temp.path, "app").expect("scan");
    let todos = table.route("/api/todos").expect("api");
    assert_eq!(todos.kind(), RouteKind::Api);
    assert_eq!(todos.file(), "api/todos/route.rs");
}

#[test]
fn ignores_private_folders_and_plain_modules() {
    let table = build_routes(&files(&[
        "_components/card.rs",
        "notes/_private/page.rs",
        "blog/mod.rs",
        "about/page.rs",
    ]))
    .expect("build");
    assert_eq!(table.len(), 1);
    assert_eq!(table.routes()[0].pattern(), "/about");
}

#[test]
fn matches_static_routes_before_dynamic_ones() {
    let temp = fixture_app();
    let table = scan_dir(&temp.path, "app").expect("scan");
    let home = table.match_path("/").expect("home");
    assert_eq!(home.route.pattern(), "/");
    let blog = table.match_path("/blog").expect("blog");
    assert_eq!(blog.route.pattern(), "/blog");
    let new_post = table.match_path("/blog/new").expect("static beats dynamic");
    assert_eq!(new_post.route.pattern(), "/blog/new");
    let post = table.match_path("/blog/hello%20world").expect("dynamic");
    assert_eq!(post.route.pattern(), "/blog/[slug]");
    assert_eq!(post.param("slug"), Some("hello world"));
    assert_eq!(post.params().len(), 1);
}

#[test]
fn matches_dynamic_before_catch_all_and_reports_misses() {
    let temp = fixture_app();
    let table = scan_dir(&temp.path, "app").expect("scan");
    let intro = table
        .match_path("/docs/intro")
        .expect("static beats catch-all");
    assert_eq!(intro.route.pattern(), "/docs/intro");
    let deep = table.match_path("/docs/guides/start").expect("catch-all");
    assert_eq!(deep.route.pattern(), "/docs/[...path]");
    assert_eq!(deep.param("path"), Some("guides/start"));
    assert!(table.match_path("/blog/hello/extra").is_none());
    assert!(table.match_path("/api/health").is_some());
    assert!(table.match_path("/docs").is_none());
}

#[test]
fn matching_normalizes_slashes_query_and_fragments() {
    let temp = fixture_app();
    let table = scan_dir(&temp.path, "app").expect("scan");

    assert_eq!(
        table
            .match_path("/blog/")
            .expect("trailing slash")
            .route
            .pattern(),
        "/blog"
    );
    assert_eq!(
        table
            .match_path("/blog/x?page=2")
            .expect("query")
            .param("slug"),
        Some("x")
    );
    assert_eq!(
        table
            .match_path("/blog/x#top")
            .expect("fragment")
            .param("slug"),
        Some("x")
    );
    let root = table.match_path("").expect("empty path is root");
    assert_eq!(root.route.pattern(), "/");
}

#[test]
fn decodes_percent_escapes_in_params_but_not_plus() {
    let table = build_routes(&files(&["user/[name]/page.rs"])).expect("build");
    let hit = table.match_path("/user/a+b%2Fc").expect("hit");
    assert_eq!(hit.param("name"), Some("a+b/c"));
    let literal = table.match_path("/user/100%").expect("invalid escape kept");
    assert_eq!(literal.param("name"), Some("100%"));
}

#[test]
fn builds_urls_and_encodes_params() {
    let temp = fixture_app();
    let table = scan_dir(&temp.path, "app").expect("scan");
    let post = table.route("/blog/[slug]").expect("route");
    assert_eq!(
        post.url(&[("slug", "hello world")]).expect("url"),
        "/blog/hello%20world"
    );
    assert_eq!(post.url(&[("slug", "a/b")]).expect("url"), "/blog/a%2Fb");
    assert!(table.route("/").expect("root").url(&[]).expect("url") == "/");

    let docs = table.route("/docs/[...path]").expect("docs");
    assert_eq!(
        docs.url(&[("path", "a b/c")]).expect("url"),
        "/docs/a%20b/c"
    );
    assert_eq!(docs.url(&[("path", "one")]).expect("url"), "/docs/one");
    let missing = post.url(&[]).expect_err("missing param");
    assert!(matches!(missing, RouteError::MissingParam { .. }));
    let empty = docs.url(&[("path", "//")]).expect_err("empty catch-all");
    assert!(matches!(empty, RouteError::InvalidParam { .. }));
}

#[test]
fn parses_typed_params() {
    let table = build_routes(&files(&["post/[id]/page.rs"])).expect("build");
    let hit = table.match_path("/post/42").expect("hit");
    assert_eq!(hit.parse_param::<u64>("id"), Some(Ok(42)));
    assert_eq!(hit.parse_param::<u64>("missing"), None);
    let bad = table.match_path("/post/abc").expect("hit");
    assert!(matches!(bad.parse_param::<u64>("id"), Some(Err(_))));
}

#[test]
fn percent_helpers_round_trip() {
    assert_eq!(percent_encode("a b/c~d-e_f.g"), "a%20b%2Fc~d-e_f.g");
    assert_eq!(percent_decode("a%20b%2Fc~d"), "a b/c~d");
    assert_eq!(percent_decode("100%"), "100%");
    assert_eq!(percent_decode("%zz"), "%zz");
    assert_eq!(percent_decode("%C3%A9"), "é");
}

#[test]
fn rejects_conflicting_dynamic_siblings() {
    let error =
        build_routes(&files(&["blog/[id]/page.rs", "blog/[slug]/page.rs"])).expect_err("conflict");
    match error {
        RouteError::Conflict {
            pattern,
            first,
            second,
        } => {
            assert_eq!(pattern, "/blog/[slug]");
            assert!(first.contains("[id]"));
            assert!(second.contains("[slug]"));
        }
        other => panic!("expected conflict, got {other:?}"),
    }
}

#[test]
fn rejects_conflicts_across_route_groups() {
    let error = build_routes(&files(&["(marketing)/pricing/page.rs", "pricing/page.rs"]))
        .expect_err("conflict");
    assert!(matches!(error, RouteError::Conflict { pattern, .. } if pattern == "/pricing"));
}

#[test]
fn rejects_page_and_api_route_in_the_same_folder() {
    let error = build_routes(&files(&["todos/page.rs", "todos/route.rs"])).expect_err("conflict");
    assert!(matches!(error, RouteError::Conflict { pattern, .. } if pattern == "/todos"));
}

#[test]
fn rejects_invalid_segments_and_traversal() {
    let upper = build_routes(&files(&["Blog/page.rs"])).expect_err("uppercase");
    assert!(matches!(upper, RouteError::InvalidSegment { .. }));
    let bad_param = build_routes(&files(&["[Slug]/page.rs"])).expect_err("bad param");
    assert!(matches!(bad_param, RouteError::InvalidSegment { .. }));
    let traversal = build_routes(&files(&["../evil/page.rs"])).expect_err("traversal");
    assert!(matches!(traversal, RouteError::InvalidSegment { .. }));
    let bad_group = build_routes(&files(&["(Shop)/page.rs"])).expect_err("bad group");
    assert!(matches!(bad_group, RouteError::InvalidSegment { .. }));
}

#[test]
fn layout_only_groups_inherit_layouts() {
    let table = build_routes(&files(&["(shop)/layout.rs", "(shop)/cart/page.rs"])).expect("build");
    let cart = table.route("/cart").expect("cart");
    assert_eq!(cart.layouts(), &["(shop)/layout.rs".to_owned()]);
    assert_eq!(cart.file(), "(shop)/cart/page.rs");
}

#[test]
fn scan_dir_reports_missing_directory() {
    let temp = TempDir::new("missing");
    let error = scan_dir(&temp.path, "app").expect_err("missing app dir");
    assert!(matches!(error, RouteError::Io(_)));
}

#[test]
fn uri_building_matches_scanned_patterns() {
    let temp = fixture_app();
    let table = scan_dir(&temp.path, "app").expect("scan");
    for route in table.routes() {
        assert!(route.pattern().starts_with('/'));
        if route.kind() == RouteKind::Api {
            assert!(route.file().ends_with("route.rs"));
        } else {
            assert!(route.file().ends_with("page.rs"));
        }
    }
    let parent: &Path = &temp.path;
    assert!(parent.join("app/page.rs").exists());
}

#[test]
fn parses_and_matches_route_patterns() {
    let pattern = RoutePattern::parse("/blog/[slug]").expect("pattern");
    assert_eq!(pattern.pattern(), "/blog/[slug]");
    assert_eq!(pattern.rank_key(), vec![0, 1]);
    let hit = pattern.match_path("/blog/hi").expect("match");
    assert_eq!(hit.get("slug").map(String::as_str), Some("hi"));
    assert!(pattern.match_path("/blog").is_none());
    let catch_all = RoutePattern::parse("/docs/[...rest]").expect("catch-all");
    let hit = catch_all.match_path("/docs/a/b").expect("match");
    assert_eq!(hit.get("rest").map(String::as_str), Some("a/b"));
    assert!(RoutePattern::parse("blog").is_err());
    assert!(RoutePattern::parse("/blog/[Bad]").is_err());
    assert_eq!(
        RoutePattern::parse("/").expect("root").rank_key(),
        Vec::<u8>::new()
    );
}
