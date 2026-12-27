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
