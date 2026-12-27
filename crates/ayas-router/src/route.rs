//! Route table, scanner, matcher and URL builder.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::str::FromStr;

use crate::error::RouteError;
use crate::pattern::{Segment, percent_decode, percent_encode};

const PAGE_FILE: &str = "page.rs";
const API_FILE: &str = "route.rs";
const LAYOUT_FILE: &str = "layout.rs";
const LOADING_FILE: &str = "loading.rs";
const ERROR_FILE: &str = "error.rs";
const NOT_FOUND_FILE: &str = "not_found.rs";
const MIDDLEWARE_FILE: &str = "middleware.rs";

/// The kind of a route entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteKind {
    /// `page.rs`: renders a page.
    Page,
    /// `route.rs`: API route handler module.
    Api,
}

/// One scanned route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pattern: String,
    segments: Vec<Segment>,
    kind: RouteKind,
    file: String,
    layouts: Vec<String>,
    loading: Option<String>,
    error: Option<String>,
    not_found: Option<String>,
    middleware: Vec<String>,
}

impl Route {
    /// Pattern string, for example `/blog/[slug]` or `/`.
    pub fn pattern(&self) -> &str {
        &self.pattern
    }

    /// Parsed URL segments (groups are not included).
    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    /// Page or API route.
    pub fn kind(&self) -> RouteKind {
        self.kind
    }

    /// Entry file relative to the scanned app directory.
    pub fn file(&self) -> &str {
        &self.file
    }

    /// `layout.rs` files from outermost to innermost.
    pub fn layouts(&self) -> &[String] {
        &self.layouts
    }

    /// Nearest `loading.rs` for this route's folder chain.
    pub fn loading(&self) -> Option<&str> {
        self.loading.as_deref()
    }

    /// Nearest `error.rs` for this route's folder chain.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Nearest `not_found.rs` for this route's folder chain.
    pub fn not_found(&self) -> Option<&str> {
        self.not_found.as_deref()
    }

    /// `middleware.rs` files from outermost to innermost.
    pub fn middleware(&self) -> &[String] {
        &self.middleware
    }

    /// Builds a URL from parameter values, percent-encoding every segment.
    pub fn url(&self, params: &[(&str, &str)]) -> Result<String, RouteError> {
        let mut url = String::new();
        for segment in &self.segments {
            url.push('/');
            match segment {
                Segment::Static(name) => url.push_str(name),
                Segment::Dynamic(name) => {
                    let value = lookup(params, name, &self.pattern)?;
                    url.push_str(&percent_encode(value));
                }
                Segment::CatchAll(name) => {
                    let value = lookup(params, name, &self.pattern)?;
                    let trimmed = value.trim_matches('/');
                    if trimmed.is_empty() {
                        return Err(RouteError::InvalidParam {
                            pattern: self.pattern.clone(),
                            param: name.clone(),
                            reason: "catch-all value is empty",
                        });
                    }
                    for (index, part) in trimmed.split('/').enumerate() {
                        if index > 0 {
                            url.push('/');
                        }
                        url.push_str(&percent_encode(part));
                    }
                }
            }
        }
        if url.is_empty() {
            url.push('/');
        }
        Ok(url)
    }
}

fn lookup<'a>(
    params: &[(&str, &'a str)],
    name: &str,
    pattern: &str,
) -> Result<&'a str, RouteError> {
    params
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, value)| *value)
        .ok_or_else(|| RouteError::MissingParam {
            pattern: pattern.to_owned(),
            param: name.to_owned(),
        })
}

/// A matched route and its decoded parameters.
pub struct Match<'a> {
    /// The route that matched.
    pub route: &'a Route,
    params: BTreeMap<String, String>,
}

impl<'a> Match<'a> {
    /// All decoded parameters.
    pub fn params(&self) -> &BTreeMap<String, String> {
        &self.params
    }

    /// One decoded parameter by name.
    pub fn param(&self, name: &str) -> Option<&str> {
        self.params.get(name).map(String::as_str)
    }

    /// Parses one parameter with `FromStr`, if present.
    pub fn parse_param<T: FromStr>(&self, name: &str) -> Option<Result<T, T::Err>> {
        self.param(name).map(str::parse)
    }
}

/// All scanned routes in match precedence order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteTable {
    routes: Vec<Route>,
}

impl RouteTable {
    /// Routes sorted by matching precedence.
    pub fn routes(&self) -> &[Route] {
        &self.routes
    }

    /// Looks up a route by its exact pattern string.
    pub fn route(&self, pattern: &str) -> Option<&Route> {
        self.routes.iter().find(|route| route.pattern == pattern)
    }

    /// Number of routes.
    pub fn len(&self) -> usize {
        self.routes.len()
    }

    /// True when no route was scanned.
    pub fn is_empty(&self) -> bool {
        self.routes.is_empty()
    }

    /// Matches a request path against the table.
    ///
    /// Query and fragment parts are ignored, a trailing slash is accepted and
    /// parameters are percent-decoded.
    pub fn match_path(&self, path: &str) -> Option<Match<'_>> {
        let parts = split_request_path(path);
        for route in &self.routes {
            if let Some(params) = match_segments(&route.segments, &parts) {
                return Some(Match { route, params });
            }
        }
        None
    }
}

/// A compiled route pattern parsed from strings like `/blog/[slug]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutePattern {
    pattern: String,
    segments: Vec<Segment>,
}

impl RoutePattern {
    /// Parses a pattern such as `/`, `/blog`, `/blog/[slug]` or `/docs/[...path]`.
    pub fn parse(pattern: &str) -> Result<Self, RouteError> {
        if !pattern.starts_with('/') {
            return Err(RouteError::InvalidSegment {
                path: pattern.to_owned(),
                segment: pattern.to_owned(),
                reason: "pattern must start with `/`",
            });
        }
        let mut segments = Vec::new();
        for raw in pattern.split('/').filter(|part| !part.is_empty()) {
            segments.push(parse_segment(raw, pattern)?);
        }
        Ok(Self {
            pattern: pattern_of(&segments),
            segments,
        })
    }

    /// Normalized pattern string.
    pub fn pattern(&self) -> &str {
        &self.pattern
    }

    /// Pattern segments.
    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    /// Matches a request path, returning the decoded parameters.
    pub fn match_path(&self, path: &str) -> Option<BTreeMap<String, String>> {
        let parts = split_request_path(path);
        match_segments(&self.segments, &parts)
    }

    /// Precedence rank per segment, used to sort competing patterns.
    pub fn rank_key(&self) -> Vec<u8> {
        self.segments.iter().map(Segment::rank).collect()
    }
}

fn split_request_path(path: &str) -> Vec<&str> {
    let path = path.split(['?', '#']).next().unwrap_or("");
    let trimmed = path.trim_end_matches('/');
    if trimmed.is_empty() {
        Vec::new()
    } else {
        trimmed.trim_start_matches('/').split('/').collect()
    }
}

fn match_segments(segments: &[Segment], parts: &[&str]) -> Option<BTreeMap<String, String>> {
    let mut params = BTreeMap::new();
    let mut index = 0;
    for segment in segments {
        match segment {
            Segment::Static(name) => {
                if parts.get(index) != Some(&name.as_str()) {
                    return None;
                }
                index += 1;
            }
            Segment::Dynamic(name) => {
                let part = parts.get(index)?;
                if part.is_empty() {
                    return None;
                }
                params.insert(name.clone(), percent_decode(part));
                index += 1;
            }
            Segment::CatchAll(name) => {
                if index >= parts.len() {
                    return None;
                }
                params.insert(name.clone(), percent_decode(&parts[index..].join("/")));
                index = parts.len();
            }
        }
    }
    (index == parts.len()).then_some(params)
}

/// Scans `root/app_dir` and builds the route table.
pub fn scan_dir(root: &Path, app_dir: &str) -> Result<RouteTable, RouteError> {
    let app_root = root.join(app_dir);
    let mut files = Vec::new();
    collect_rs_files(&app_root, &app_root, &mut files)?;
    files.sort();
    build_routes(&files)
}

fn collect_rs_files(app_root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), RouteError> {
    let entries =
        fs::read_dir(dir).map_err(|err| RouteError::Io(format!("{}: {err}", dir.display())))?;
    for entry in entries {
        let entry = entry.map_err(|err| RouteError::Io(err.to_string()))?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if name.starts_with('_') {
                continue;
            }
            collect_rs_files(app_root, &path, out)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let relative = path.strip_prefix(app_root).unwrap_or(&path);
            let relative = relative.to_string_lossy().replace('\\', "/");
            out.push(relative);
        }
    }
    Ok(())
}

#[derive(Default)]
struct DirFiles {
    page: bool,
    route: bool,
    layout: bool,
    loading: bool,
    error: bool,
    not_found: bool,
    middleware: bool,
}

/// Builds the route table from paths relative to the app directory.
pub fn build_routes(files: &[String]) -> Result<RouteTable, RouteError> {
    let mut dirs: BTreeMap<Vec<String>, DirFiles> = BTreeMap::new();
    for raw in files {
        let normalized = normalize_path(raw)?;
        let parts: Vec<&str> = normalized.split('/').collect();
        let Some((file_name, dir_parts)) = parts.split_last() else {
            continue;
        };
        if dir_parts.iter().any(|part| part.starts_with('_')) {
            continue;
        }
        let entry = dirs
            .entry(dir_parts.iter().map(|p| (*p).to_owned()).collect())
            .or_default();
        match *file_name {
            PAGE_FILE => entry.page = true,
            API_FILE => entry.route = true,
            LAYOUT_FILE => entry.layout = true,
            LOADING_FILE => entry.loading = true,
            ERROR_FILE => entry.error = true,
            NOT_FOUND_FILE => entry.not_found = true,
            MIDDLEWARE_FILE => entry.middleware = true,
            _ => {}
        }
    }

    let mut routes = Vec::new();
    for (dir, files) in &dirs {
        let source_file = format!("{}/page.rs", dir.join("/"));
        let segments = build_segments(dir, &source_file)?;
        let pattern = pattern_of(&segments);
        let (layouts, loading, error, not_found, middleware) = chain_files(&dirs, dir);
        if files.page {
            routes.push(Route {
                pattern: pattern.clone(),
                segments: segments.clone(),
                kind: RouteKind::Page,
                file: join_entry(dir, PAGE_FILE),
                layouts: layouts.clone(),
                loading: loading.clone(),
                error: error.clone(),
                not_found: not_found.clone(),
                middleware: middleware.clone(),
            });
        }
        if files.route {
            routes.push(Route {
                pattern,
                segments,
                kind: RouteKind::Api,
                file: join_entry(dir, API_FILE),
                layouts,
                loading,
                error,
                not_found,
                middleware,
            });
        }
    }
    detect_conflicts(&routes)?;
    routes.sort_by(compare_routes);
    Ok(RouteTable { routes })
}

fn normalize_path(raw: &str) -> Result<String, RouteError> {
    let normalized = raw.replace('\\', "/");
    let trimmed = normalized.trim_start_matches("./").trim_start_matches('/');
    let mut parts = Vec::new();
    for part in trimmed.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            return Err(RouteError::InvalidSegment {
                path: raw.to_owned(),
                segment: part.to_owned(),
                reason: "path traversal is not allowed",
            });
        }
        parts.push(part);
    }
    Ok(parts.join("/"))
}

fn build_segments(dir: &[String], file: &str) -> Result<Vec<Segment>, RouteError> {
    let mut segments = Vec::new();
    for raw in dir {
        if raw.starts_with('(') && raw.ends_with(')') {
            let name = &raw[1..raw.len() - 1];
            if !is_param_name(name) {
                return Err(RouteError::InvalidSegment {
                    path: file.to_owned(),
                    segment: raw.clone(),
                    reason: "group names must be lowercase letters, digits or underscore",
                });
            }
            continue;
        }
        segments.push(parse_segment(raw, file)?);
    }
    Ok(segments)
}

fn parse_segment(raw: &str, file: &str) -> Result<Segment, RouteError> {
    if raw.starts_with('[') && raw.ends_with(']') {
        let inner = &raw[1..raw.len() - 1];
        let (name, catch_all) = match inner.strip_prefix("...") {
            Some(rest) => (rest, true),
            None => (inner, false),
        };
        if !is_param_name(name) {
            return Err(RouteError::InvalidSegment {
                path: file.to_owned(),
                segment: raw.to_owned(),
                reason: "parameter names must be lowercase letters, digits or underscore",
            });
        }
        if catch_all {
            return Ok(Segment::CatchAll(name.to_owned()));
        }
        return Ok(Segment::Dynamic(name.to_owned()));
    }
    if !is_static_name(raw) {
        return Err(RouteError::InvalidSegment {
            path: file.to_owned(),
            segment: raw.to_owned(),
            reason: "static segments must be lowercase letters, digits, hyphen, underscore or dot",
        });
    }
    Ok(Segment::Static(raw.to_owned()))
}

fn is_param_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn is_static_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '-' | '.'))
}

fn pattern_of(segments: &[Segment]) -> String {
    if segments.is_empty() {
        return "/".to_owned();
    }
    let body = segments
        .iter()
        .map(Segment::pattern)
        .collect::<Vec<_>>()
        .join("/");
    format!("/{body}")
}

fn join_entry(dir: &[String], file: &str) -> String {
    if dir.is_empty() {
        return file.to_owned();
    }
    format!("{}/{file}", dir.join("/"))
}

type Chain = (
    Vec<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Vec<String>,
);

fn chain_files(dirs: &BTreeMap<Vec<String>, DirFiles>, target: &[String]) -> Chain {
    let mut layouts = Vec::new();
    let mut middleware = Vec::new();
    let mut loading = None;
    let mut error = None;
    let mut not_found = None;
    for depth in 0..=target.len() {
        let prefix: Vec<String> = target[..depth].to_vec();
        let Some(info) = dirs.get(&prefix) else {
            continue;
        };
        if info.layout {
            layouts.push(join_entry(&prefix, LAYOUT_FILE));
        }
        if info.middleware {
            middleware.push(join_entry(&prefix, MIDDLEWARE_FILE));
        }
        if info.loading {
            loading = Some(join_entry(&prefix, LOADING_FILE));
        }
        if info.error {
            error = Some(join_entry(&prefix, ERROR_FILE));
        }
        if info.not_found {
            not_found = Some(join_entry(&prefix, NOT_FOUND_FILE));
        }
    }
    (layouts, loading, error, not_found, middleware)
}

fn detect_conflicts(routes: &[Route]) -> Result<(), RouteError> {
    let mut seen: BTreeMap<String, &Route> = BTreeMap::new();
    for route in routes {
        let shape = route
            .segments
            .iter()
            .map(Segment::shape)
            .collect::<Vec<_>>()
            .join("/");
        if let Some(first) = seen.get(&shape) {
            return Err(RouteError::Conflict {
                pattern: route.pattern.clone(),
                first: first.file.clone(),
                second: route.file.clone(),
            });
        }
        seen.insert(shape, route);
    }
    Ok(())
}

fn compare_routes(left: &Route, right: &Route) -> Ordering {
    let max_len = left.segments.len().max(right.segments.len());
    for index in 0..max_len {
        let left_rank = left.segments.get(index).map_or(0, Segment::rank);
        let right_rank = right.segments.get(index).map_or(0, Segment::rank);
        let ordering = left_rank.cmp(&right_rank);
        if ordering != Ordering::Equal {
            return ordering;
        }
    }
    left.pattern.cmp(&right.pattern)
}
