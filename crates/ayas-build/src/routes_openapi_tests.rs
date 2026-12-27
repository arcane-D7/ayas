#![allow(clippy::expect_used, clippy::unwrap_used)]

use super::*;

#[test]
fn emits_openapi_route_and_collector_only_for_controller_apps() {
    let app = tests::AppDir::new("openapi-controller");
    app.file(
        "_controllers/todos.rs",
        "#[controller(\"/api/todos\")]\nimpl Todos {}\n",
    );
    let generated = generate_routes(&app.root, "app").expect("controller routes");
    assert!(generated.contains("\"/openapi.json\""), "{generated}");
    assert!(generated.contains("pub fn openapi_routes()"), "{generated}");
    assert!(
        generated.contains("m0::__ayas_openapi_routes()"),
        "{generated}"
    );
    assert!(
        generated.contains("::__ayas_controller_register(router)"),
        "{generated}"
    );

    let empty = tests::AppDir::new("openapi-empty");
    let generated = generate_routes(&empty.root, "app").expect("empty routes");
    assert!(!generated.contains("/openapi.json"), "{generated}");
    assert!(!generated.contains("openapi_routes"), "{generated}");
}

#[test]
fn scanner_ignores_lowercase_comments_and_empty_apps_remain_empty() {
    let methods = scan_route_methods(
        "// pub fn DELETE() {}\npub fn get() {}\npub fn GET(ctx) {}\n/* pub fn POST() {} */",
    );
    assert_eq!(methods, vec!["GET"]);
    let empty = tests::AppDir::new("openapi-empty-baseline");
    let generated = generate_routes(&empty.root, "app").expect("empty routes");
    assert!(generated.contains("pub fn register(router: ::ayas::Router) -> ::ayas::Router"));
    assert!(!generated.contains(".page("));
    assert!(!generated.contains(".not_found_page("));
}

#[test]
fn generates_ppr_routes_with_static_and_revalidate_precedence() {
    let app = tests::AppDir::new("ppr-markers");
    let body =
        "pub const PPR: bool = true;\\npub fn page(_ctx: &RequestContext) -> Node { todo!() }";
    app.file("ppr/page.rs", body);
    app.file(
        "static/page.rs",
        &format!("pub const STATIC: bool = true;\\n{body}"),
    );
    app.file(
        "cached/page.rs",
        &format!("pub const REVALIDATE: u64 = 20;\\n{body}"),
    );
    app.file("dynamic/[slug]/page.rs", body);
    app.file(
        "plain/page.rs",
        "pub fn page(_ctx: &RequestContext) -> Node { todo!() }",
    );
    let generated = generate_routes(&app.root, "app").expect("ppr routes");
    assert!(generated.contains(r#".page_ppr("/ppr""#), "{generated}");
    assert!(generated.contains(r#".page("/static""#), "{generated}");
    assert!(generated.contains(r#".page_ppr("/cached""#), "{generated}");
    assert!(
        generated.contains(r#".page_ppr("/dynamic/[slug]""#),
        "{generated}"
    );
    assert!(!generated.contains(".page_cached("), "{generated}");
    assert!(generated.contains(r#"&["/cached", "/ppr"]"#), "{generated}");
    assert!(generated.contains("static_routes()"), "{generated}");

    let empty = tests::AppDir::new("ppr-none");
    let generated = generate_routes(&empty.root, "app").expect("no ppr routes");
    assert!(generated.contains("pub fn ppr_routes()"), "{generated}");
    assert!(generated.contains("&[]"), "{generated}");
}
