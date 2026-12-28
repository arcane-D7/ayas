//! Read-only agent tools backed by the live development project.

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};

use crate::config::Config;
use crate::hmr::HmrStatus;

/// Inputs shared by a running development agent provider.
pub struct ProviderContext {
    /// Project root directory.
    pub root: PathBuf,
    /// Loaded Ayas project settings.
    pub config: Config,
    /// Development server host.
    pub host: String,
    /// Development server port.
    pub port: u16,
    /// Shared bound HMR/MCP port.
    pub hmr_port: Arc<AtomicU16>,
    /// Shared development log ring.
    pub logs: Arc<Mutex<VecDeque<String>>>,
    /// Shared HMR build status.
    pub status: Arc<Mutex<HmrStatus>>,
}
/// Agent tool provider for one running Ayas development project.
pub struct DevAgentProvider {
    root: PathBuf,
    css_path: PathBuf,
    name: String,
    app_dir: String,
    host: String,
    port: u16,
    hmr_port: Arc<AtomicU16>,
    logs: Arc<Mutex<VecDeque<String>>>,
    status: Arc<Mutex<HmrStatus>>,
}

impl DevAgentProvider {
    /// Creates a provider with shared live status and log sources.
    pub fn new(context: ProviderContext) -> Self {
        let ProviderContext {
            root,
            config,
            host,
            port,
            hmr_port,
            logs,
            status,
        } = context;
        let css_path = root.join(&config.css);
        Self {
            root,
            css_path,
            name: config.name,
            app_dir: config.app_dir,
            host,
            port,
            hmr_port,
            logs,
            status,
        }
    }

    fn status_json(&self) -> Result<Value, String> {
        let status = self
            .status
            .lock()
            .map_err(|_| "HMR status lock poisoned".to_owned())?;
        Ok(json!({"state":status.state,"errors":status.errors,"warnings":status.warnings}))
    }

    fn routes(&self) -> Vec<Value> {
        let base = self.root.join(&self.app_dir);
        let mut files = Vec::new();
        walk(&base, &base, &mut files);
        files.sort();
        let mut routes = Vec::new();
        for file in files {
            if let Some((kind, path)) = route_for_file(&base, &file) {
                routes.push(json!({"path":path,"kind":kind,"file":relative(&self.root, &file)}));
            }
            if file.extension().is_some_and(|ext| ext == "rs")
                && let Ok(text) = fs::read_to_string(&file)
            {
                for prefix in controller_paths(&text) {
                    routes.push(json!({"path":prefix,"kind":"controller","file":relative(&self.root, &file)}));
                }
            }
        }
        routes
    }

    fn request_insights(&self) -> Value {
        let host_header = format!("{}:{}", self.host, self.port);
        let result = ayas_mcp::client::get_json(self.port, &host_header, "/__ayas/insights");
        match result {
            Ok((200, _, body)) => match serde_json::from_str::<Value>(&body) {
                Ok(value) if value["entries"].is_array() && value["capacity"].is_number() => {
                    json!({"available":true,"entries":value["entries"],"capacity":value["capacity"]})
                }
                _ => json!({"available":false,"note":"invalid insights response"}),
            },
            Ok((status, _, _)) => {
                json!({"available":false,"note":format!("insights returned HTTP {status}")})
            }
            Err(_) => json!({"available":false,"note":"insights endpoint unavailable"}),
        }
    }

    /// Returns configured CSS design tokens, or an empty object when the file is missing.
    fn tokens(&self) -> Value {
        let Ok(text) = fs::read_to_string(&self.css_path) else {
            return json!({});
        };
        let mut result = serde_json::Map::new();
        for line in text.lines() {
            let Some((name, value)) = line
                .trim()
                .strip_prefix("--")
                .and_then(|line| line.split_once(':'))
            else {
                continue;
            };
            let value = value.trim().trim_end_matches(';').trim();
            if !value.is_empty() {
                result.insert(name.trim().to_owned(), json!(value));
            }
        }
        Value::Object(result)
    }
}

impl ayas_mcp::provider::AgentProvider for DevAgentProvider {
    fn call(&self, tool: &str, args: &Value) -> Result<Value, String> {
        match tool {
            "get_errors" => Ok(self.status_json()?["errors"].clone()),
            "get_compilation_issues" => {
                let status = self.status_json()?;
                Ok(json!({"errors":status["errors"],"warnings":status["warnings"]}))
            }
            "compile_route" => {
                let route = args.get("route").and_then(Value::as_str).unwrap_or("/");
                let known = self.routes().iter().any(|entry| entry["path"] == route);
                let status = self.status_json()?;
                Ok(json!({"route":route,"known":known,"state":status["state"]}))
            }
            "get_routes" => Ok(Value::Array(self.routes())),
            "get_logs" => Ok(json!(
                self.logs
                    .lock()
                    .map_err(|_| "dev log lock poisoned".to_owned())?
                    .iter()
                    .rev()
                    .take(200)
                    .rev()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n")
            )),
            "get_project_metadata" => {
                let stats = ayas_build::cache::stats();
                let routes = self.routes();
                Ok(
                    json!({"name":self.name,"app_dir":self.app_dir,"dev_host":self.host,"dev_port":self.port,"hmr_port":self.hmr_port.load(Ordering::Relaxed),"mcp_port":self.hmr_port.load(Ordering::Relaxed),"routes":routes.len(),"cache":{"entries":stats.entries,"bytes":stats.bytes}}),
                )
            }
            "get_component_catalog" => Ok(component_catalog()),
            "get_design_tokens" => Ok(self.tokens()),
            "get_cache_state" => {
                let stats = ayas_build::cache::stats();
                Ok(
                    json!({"root":ayas_build::cache::cache_root(),"quota_bytes":ayas_build::cache::default_quota_bytes(),"entries":stats.entries,"bytes":stats.bytes}),
                )
            }
            "get_request_insights" => Ok(self.request_insights()),
            _ => Err(format!("unknown tool `{tool}`")),
        }
    }
}

fn walk(base: &Path, dir: &Path, output: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.file_name().is_some_and(|name| {
            let name = name.to_string_lossy();
            name.starts_with('_') && name != "_controllers"
        }) {
            continue;
        }
        if path.is_dir() {
            walk(base, &path, output);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let _ = base;
            output.push(path);
        }
    }
}

fn route_for_file(base: &Path, file: &Path) -> Option<(&'static str, String)> {
    let name = file.file_name()?.to_str()?;
    let kind = match name {
        "page.rs" => "page",
        "route.rs" => "api",
        "layout.rs" => "layout",
        "middleware.rs" => "middleware",
        "not_found.rs" => "not_found",
        "loading.rs" => "loading",
        "error.rs" => "error",
        _ => return None,
    };
    let parent = file.parent()?.strip_prefix(base).ok()?;
    let segments = parent
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .filter(|segment| !(segment.starts_with('(') && segment.ends_with(')')))
        .collect::<Vec<_>>();
    let path = if segments.is_empty() {
        "/".to_owned()
    } else {
        format!("/{}", segments.join("/"))
    };
    Some((kind, path))
}

fn relative(root: &Path, file: &Path) -> String {
    file.strip_prefix(root)
        .unwrap_or(file)
        .to_string_lossy()
        .replace('\\', "/")
}

fn controller_paths(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|line| {
            let (_, tail) = line.split_once("#[controller(\"")?;
            let (path, _) = tail.split_once("\")")?;
            Some(path.to_owned())
        })
        .collect()
}

fn component_catalog() -> Value {
    json!([
        {"name":"dialog","parts":["Dialog","DialogTrigger","DialogContent"],"keyboard":"Escape closes; focus is contained","data_attributes":["data-state"]},
        {"name":"menu","parts":["Menu","MenuTrigger","MenuContent","MenuItem"],"keyboard":"Arrow keys navigate; Escape closes","data_attributes":["data-state","data-highlighted"]},
        {"name":"tabs","parts":["Tabs","TabList","Tab","TabPanel"],"keyboard":"Arrow keys move between tabs","data_attributes":["data-state","data-orientation"]},
        {"name":"tooltip","parts":["Tooltip","TooltipTrigger","TooltipContent"],"keyboard":"Focus and Escape supported","data_attributes":["data-state"]},
        {"name":"disclosure","parts":["Disclosure","DisclosureTrigger","DisclosurePanel"],"keyboard":"Enter and Space toggle","data_attributes":["data-state","data-disabled"]}
    ])
}
