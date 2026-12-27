# Sprint 08: P0 Theme and utility grammar v0

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Style engine v0 |
| **Sprint Goal** | `ayas-style` parses `@theme`, scans literal class attributes, compiles a documented Tailwind-like utility subset (variants and arbitrary values included) to deterministic CSS and reports unknown classes |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Styling |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/architecture-review-01.md` section 5, PR 8; section 4.7; PRD 7.5; D-04 |
| **Depends On** | Sprint 01 conventions (no runtime dependency) |
| **Status** | ✅ Complete, commit fc46c7e |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with ten gates. Checkpoint artifact: `artifacts/m0/sprint-08.json`.

## Tickets

### S08-001: Theme parser and class scanner

| Field | Value |
| --- | --- |
| **Ticket ID** | S08-001 |
| **Title** | `Theme::parse` (`@theme` tokens, `--spacing`), `scan_source` (literal class attributes, comments skipped) |
| **Priority** | P0 |
| **Type** | Styling |
| **Estimated Effort** | M |
| **Source Finding** | Review 4.7 (pipeline); PRD 7.5 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Theme::parse` reads every `@theme` block, ignores other CSS, rejects declarations without `:` or not starting with `--`, rejects unclosed blocks, later tokens override earlier ones.
- [x] `Theme::token`, `Theme::color` (`var(--color-<name>)`), `Theme::tokens`, `Theme::spacing_rem` (default 0.25).
- [x] `scan_source` returns sorted unique class tokens from literal `class="..."`/`class='...'` inside element tags; skips comments, strings outside tags, `data-class`, Rust `let class = ...` and dynamic `class={...}`.

### S08-002: Utility compiler v0

| Field | Value |
| --- | --- |
| **Ticket ID** | S08-002 |
| **Title** | `StyleEngine::compile` / `compile_strict`, rules for spacing, sizing, colors, typography, radius, shadow, border, grid, variants and arbitrary values |
| **Priority** | P0 |
| **Type** | Styling |
| **Estimated Effort** | L |
| **Source Finding** | Review 4.7 (v1 matrix cut); D-04; FR-C1 to C5 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Deterministic output: `:root` theme variables sorted, rules sorted by media query then class token; class selectors escaped for special characters.
- [x] Spacing/sizing numeric scale from `--spacing` (default 0.25rem), keywords `auto`/`full`/`screen`/`px`, `max-w-*` tokens.
- [x] Colors via `bg-*`, `text-*`, `border-*` (`--color-<name>`, `transparent`, `current`, `white`, `black`); `text-<size>` wins over colors; arbitrary `[value]` supported with `_` to space.
- [x] Variants `hover`, `focus`, `focus-visible`, `active`, `disabled`, `dark`, `sm`, `md`, `lg`, `xl`, `2xl`, stackable (`md:hover:`), media conditions combined with `and`.
- [x] `Compiled { css, unknown }`, `compile_strict` returns `StyleError::UnknownClasses`; unsupported modifiers (`/80`, `!`) reported as unknown.

### S08-003: Golden CSS fixtures and tests

| Field | Value |
| --- | --- |
| **Ticket ID** | S08-003 |
| **Title** | insta snapshots (utilities, variants/arbitrary, layout/typography) and 12 integration tests |
| **Priority** | P0 |
| **Type** | Tests |
| **Estimated Effort** | S |
| **Source Finding** | Review PR 8 ("golden vs Tailwind fixtures" for v0) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Snapshots: theme + utilities; variants and arbitrary values; layout/typography/borders.
- [x] Integration tests: unknown reporting, strict errors, `--spacing` token, default theme, dedupe/empty input, source scanning end to end, token override.
- [x] Unit tests for variant splitting, selector escaping and theme/scanner edge cases (21 tests in the crate).

### S08-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S08-004 |
| **Title** | Run the gate, commit `artifacts/m0/sprint-08.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m0/sprint-08.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `sprint-overview.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(style): theme + utility grammar v0 (p0)

- S08-001: @theme parser and class scanner
- S08-002: utility compiler v0 with variants and arbitrary values
- S08-003: golden CSS snapshots and tests
- S08-004: gate report artifacts/m0/sprint-08.json"
```
