//! The `ayas` command line: `new`, `dev` and `build`.

mod assets;
mod build;
mod config;
mod css;
mod dev;
mod generate;
mod scaffold;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result, bail};

const USAGE: &str = "\
usage: ayas <command> [options]

commands:
  new <name>               scaffold a new project in ./<name>
  dev [--port N] [--host H]  compile CSS, build and run the app, restart on changes
  build [--release]        compile CSS and cargo build the project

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
    let name = args.first().context("usage: ayas new <name>")?;
    let root = std::env::current_dir().context("failed to read the current directory")?;
    let dir = scaffold::create_project(&root, name, &facade_path())?;
    println!("created {}", dir.display());
    println!("next: cd {name} && ayas dev");
    Ok(())
}

fn command_dev(args: &[String]) -> Result<()> {
    let (port, host) = parse_dev_args(args)?;
    let root = std::env::current_dir().context("failed to read the current directory")?;
    dev::run(&root, port, host)
}

fn command_build(args: &[String]) -> Result<()> {
    let release = args.iter().any(|arg| arg == "--release");
    let root = std::env::current_dir().context("failed to read the current directory")?;
    build::run(&root, release)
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

fn facade_path() -> PathBuf {
    if let Ok(explicit) = std::env::var("AYAS_FACADE_PATH") {
        return PathBuf::from(explicit);
    }
    let local = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ayas");
    local.canonicalize().unwrap_or(local)
}
