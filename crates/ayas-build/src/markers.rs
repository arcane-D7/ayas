//! Page marker parsing helpers shared by route generation.

use std::fs;
use std::path::Path;

use ayas_router::Segment;

use crate::error::BuildError;

pub(crate) fn collect_static_route(
    app_root: &Path,
    route: &ayas_router::Route,
    static_routes: &mut Vec<String>,
) -> Result<(), BuildError> {
    if !is_static_page(app_root, route.file()) {
        return Ok(());
    }
    if route
        .segments()
        .iter()
        .any(|segment| !matches!(segment, Segment::Static(_)))
    {
        return Err(BuildError::DynamicStaticRoute(route.pattern().to_owned()));
    }
    static_routes.push(route.pattern().to_owned());
    Ok(())
}

pub(crate) fn page_ppr(app_root: &Path, relative: &str) -> bool {
    fs::read_to_string(app_root.join(relative))
        .is_ok_and(|source| source.contains("pub const PPR: bool = true;"))
}

pub(crate) fn page_revalidate(app_root: &Path, relative: &str) -> Option<u64> {
    let source = fs::read_to_string(app_root.join(relative)).ok()?;
    let marker = "pub const REVALIDATE: u64 =";
    let value = source.split_once(marker)?.1.trim_start();
    let digits = value.bytes().take_while(u8::is_ascii_digit).count();
    (digits > 0).then(|| value[..digits].parse().ok()).flatten()
}

pub(crate) fn is_static_page(app_root: &Path, relative: &str) -> bool {
    let Ok(source) = fs::read_to_string(app_root.join(relative)) else {
        return false;
    };
    source.contains("pub const STATIC: bool = true;")
}
