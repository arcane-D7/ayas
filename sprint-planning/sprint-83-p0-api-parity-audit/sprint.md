# Sprint 83: P0 API parity audit and contract

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | API parity audit and contract |
| **Sprint Goal** | Produce the capability x platform parity matrix for every public platform, native host and web runtime API, with file:line evidence and a disposition per cell, and propose the `Platform`/`NativeApp` contract v2 (ADR D-27) that sprint 84 will implement |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Architecture / Docs |
| **Primary Owner** | Hermes orchestrator (read-only audit children, doc writes sequential) |
| **Source** | `sprint-planning/PLAN-M5.1.md` sprint 83; M5 review technical cons; PRD sections 7.9, 11 and 12 |
| **Depends On** | Sprint 82 |
| **Status** | ✅ Complete |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

- `cargo xtask ci --report artifacts/m5.1/sprint-83.json` (twelve gates)
- Docs check: no em/en dash in `docs/api-parity.md` and `docs/decisions.md`,
  no Portuguese in repo docs, links resolve to existing paths
- CI green on the sprint commit

## Sprint Goal Statement

M5 closed with honest limits but no single source of truth for which API works
where. Before any API is frozen for M6, this sprint audits every platform-facing
contract (`ayas-platform::Platform`, `ayas-native::NativeApp`, host-only inherent
methods, web DOM runtime, renderer and style feature surface) against the four
supported runtimes: desktop, Android, iOS and web. Each cell gets one of three
dispositions: `Closed` (works, tested, evidence path), `N/A` (no such concept on
that platform, with reason) or `Limit` (accepted for 1.0 with rationale). The
sprint also proposes the contract v2 shape (traits, capability flags, error
semantics, notifications/permissions/haptics/back/IME/lifecycle) and confirms the
sprint ordering of PLAN-M5.1 from the audit.

This sprint ships documentation only: `docs/api-parity.md`, ADR D-27 in
`docs/decisions.md`, and the reconciled PLAN-M5.1 rows. No runtime code changes.

## Tickets

### S83-001: Platform contract parity matrix

| Field | Value |
| --- | --- |
| **Ticket ID** | S83-001 |
| **Title** | Capability x platform matrix for `Platform`, `Capabilities`, `SafeArea`, `ThemeMode`, `PlatformError` and host-only service methods |
| **Priority** | P0 |
| **Type** | Architecture / Docs |
| **Estimated Effort** | M |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] `docs/api-parity.md` has a row per capability/service: name, desktop,
      Android, iOS, web; each cell states `Closed` (with file:line and test or
      evidence), `N/A` (reason), or `Limit`/planned sprint number.
- [x] Covers at least: pointer, touch, hover, wheel, multi-touch, virtual keyboard,
      IME, a11y tree and actions, back gesture, notifications (toast vs system
      notification and permission), safe area, theme (and theme change events),
      clipboard get/set, open_url, haptics, permissions query/request, raw handle,
      lifecycle (pause/resume/visibility/terminate), menus, shortcuts, data dir,
      focus request and text input state.
- [x] Every gap has a file:line reference from the repository (for example
      `crates/ayas-ios/src/platform.rs:140` notify Unsupported, Android theme
      hardcoded `ThemeMode::Light`, web has no platform facade).
- [x] A short "what must be true before API freeze" section lists the gate rules
      from PLAN-M5.1 and the accepted-limit process (D-28).

### S83-002: Host, renderer, style and web/fullstack gap audit

| Field | Value |
| --- | --- |
| **Ticket ID** | S83-002 |
| **Title** | Matrix extension: native UI features, style lowering parity, web/fullstack gaps, tests and benchmark evidence |
| **Priority** | P0 |
| **Type** | Architecture / Docs |
| **Estimated Effort** | M |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] `docs/api-parity.md` second section lists UI/runtime gaps with evidence and
      the sprint that owns each: scroll axes/fling/scrollbar, touch drag scrolling
      on mobile, multi-pointer, animation timeline, font registration and
      fallback (CJK/emoji), selection/caret, CSS/Tailwind lowering parity, rounded
      borders/gradients/blur/image scaling/rounded clip/HDR, iOS IME and keyboard
      insets, lifecycle state restore, async PPR holes, async server functions,
      dev hot state, HMR state, wasm worker offload/threads, diagnostics catalog,
      browser E2E and benchmarks.
- [x] Each item names PLAN-M5.1 sprint 84-102 or `Out of scope (M6)`/`Limit`.
- [x] Web platform facade gap (no shared `Platform` implementation in wasm) is
      documented with the proposed `ayas::dom::platform` surface for sprint 88.

### S83-003: ADR D-27 contract v2 proposal and plan reconciliation

| Field | Value |
| --- | --- |
| **Ticket ID** | S83-003 |
| **Title** | Propose `Platform`/`NativeApp` v2 and calendar into PLAN-M5.1 |
| **Priority** | P0 |
| **Type** | Architecture / Docs |
| **Estimated Effort** | M |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] `docs/decisions.md` gains D-27 (proposal status, owner sign-off in sprint
      84): new capability flags (wheel, multi-touch, haptics, permissions,
      notification permission, lifecycle, animation/reduced motion), service
      methods (vibrate, permission query/request, notification permission/request,
      open notification settings, back gesture registration/handling), how theme
      and safe-area changes reach apps (`on_platform_changed` or Platform events),
      error semantics (Unsupported only for true N/A or unavailable runtime), and
      which items stay only in `NativeApp` (focus, text edit, shortcuts, menus,
      data dir).
- [x] PLAN-M5.1 sprint table reflects audit findings (sprint numbers, deliverable
      wording, out-of-scope items) with no orphan gap.
- [x] Full gate 12/12 (`artifacts/m5.1/sprint-83.json`), docs dash/language checks
      pass, commit and CI verified by orchestrator.

## Completion notes

- Deliverables: `docs/api-parity.md` (26-row Platform matrix with file:line
  evidence, native UI/style/paint gaps, web/fullstack/tooling gaps, API freeze
  gate), D-27 contract v2 proposal in `docs/decisions.md`, PLAN-M5.1 rows 83/96/99
  reconciled, README stale async-PPR sentence corrected and M5.1 links added.
- Audit inputs: three read-only children (platform contract, native UI/renderer,
  web/fullstack/evidence), reports under `/opt/data/cache/scratch/audit-*.md`;
  findings folded into the matrix with repo file:line evidence. No runtime code
  changed.
- Key confirmed gaps: `Platform` lacks haptics, permissions, theme events,
  lifecycle and wheel/touch detail; Android theme hardcoded Light; iOS notify and
  clipboard_get Unsupported with ime/notifications/back flags false; web has no
  `Platform` facade; mobile hosts lack drag/fling scroll and multi-touch; no
  native animation timeline; font registration and CJK/emoji fallback missing;
  Tailwind variants, `/opacity`, `!`, `@apply`/`@utility`/`@custom-variant`
  missing; no gradients or backdrop blur; async `#[server]` missing; no browser
  E2E; no criterion benches or budget enforcement; no API snapshot/semver gate.
- Gate report `artifacts/m5.1/sprint-83.json` (12/12 PASS); docs dash and
  language checks pass. Closing commit is the docs commit on main; M5.1 sprint 84
  implements D-27.

## Sprint commit message

```bash
git add -A
git commit -m "docs(m5.1): add the API parity matrix and platform contract v2 proposal (p0)

- S83-001: Platform and capability parity matrix with file:line evidence
- S83-002: native UI, style, web/fullstack and evidence gap audit
- S83-003: ADR D-27 contract proposal and PLAN-M5.1 reconciliation"
```
