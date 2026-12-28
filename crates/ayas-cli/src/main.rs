//! The `ayas` command line: `new`, `dev` and `build`.

mod scaffold;
mod todo_template;

use std::process::ExitCode;

use anyhow::{Context, Result, bail};

const USAGE: &str = "\
usage: ayas <command> [options]

commands:
  new <name> [--template hello|blog|todo]  scaffold a new project in ./<name>
  dev [--port N] [--host H]  compile CSS, build and run the app, restart on changes
  build [--release] [--report json|PATH]  compile and build the project
  doctor [--json] [--why CRATE]  report project disk usage
  clean [--all] [--older-than SPEC] [--cache]  remove generated files (--all excludes the global cache; add --cache)
  agent init|status|log|off  manage the read-only agent surface
  mcp  run the stdio MCP bridge
  docs [topic]  read bundled Ayas documentation
  explain <code>  explain an Ayas or Rust diagnostic

options:
  -V, --version            print the version
  -h, --help               print this help
";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::from(1)
        }
    }
}

fn run() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = args.first().map(String::as_str) else {
        print!("{USAGE}");
        return Ok(());
    };
    match command {
        "new" => command_new(&args[1..]),
        "dev" => command_dev(&args[1..]),
        "build" => command_build(&args[1..]),
        "doctor" => command_doctor(&args[1..]),
        "clean" => command_clean(&args[1..]),
        "agent" => command_agent(&args[1..]),
        "mcp" => {
            if !args[1..].is_empty() {
                bail!("usage: ayas mcp");
            }
            let root = std::env::current_dir().context("failed to read the current directory")?;
            ayas_mcp::stdio::run(&root).context("MCP stdio server failed")
        }
        "docs" => command_docs(&args[1..]),
        "explain" => command_explain(&args[1..]),
        "--version" | "-V" => {
            println!("ayas {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "--help" | "-h" | "help" => {
            print!("{USAGE}");
            Ok(())
        }
        other => bail!("unknown command `{other}`; run `ayas --help`"),
    }
}

fn command_new(args: &[String]) -> Result<()> {
    let mut name = None;
    let mut template = scaffold::Template::Hello;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--template" => {
                let value = iter.next().context("--template needs a value")?;
                template =
                    scaffold::Template::parse(value).map_err(|message| anyhow::anyhow!(message))?;
            }
            other if other.starts_with("--") => bail!("unknown new option `{other}`"),
            other => {
                if name.is_some() {
                    bail!("unexpected argument `{other}`");
                }
                name = Some(other.to_owned());
            }
        }
    }
    let name = name.context("usage: ayas new <name> [--template hello|blog]")?;
    let root = std::env::current_dir().context("failed to read the current directory")?;
    let dir = scaffold::create_project(&root, &name, &ayas_dev::paths::facade_path(), template)?;
    println!("created {}", dir.display());
    println!("next: cd {name} && ayas dev");
    Ok(())
}

fn command_dev(args: &[String]) -> Result<()> {
    let (port, host) = parse_dev_args(args)?;
    let root = std::env::current_dir().context("failed to read the current directory")?;
    ayas_dev::dev::run(&root, port, host)
}

fn command_build(args: &[String]) -> Result<()> {
    let mut release = false;
    let mut report = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--release" => release = true,
            "--report" => report = Some(iter.next().context("--report needs a value")?.as_str()),
            other => bail!("unknown build option `{other}`"),
        }
    }
    let root = std::env::current_dir().context("failed to read the current directory")?;
    ayas_dev::build::run(&root, release, report)
}

fn command_doctor(args: &[String]) -> Result<()> {
    let mut json = false;
    let mut why = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--json" => json = true,
            "--why" => why = Some(iter.next().context("--why needs a crate name")?.as_str()),
            other => bail!("unknown doctor option `{other}`"),
        }
    }
    let root = std::env::current_dir().context("failed to read the current directory")?;
    if let Some(name) = why {
        print!("{}", ayas_dev::doctor::render_why(&root, name));
        return Ok(());
    }
    let config = ayas_dev::config::Config::load(&root)?;
    let cache = cache_root()?;
    let report = ayas_dev::doctor::collect_report(
        &root,
        &cache,
        config.budget.max_mb,
        config.budget.warn_mb,
    );
    if json {
        println!("{}", serde_json::to_string(&report)?);
    } else {
        print!("{}", ayas_dev::doctor::render_human(&report));
    }
    Ok(())
}

fn command_clean(args: &[String]) -> Result<()> {
    let mut all = false;
    let mut older_than = None;
    let mut cache = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--all" => all = true,
            "--cache" => cache = true,
            "--older-than" => {
                older_than = Some(
                    ayas_dev::clean::parse_duration(
                        iter.next().context("--older-than needs a duration")?,
                    )
                    .map_err(anyhow::Error::msg)?,
                )
            }
            other => bail!("unknown clean option `{other}`"),
        }
    }
    if !all && older_than.is_none() && !cache {
        bail!("usage: ayas clean [--all] [--older-than SPEC] [--cache]");
    }
    let root = std::env::current_dir().context("failed to read the current directory")?;
    let cache_root = cache_root()?;
    let result = ayas_dev::clean::clean_project(&root, all, older_than, Some(&cache_root), cache)
        .map_err(anyhow::Error::msg)?;
    if all || older_than.is_some() {
        println!("scope: project outputs target, .ayas (global cache untouched; add --cache)");
    }
    if cache {
        println!("scope: cache {}", cache_root.display());
    }
    println!(
        "freed {} bytes in {} files ({:.1} MB)",
        result.freed_bytes,
        result.removed_files,
        result.freed_bytes as f64 / 1_048_576.0
    );
    for failure in &result.failures {
        eprintln!("failed: {failure}");
    }
    if !result.failures.is_empty() {
        bail!("clean completed with {} failure(s)", result.failures.len());
    }
    Ok(())
}

fn command_docs(args: &[String]) -> Result<()> {
    match args {
        [] => print!("{}", ayas_mcp::docs::index()),
        [topic] => match ayas_mcp::docs::topic(topic) {
            Some(text) => print!("{text}"),
            None => bail!(
                "unknown docs topic `{topic}`; valid topics: {}",
                ayas_mcp::docs::topics()
                    .iter()
                    .map(|(name, _)| *name)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        },
        _ => bail!("usage: ayas docs [topic]"),
    }
    Ok(())
}

fn command_explain(args: &[String]) -> Result<()> {
    let [code] = args else {
        bail!("usage: ayas explain <code>");
    };
    let explanation = ayas_mcp::docs::explain(code)
        .ok_or_else(|| anyhow::anyhow!("unknown diagnostic code `{code}`"))?;
    println!(
        "code: {}\nCause: {}\nFixes:",
        explanation.code, explanation.cause
    );
    for fix in explanation.fixes {
        println!("  - {fix}");
    }
    println!("Learn more: {}", explanation.learn_more);
    Ok(())
}

fn command_agent(args: &[String]) -> Result<()> {
    let [action] = args else {
        bail!("usage: ayas agent init|status|log|off");
    };
    let root = std::env::current_dir().context("failed to read the current directory")?;
    let output = match action.as_str() {
        "init" => ayas_mcp::agent::init(
            &root,
            &std::env::current_exe().context("failed to locate ayas executable")?,
        )
        .map_err(anyhow::Error::msg)?,
        "status" => ayas_mcp::agent::status(&root),
        "log" => ayas_mcp::agent::log(&root),
        "off" => ayas_mcp::agent::off(&root).map_err(anyhow::Error::msg)?,
        _ => bail!("unknown agent action `{action}`; usage: ayas agent init|status|log|off"),
    };
    println!("{output}");
    Ok(())
}

fn cache_root() -> Result<std::path::PathBuf> {
    if let Some(path) = std::env::var_os("AYAS_CACHE_DIR") {
        return Ok(path.into());
    }
    let home = std::env::var_os("HOME").context("HOME is not set; set AYAS_CACHE_DIR")?;
    Ok(std::path::PathBuf::from(home).join(".ayas/cache"))
}

fn parse_dev_args(args: &[String]) -> Result<(Option<u16>, Option<String>)> {
    let mut port = None;
    let mut host = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--port" => {
                let value = iter.next().context("--port needs a number")?;
                port = Some(value.parse::<u16>().context("--port expects a number")?);
            }
            "--host" => {
                host = Some(iter.next().context("--host needs a value")?.clone());
            }
            other => bail!("unknown dev option `{other}`"),
        }
    }
    Ok((port, host))
}
