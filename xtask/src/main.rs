//! Ayas workspace tasks: `cargo xtask ci`, `check-deps` and `check-size`.

mod check;
mod ci;
mod cli_smoke;
mod cli_smoke_process;
mod deps;
mod islands;
mod report;
mod schema;
mod size;
mod smoke_cache;
mod smoke_doctor;
mod smoke_hmr;
mod smoke_http;
mod smoke_lock;
mod smoke_mcp;
mod smoke_mcp_stdio;
mod smoke_overlay;
mod todo_sse_smoke;
mod walk;
mod workspace;

use std::process::ExitCode;

use anyhow::{Result, bail};

const USAGE: &str = "\
usage: cargo xtask <command> [options]

commands:
  ci [--quick] [--report <path>]  run the CI gates and optionally write a JSON report
  check-deps                      check the crate layer law
  check-size                      check the 600-line file limit
  gen-schema [--check]            regenerate the ayas-elements tables, or check them
";

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(err) => {
            eprintln!("xtask: {err:#}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<bool> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = args.first().map(String::as_str) else {
        print!("{USAGE}");
        return Ok(false);
    };
    match command {
        "ci" => ci::run_cli(&args[1..]),
        "check-deps" => run_standalone("DEPS", &deps::check_workspace),
        "check-size" => run_standalone("SIZE", &size::check_workspace),
        "gen-schema" => run_gen_schema(&args[1..]),
        "-h" | "--help" | "help" => {
            print!("{USAGE}");
            Ok(true)
        }
        other => bail!("unknown command `{other}` (try `cargo xtask --help`)"),
    }
}

fn run_standalone(
    name: &str,
    check: &dyn Fn(&std::path::Path) -> Result<check::Outcome>,
) -> Result<bool> {
    let root = workspace::root()?;
    let outcome = check(&root)?;
    ci::print_outcome(name, &outcome);
    Ok(outcome.ok)
}

fn run_gen_schema(args: &[String]) -> Result<bool> {
    let check = match args {
        [] => false,
        [flag] if flag == "--check" => true,
        _ => bail!("usage: cargo xtask gen-schema [--check]"),
    };
    let root = workspace::root()?;
    if check {
        let outcome = schema::check(&root)?;
        ci::print_outcome("SCHEMA", &outcome);
        Ok(outcome.ok)
    } else {
        for file in schema::generate(&root)? {
            let relative = file.strip_prefix(&root).unwrap_or(&file);
            println!("wrote {}", relative.display());
        }
        Ok(true)
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    /// Self-cleaning temporary directory for a gate fixture.
    pub struct TempDir {
        pub path: PathBuf,
    }

    impl TempDir {
        pub fn new(tag: &str) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let path = std::env::temp_dir().join(format!(
                "ayas-xtask-{tag}-{}-{nanos}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&path).expect("create temp fixture");
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    pub fn write(path: &Path, content: &str) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create fixture dir");
        }
        std::fs::write(path, content).expect("write fixture file");
    }
}
