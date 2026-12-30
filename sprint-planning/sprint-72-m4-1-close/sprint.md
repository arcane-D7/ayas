# Sprint 72: P0 M4.1 close

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | M4.1 close |
| **Sprint Goal** | Prove compile portability for Windows and macOS, decide the Wayland feature with evidence, record ADR D-22, update README limits and PLANs, and close M4.1 with a green final gate and clean pushed tree |
| **Duration Estimate** | ~0.5 day |
| **Priority** | P0 |
| **Sprint Type** | Docs / Test |
| **Primary Owner** | Hermes orchestrator (cross-check experiment by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.1.md` |
| **Depends On** | Sprints 65-71 |
| **Status** | ✅ Complete, commit 07716c2 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered unless every ticket is complete.**

## Health Check Commands

`cargo xtask ci --report artifacts/m4/sprint-72.json` (twelve gates).

## Tickets

### S72-001: Cross-target checks and Wayland decision

| Field | Value |
| --- | --- |
| **Ticket ID** | S72-001 |
| **Title** | `tools/m4-vm/cross-check.sh` running `cargo check` for `ayas-desktop` and `desktop-notes` on x86_64-pc-windows-gnu and aarch64-apple-darwin; Wayland feature try kept only if host check, deny, tests and Docker smoke pass |
| **Priority** | P0 |
| **Type** | Test |
| **Estimated Effort** | S |
| **Source Finding** | Audit item 6 (Windows/macOS and Wayland without proof) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `tools/m4-vm/cross-check.sh` exists, installs both rustup targets and prints one PASS line per `cargo check` (`ayas-desktop` and `desktop-notes`, both targets); documented in `tools/m4-vm/README.md`.
- [x] The script passes on the VM (compile proof only; the VM has no Windows/macOS linker); exact outputs recorded in the sprint notes and `artifacts/m4/evidence.md`.
- [x] Wayland: enabled in `crates/ayas-desktop/Cargo.toml` only if host `cargo check`, `cargo deny check`, `cargo test -p ayas-desktop` and the Docker window smoke all pass; otherwise reverted and the exact blocking lines recorded in ADR D-22 and README limits.
- [x] `cargo xtask ci --quick` passes.

### S72-002: M4.1 documentation

| Field | Value |
| --- | --- |
| **Ticket ID** | S72-002 |
| **Title** | ADR D-22, README M4.1 section, limits and run instructions (`cargo run -p desktop-notes`), PLAN-M4 note + PLAN-M4.1 closed, sprint 63 screenshot correction, CHANGELOG |
| **Priority** | P0 |
| **Type** | Docs |
| **Effective Effort** | XS |
| **Source Finding** | PLAN-M4.1 close |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `docs/decisions.md` D-22 records: M4.1 gap closure (platform services/shortcuts/SetValue, decorations + caret/selection + focus ring + clipboard, scrolling, menu bar + absolute insets, damage rendering + frame blit + layers, input/style fixes from screenshot review), evidence file, cross-target compile proof limits, Wayland decision, border strips approximation, uppercase/Shift fix.
- [x] README status says M0 to M4.1 complete; M4 section lists M4.1 features, exact run command for the exemplar, Docker commands and updated limits (no animations timeline, no HDR, rounded borders approximate, clipboard via arboard, AccessKit needs AT-SPI, Windows/macOS compile-only proof).
- [x] PLAN-M4 row 63 carries a note that the screenshot artifact arrived in sprint 71 (`artifacts/m4/notes-screenshot.png`); PLAN-M4.1 all rows Complete with hashes; CHANGELOG entry.

### S72-003: Final gate, nextest, clean tree pushed

| Field | Value |
| --- | --- |
| **Ticket ID** | S72-003 |
| **Title** | `cargo xtask ci --report artifacts/m4/sprint-72.json` green; reports 56-72 all ok; nextest count; evidence updated; clean tree pushed |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | PLAN-M4.1 rules |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-72.json` exits 0 (12 gates).
- [x] All `artifacts/m4/sprint-*.json` reports ok with 12 gates.
- [x] `cargo nextest run --workspace` count recorded; working tree clean; `origin/main` pushed.

## Sprint Commit Message

```bash
git add -A
git commit -m "docs(m4): close M4.1 native completion (p0)

- S72-001: cross-target checks and Wayland decision
- S72-002: ADR D-22, README and plan updates
- S72-003: gate report artifacts/m4/sprint-72.json"
```
