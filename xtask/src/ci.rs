//! The `cargo xtask ci` gate runner.

use std::process::Command;
use std::time::Instant;

use anyhow::{Context, Result, bail};

use crate::check::Outcome;
use crate::report::{GateReport, Report, tail};
use crate::{cli_smoke, deps, islands, schema, size, workspace};

struct Options {
    quick: bool,
    report: Option<String>,
}

struct Step<'a> {
    program: &'a str,
    args: &'a [&'a str],
    envs: &'a [(&'a str, &'a str)],
}

const FMT: Step<'_> = Step {
    program: "cargo",
    args: &["fmt", "--all", "--check"],
    envs: &[],
};

const CLIPPY: Step<'_> = Step {
    program: "cargo",
    args: &[
        "clippy",
        "--workspace",
        "--all-targets",
        "--",
        "-D",
        "warnings",
    ],
    envs: &[],
};

const NEXTEST: Step<'_> = Step {
    program: "cargo",
    args: &["nextest", "run", "--workspace"],
    envs: &[],
};

const DOCTEST: Step<'_> = Step {
    program: "cargo",
    args: &["test", "--doc", "--workspace"],
    envs: &[],
};

const DENY: Step<'_> = Step {
    program: "cargo",
    args: &["deny", "check"],
    envs: &[],
};

const DOC: Step<'_> = Step {
    program: "cargo",
    args: &["doc", "--workspace", "--no-deps"],
    envs: &[("RUSTDOCFLAGS", "-D warnings")],
};

const INSTA: Step<'_> = Step {
    program: "cargo",
    args: &["insta", "test", "--check", "--workspace"],
    envs: &[],
};

const WASM: Step<'_> = Step {
    program: "cargo",
    args: &[
        "check",
        "--target",
        "wasm32-unknown-unknown",
        "-p",
        "ayas-elements",
        "-p",
        "ayas-reactive",
        "-p",
        "ayas-core",
        "-p",
        "ayas-render-ssr",
    ],
    envs: &[],
};

pub fn run_cli(args: &[String]) -> Result<bool> {
    let mut quick = false;
    let mut report = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--quick" => quick = true,
            "--report" => {
                let path = iter.next().context("--report needs a path")?;
                report = Some(path.clone());
            }
            other => bail!("unknown ci option `{other}`"),
        }
    }
    run(&Options { quick, report })
}

fn run(options: &Options) -> Result<bool> {
    let root = workspace::root()?;
    let mut gates = Vec::new();
    if options.quick {
        gates.push(run_external("FMT", &[FMT]));
        gates.push(run_external("CLIPPY", &[CLIPPY]));
        gates.push(run_internal("SIZE", size::check_workspace(&root)?));
    } else {
        // Charter order: docs/dev-charter.md section 13, gates 1 to 7.
        gates.push(run_external("FMT", &[FMT]));
        gates.push(run_external("CLIPPY", &[CLIPPY]));
        // `cargo test --doc` errors while the workspace has no library target at all.
        let test_steps: Vec<Step<'_>> = if workspace::has_library_target()? {
            vec![NEXTEST, DOCTEST]
        } else {
            vec![NEXTEST]
        };
        gates.push(run_external("TEST", &test_steps));
        gates.push(run_internal("DEPS", deps::check_workspace(&root)?));
        gates.push(run_internal("SIZE", size::check_workspace(&root)?));
        gates.push(run_external("DENY", &[DENY]));
        gates.push(run_external("DOC", &[DOC]));
        // Charter gate 8: client-safe crates compile for wasm32.
        gates.push(run_external("WASM", &[WASM]));
        // Charter gate 9: insta snapshots match the checked-in files.
        gates.push(run_external("SNAP", &[INSTA]));
        // Charter gate 10: generated schema tables are up to date.
        gates.push(run_internal("SCHEMA", schema::check(&root)?));
        // M1 islands gate: fixture island builds to wasm and wasm-bindgen runs.
        gates.push(run_internal("ISLANDS", islands::check(&root)?));
        // M0 CLI smoke: `ayas new hello` + `ayas dev` serves styled HTML.
        gates.push(run_internal("CLI", cli_smoke::check(&root)?));
    }
    let report = Report::new(gates);
    if let Some(path) = &options.report {
        report.write(std::path::Path::new(path))?;
        println!("report: {path}");
    }
    Ok(report.ok())
}

fn run_external(name: &'static str, steps: &[Step<'_>]) -> GateReport {
    let start = Instant::now();
    let mut ok = true;
    let mut collected = Vec::new();
    for step in steps {
        let mut command = Command::new(step.program);
        command.args(step.args);
        for (key, value) in step.envs {
            command.env(key, value);
        }
        match command.output() {
            Ok(output) => {
                if !output.status.success() {
                    ok = false;
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    collected.extend(stdout.lines().map(str::to_owned));
                    collected.extend(stderr.lines().map(str::to_owned));
                }
            }
            Err(err) => {
                ok = false;
                collected.push(format!("failed to run `{}`: {err}", step.program));
            }
        }
    }
    let report = GateReport {
        name,
        ok,
        ms: start.elapsed().as_millis(),
        lines: if ok { Vec::new() } else { tail(&collected) },
    };
    print_gate(&report);
    report
}

fn run_internal(name: &'static str, outcome: Outcome) -> GateReport {
    let report = GateReport {
        name,
        ok: outcome.ok,
        ms: 0,
        lines: if outcome.ok {
            Vec::new()
        } else {
            tail(&outcome.lines)
        },
    };
    if outcome.ok {
        println!("PASS {name}");
        if name == "CLI" {
            for line in &outcome.lines {
                println!("    {line}");
            }
        }
    } else {
        println!("FAIL {name}");
        for line in &report.lines {
            println!("    {line}");
        }
    }
    report
}

fn print_gate(report: &GateReport) {
    if report.ok {
        println!("PASS {}", report.name);
    } else {
        println!("FAIL {}", report.name);
        for line in &report.lines {
            println!("    {line}");
        }
    }
}

/// Prints the PASS/FAIL line of a standalone gate and its details.
pub fn print_outcome(name: &str, outcome: &Outcome) {
    if outcome.ok {
        println!("PASS {name}");
        if name == "CLI" {
            for line in &outcome.lines {
                println!("    {line}");
            }
        }
    } else {
        println!("FAIL {name}");
    }
    for line in &outcome.lines {
        println!("    {line}");
    }
}
