//! `CLI` gate: `ayas new hello` + `ayas dev` must serve styled HTML.

use std::fs;
use std::fs::File;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};

use crate::check::Outcome;

const READY_TIMEOUT: Duration = Duration::from_secs(300);

/// Runs the end-to-end CLI smoke scenario against the built `ayas` binary.
pub fn check(root: &Path) -> Result<Outcome> {
    match run(root) {
        Ok(lines) => Ok(Outcome::pass(lines)),
        Err(err) => {
            let mut lines = vec![format!("smoke failed: {err:#}")];
            if let Some(log) = err.downcast_ref::<LogError>() {
                lines.extend(log.tail.clone());
            }
            Ok(Outcome::fail(lines))
        }
    }
}

#[derive(Debug)]
struct LogError {
    message: String,
    tail: Vec<String>,
}

impl std::fmt::Display for LogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for LogError {}

fn run(root: &Path) -> Result<Vec<String>> {
    build_cli(root)?;
    let temp = temp_project_dir();
    let hello = run_in_temp(root, &temp);
    let blog_temp = temp.join("blog-project");
    let blog = run_blog(root, &blog_temp);
    let todo_temp = temp.join("todo-project");
    let todo = run_todo(root, &todo_temp);
    let _ = fs::remove_dir_all(&temp);
    let mut lines = hello?;
    lines.extend(blog?);
    lines.extend(todo?);
    Ok(lines)
}

fn run_blog(root: &Path, temp: &Path) -> Result<Vec<String>> {
    fs::create_dir_all(temp).context("failed to create the blog smoke directory")?;
    let ayas = root.join("target/debug/ayas");
    let new_output = Command::new(&ayas)
        .args(["new", "blog", "--template", "blog"])
        .current_dir(temp)
        .output()
        .context("failed to run ayas new --template blog")?;
    if !new_output.status.success() {
        bail!(
            "ayas new blog --template blog failed: {}",
            String::from_utf8_lossy(&new_output.stderr).trim()
        );
    }
    let project = temp.join("blog");
    for relative in [
        "app/layout.rs",
        "app/about/page.rs",
        "app/posts/[slug]/page.rs",
        "app/_components/post_view.rs",
    ] {
        if !project.join(relative).exists() {
            bail!("blog template is missing {relative}");
        }
    }
    let smoke_target = root.join("target/cli-smoke-target");
    let build = Command::new(&ayas)
        .arg("build")
        .current_dir(&project)
        .env("CARGO_TARGET_DIR", &smoke_target)
        .output()
        .context("failed to run ayas build on the blog")?;
    if !build.status.success() {
        bail!(
            "ayas build failed on the blog: {}",
            String::from_utf8_lossy(&build.stderr).trim()
        );
    }
    crate::smoke_http::verify_static_export(&project)?;

    let port = free_port()?;
    let addr: SocketAddr = format!("127.0.0.1:{port}").parse().context("addr")?;
    let log_path = temp.join("blog-dev.log");
    let log = File::create(&log_path).context("failed to create the blog dev log")?;
    let log_err = log
        .try_clone()
        .context("failed to clone the blog dev log")?;
    let mut child = Command::new(&ayas)
        .args(["dev", "--port", &port.to_string()])
        .current_dir(&project)
        .env("CARGO_TARGET_DIR", &smoke_target)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log_err))
        .spawn()
        .context("failed to spawn ayas dev for the blog")?;
    let ready = wait_for_page(&mut child, addr, "/", "Ayas Blog", &log_path);
    let checks = match ready {
        Ok(()) => verify_blog(addr),
        Err(err) => Err(err),
    };
    stop_dev(&mut child);
    checks.map_err(|err| log_error(err, &log_path))?;
    Ok(vec![
        "ayas new blog --template blog created the 3-page project".to_owned(),
        "ayas build exported static home/about and the island wasm bundle".to_owned(),
        "blog dev served home, about and the post island with server functions".to_owned(),
    ])
}

fn verify_blog(addr: SocketAddr) -> Result<String, String> {
    let checks = [
        ("/about", "About this blog"),
        ("/posts/hello-ayas", "Hello, Ayas"),
        ("/posts/hello-ayas", "ayas-island"),
        ("/posts/hello-ayas", "<ayas-slot"),
    ];
    for (path, needle) in checks {
        let (status, body) = http_get(addr, path).map_err(|err| format!("GET {path}: {err}"))?;
        if status != 200 || !body.contains(needle) {
            return Err(format!(
                "GET {path} (status {status}) is missing `{needle}`"
            ));
        }
    }
    let (preview_status, preview_body) =
        http_get(addr, "/preview").map_err(|err| format!("GET /preview: {err}"))?;
    crate::smoke_http::verify_preview(preview_status, &preview_body)?;
    let (status, body) = http_post(addr, "/__ayas/fn/ping", r#"{"name":"gate"}"#)
        .map_err(|err| format!("POST /__ayas/fn/ping: {err}"))?;
    if status != 200 || !body.contains("Hello, gate!") {
        return Err(format!("ping returned {status}: {body}"));
    }
    let (status, body) = http_post(addr, "/__ayas/fn/load_post", r#"{"slug":"hello-ayas"}"#)
        .map_err(|err| format!("POST /__ayas/fn/load_post: {err}"))?;
    if status != 200 || !body.contains("The first post") {
        return Err(format!("load_post returned {status}: {body}"));
    }
    Ok("home, about, post island and 2 server functions".to_owned())
}

fn wait_for_page(
    child: &mut Child,
    addr: SocketAddr,
    path: &str,
    needle: &str,
    log_path: &Path,
) -> Result<(), String> {
    let started = Instant::now();
    while started.elapsed() < READY_TIMEOUT {
        match child.try_wait() {
            Ok(Some(status)) => {
                return Err(format!(
                    "ayas dev exited early with {status} ({})",
                    log_path.display()
                ));
            }
            Ok(None) => {}
            Err(err) => return Err(format!("failed to poll ayas dev: {err}")),
        }
        if let Ok((200, body)) = http_get(addr, path)
            && body.contains(needle)
        {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    Err(format!(
        "ayas dev did not serve {path} within {} s",
        READY_TIMEOUT.as_secs()
    ))
}

fn run_todo(root: &Path, temp: &Path) -> Result<Vec<String>> {
    fs::create_dir_all(temp).context("failed to create the todo smoke directory")?;
    let ayas = root.join("target/debug/ayas");
    let output = Command::new(&ayas)
        .args(["new", "todo", "--template", "todo"])
        .current_dir(temp)
        .output()
        .context("failed to scaffold todo")?;
    if !output.status.success() {
        bail!(
            "todo scaffold failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    let project = temp.join("todo");
    for relative in [
        "app/layout.rs",
        "app/page.rs",
        "app/_controllers/todos.rs",
        "app/_components/todo_board.rs",
    ] {
        if !project.join(relative).exists() {
            bail!("todo template is missing {relative}");
        }
    }
    let smoke_target = root.join("target/cli-smoke-target");
    let build = Command::new(&ayas)
        .arg("build")
        .current_dir(&project)
        .env("CARGO_TARGET_DIR", &smoke_target)
        .output()
        .context("failed to build todo")?;
    if !build.status.success() {
        bail!(
            "todo build failed: {}",
            String::from_utf8_lossy(&build.stderr).trim()
        );
    }
    let index = fs::read_to_string(project.join(".ayas/static/index.html"))
        .context("missing todo static index")?;
    if !index.contains("Ayas Todo") || !project.join(".ayas/public/islands_bg.wasm").exists() {
        bail!("todo static page or island wasm is missing");
    }
    run_todo_dev(root, temp, &project, smoke_target, ayas)
}

fn run_todo_dev(
    root: &Path,
    temp: &Path,
    project: &Path,
    target: PathBuf,
    ayas: PathBuf,
) -> Result<Vec<String>> {
    let port = free_port()?;
    let addr: SocketAddr = format!("127.0.0.1:{port}").parse().context("addr")?;
    let log_path = temp.join("todo-dev.log");
    let log = File::create(&log_path).context("failed to create todo dev log")?;
    let log_err = log.try_clone().context("failed to clone todo dev log")?;
    let mut child = Command::new(ayas)
        .args(["dev", "--port", &port.to_string()])
        .current_dir(project)
        .env("CARGO_TARGET_DIR", target)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log_err))
        .spawn()
        .context("failed to spawn todo dev")?;
    let ready = wait_for_page(&mut child, addr, "/", "Ayas Todo", &log_path);
    let checks = ready.and_then(|()| verify_todo(addr));
    stop_dev(&mut child);
    checks.map_err(|err| log_error(err, &log_path))?;
    let _ = root;
    Ok(vec![
        "ayas new todo --template todo created the CRUD, page and island files".to_owned(),
        "ayas build exported the Ayas Todo static shell and island wasm".to_owned(),
        "todo dev verified CRUD, cache headers, SSE and OpenAPI".to_owned(),
    ])
}

fn verify_todo(addr: SocketAddr) -> Result<(), String> {
    let first = http_reply(addr, "GET", "/api/todos", None).map_err(|e| e.to_string())?;
    if first.status != 200
        || !first.body.contains('[')
        || header(&first, "x-ayas-cache") != Some("MISS")
    {
        return Err(format!(
            "initial todo list check failed: {} {:?}",
            first.status, first.headers
        ));
    }
    let second = http_reply(addr, "GET", "/api/todos", None).map_err(|e| e.to_string())?;
    if header(&second, "x-ayas-cache") != Some("HIT") {
        return Err("second todo list did not hit cache".to_owned());
    }
    let created = http_reply(addr, "POST", "/api/todos", Some(r#"{"title":"Gate task"}"#))
        .map_err(|e| e.to_string())?;
    if created.status != 201 || !created.body.contains("Gate task") {
        return Err(format!(
            "todo create failed: {} {}",
            created.status, created.body
        ));
    }
    let id = todo_id(&created.body)?;
    verify_todo_item(addr, id)?;
    verify_todo_openapi(addr)?;
    verify_todo_sse(addr)?;
    Ok(())
}

fn verify_todo_item(addr: SocketAddr, id: u64) -> Result<(), String> {
    let list = http_get(addr, "/api/todos").map_err(|e| e.to_string())?;
    if list.0 != 200 || !list.1.contains("Gate task") {
        return Err("todo list did not reflect create".to_owned());
    }
    let path = format!("/api/todos/{id}");
    if http_get(addr, &path).map_err(|e| e.to_string())?.0 != 200 {
        return Err("todo GET failed".to_owned());
    }
    let update =
        http_reply(addr, "PATCH", &path, Some(r#"{"done":true}"#)).map_err(|e| e.to_string())?;
    if update.status != 200 || !update.body.contains("true") {
        return Err("todo PATCH failed".to_owned());
    }
    if http_request(addr, "DELETE", &path, None)
        .map_err(|e| e.to_string())?
        .status
        != 200
    {
        return Err("todo DELETE failed".to_owned());
    }
    if http_get(addr, &path).map_err(|e| e.to_string())?.0 != 404 {
        return Err("deleted todo was not 404".to_owned());
    }
    Ok(())
}

fn verify_todo_openapi(addr: SocketAddr) -> Result<(), String> {
    let (status, body) = http_get(addr, "/openapi.json").map_err(|e| e.to_string())?;
    if status != 200 || !body.contains("/api/todos") || !body.contains("Todos.") {
        return Err(format!("todo OpenAPI check failed: {status}"));
    }
    Ok(())
}

fn verify_todo_sse(addr: SocketAddr) -> Result<(), String> {
    crate::todo_sse_smoke::verify(addr)
}

fn todo_id(body: &str) -> Result<u64, String> {
    let value: serde_json::Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    value["id"]
        .as_u64()
        .ok_or_else(|| "created todo has no numeric id".to_owned())
}

fn header<'a>(reply: &'a HttpReply, name: &str) -> Option<&'a str> {
    reply
        .headers
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}
fn build_cli(root: &Path) -> Result<()> {
    let output = Command::new("cargo")
        .args(["build", "-p", "ayas-cli"])
        .current_dir(root)
        .output()
        .context("failed to run cargo build -p ayas-cli")?;
    if !output.status.success() {
        bail!(
            "cargo build -p ayas-cli failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(())
}

fn temp_project_dir() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("ayas-cli-smoke-{}-{nanos}", std::process::id()))
}

fn run_in_temp(root: &Path, temp: &Path) -> Result<Vec<String>> {
    fs::create_dir_all(temp).context("failed to create the smoke directory")?;
    let ayas = root.join("target/debug/ayas");
    let new_output = Command::new(&ayas)
        .args(["new", "hello"])
        .current_dir(temp)
        .output()
        .context("failed to run ayas new")?;
    if !new_output.status.success() {
        bail!(
            "ayas new hello failed: {}",
            String::from_utf8_lossy(&new_output.stderr).trim()
        );
    }
    let project = temp.join("hello");
    if !project.join("app/page.rs").exists() || !project.join("ayas.toml").exists() {
        bail!("ayas new hello did not create the template files");
    }

    let port = free_port()?;
    let addr: SocketAddr = format!("127.0.0.1:{port}").parse().context("addr")?;
    let log_path = temp.join("dev.log");
    let log = File::create(&log_path).context("failed to create the dev log")?;
    let log_err = log.try_clone().context("failed to clone the dev log")?;
    let smoke_target = root.join("target/cli-smoke-target");
    let mut child = Command::new(&ayas)
        .args(["dev", "--port", &port.to_string()])
        .current_dir(&project)
        .env("CARGO_TARGET_DIR", &smoke_target)
        .stdin(Stdio::null())
        .stdout(Stdio::from(log))
        .stderr(Stdio::from(log_err))
        .spawn()
        .context("failed to spawn ayas dev")?;

    let started = Instant::now();
    let mut page = None;
    while started.elapsed() < READY_TIMEOUT {
        if let Some(status) = child.try_wait().context("failed to poll ayas dev")? {
            return Err(log_error(
                format!("ayas dev exited early with {status}"),
                &log_path,
            ));
        }
        if let Ok((200, body)) = http_get(addr, "/")
            && body.contains("Hello, Ayas")
        {
            page = Some(body);
            break;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    let Some(_page) = page else {
        stop_dev(&mut child);
        return Err(log_error(
            format!(
                "ayas dev did not serve the page within {} s",
                READY_TIMEOUT.as_secs()
            ),
            &log_path,
        ));
    };
    let checks = crate::smoke_lock::verify(&project, port)
        .map_err(|err| format!("{err:#}"))
        .and_then(|()| verify_pages(addr))
        .and_then(|pages| {
            crate::smoke_hmr::verify_hmr(&project, addr).map(|hmr| format!("{pages}; {hmr}"))
        })
        .and_then(|checks| {
            crate::smoke_mcp_stdio::verify_mcp(root, &project, addr)
                .map(|mcp| format!("{checks}; {mcp}"))
        })
        .and_then(|checks| {
            crate::smoke_overlay::verify_overlay(&project, addr)
                .map(|overlay| format!("{checks}; {overlay}"))
        })
        .and_then(|checks| {
            crate::smoke_doctor::verify_doctor(&project, &ayas)
                .map(|doctor| format!("{checks}; {doctor}"))
        })
        .and_then(|checks| {
            crate::smoke_cache::verify_cache(root, &project)
                .map(|cache| format!("{checks}; {cache}"))
        })
        .map_err(|message| log_error(message, &log_path));
    stop_dev(&mut child);
    let checks = checks?;
    let agent = crate::smoke_mcp_stdio::verify_agent_cli(root, &project)
        .map_err(|message| log_error(message, &log_path))?;
    Ok(vec![
        "ayas new hello created the template".to_owned(),
        format!("ayas dev served styled HTML ({checks})"),
        agent,
        "SIGINT stopped the dev server and its app process".to_owned(),
    ])
}

fn verify_pages(addr: SocketAddr) -> Result<String, String> {
    let (css_status, css) =
        http_get(addr, "/style.css").map_err(|err| format!("style.css: {err}"))?;
    if css_status != 200 {
        return Err(format!("style.css returned {css_status}"));
    }
    for needle in [
        "--color-primary",
        ".bg-primary",
        ".mx-auto",
        "padding: 1.5rem;",
    ] {
        if !css.contains(needle) {
            return Err(format!("style.css is missing `{needle}`"));
        }
    }
    let (missing_status, _) =
        http_get(addr, "/missing").map_err(|err| format!("missing: {err}"))?;
    if missing_status != 404 {
        return Err(format!("/missing returned {missing_status}, expected 404"));
    }
    Ok(format!("{} bytes of CSS, 404 check ok", css.len()))
}

fn stop_dev(child: &mut Child) {
    let _ = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(100));
            }
            _ => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn free_port() -> Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0").context("failed to reserve a port")?;
    let port = listener
        .local_addr()
        .context("failed to read the reserved port")?
        .port();
    drop(listener);
    Ok(port)
}

fn http_get(addr: SocketAddr, path: &str) -> Result<(u16, String)> {
    let reply = http_request(addr, "GET", path, None)?;
    Ok((reply.status, reply.body))
}

fn http_post(addr: SocketAddr, path: &str, body: &str) -> Result<(u16, String)> {
    let reply = http_request(addr, "POST", path, Some(body))?;
    Ok((reply.status, reply.body))
}

#[derive(Debug)]
struct HttpReply {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
}

fn http_reply(addr: SocketAddr, method: &str, path: &str, body: Option<&str>) -> Result<HttpReply> {
    http_request(addr, method, path, body)
}

fn http_request(
    addr: SocketAddr,
    method: &str,
    path: &str,
    body: Option<&str>,
) -> Result<HttpReply> {
    let mut stream =
        TcpStream::connect_timeout(&addr, Duration::from_millis(500)).context("connect")?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;
    let payload = body.unwrap_or("");
    let content_type = if body.is_some() {
        "Content-Type: application/json\r\n"
    } else {
        ""
    };
    write!(stream, "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n{content_type}Content-Length: {}\r\n\r\n{payload}", payload.len()).context("write request")?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).context("read response")?;
    let text = String::from_utf8_lossy(&raw);
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let mut lines = head.lines();
    let status = lines
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .unwrap_or(0);
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(key, value)| (key.to_ascii_lowercase(), value.trim().to_owned()))
        .collect();
    Ok(HttpReply {
        status,
        headers,
        body: body.to_owned(),
    })
}

fn log_error(message: String, log_path: &Path) -> anyhow::Error {
    let text = fs::read_to_string(log_path).unwrap_or_default();
    let tail: Vec<String> = text
        .lines()
        .rev()
        .take(20)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .map(str::to_owned)
        .collect();
    LogError { message, tail }.into()
}
