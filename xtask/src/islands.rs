//! `ISLANDS` gate: build a fixture island to wasm32 and run wasm-bindgen.

use std::fs;
use std::path::Path;

use anyhow::Result;

use crate::check::Outcome;

const FIXTURE_ISLAND: &str = r#"use ayas::prelude::*;

#[island]
pub fn counter(start: u32) -> Node {
    let count = signal(start);
    rsx! {
        <button class="btn" onclick={move |_| count.update(|n| *n += 1)}>
            "Clicks: " {move || count.get().to_string()}
        </button>
    }
}
"#;

/// Builds a one-island fixture app and checks the wasm-bindgen outputs.
pub fn check(root: &Path) -> Result<Outcome> {
    let fixture = root.join("target/islands-gate");
    let source = fixture.join("app/_components/counter.rs");
    if let Some(parent) = source.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&source, FIXTURE_ISLAND)?;
    let target = root.join("target/islands-gate-target");
    let outcome = match ayas_build::build_islands(
        &fixture,
        "app",
        &root.join("crates/ayas"),
        false,
        Some(&target),
    ) {
        Ok(outcome) => outcome,
        Err(err) => return Ok(Outcome::fail(vec![err.to_string()])),
    };
    if !outcome.built || outcome.islands != 1 {
        return Ok(Outcome::fail(vec![format!(
            "expected 1 island, got built={} islands={}",
            outcome.built, outcome.islands
        )]));
    }
    let js = fixture.join(".ayas/public/islands.js");
    let wasm = fixture.join(".ayas/public/islands_bg.wasm");
    let init = fixture.join(".ayas/public/islands-init.js");
    for path in [&js, &wasm, &init] {
        if !path.exists() {
            return Ok(Outcome::fail(vec![format!(
                "missing islands output {}",
                path.display()
            )]));
        }
    }
    let js_text = fs::read_to_string(&js)?;
    if !js_text.contains("ayas_hydrate_all") {
        return Ok(Outcome::fail(vec![
            "islands.js does not export ayas_hydrate_all".to_owned(),
        ]));
    }
    let wasm_size = fs::metadata(&wasm)?.len();
    Ok(Outcome::pass(vec![
        "island fixture compiled to wasm32-unknown-unknown".to_owned(),
        format!(
            "wasm-bindgen output: islands.js, islands_bg.wasm ({wasm_size} bytes), islands-init.js"
        ),
    ]))
}
