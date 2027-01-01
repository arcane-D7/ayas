# PLAN-M5.1: API parity and pre-M6 hardening

Status: active (opened 2027-01-01, after M5 closed at `2836fee`). Source: M5 close
review (chat architecture comparison), PRD sections 7.9, 11 and 12, README limits,
and the sprint 83 parity audit.

M5 delivered the mobile hosts and closed the milestone with documented limits.
Before freezing the public API for M6 (1.0) every capability exposed on one
platform must be either implemented on the others with evidence, not applicable
with a reason, or recorded as an accepted limit. This plan turns the technical
cons from the M5 review into numbered sprints. It does not replace M6 (docs site,
tutorial, component library, stable publishing, release); M6 starts after sprint
102.

## Rules

- Same programme rules as M4 and M5: one writer subagent per sprint, writes to the
  repo sequential, read-only audits may run in parallel (max 3), full gate
  `cargo xtask ci --report artifacts/m5.1/sprint-NN.json` green, CI run green on
  the sprint commit (gate x4, native x4, android, ios; browser E2E once added),
  ADR and evidence indexed in `artifacts/m5.1/evidence.md`.
- The parity matrix in `docs/api-parity.md` is the contract: every cell is
  `Closed` (implemented, tested, evidence), `N/A` (platform has no such concept,
  reason given) or `Limit` (accepted for 1.0 with owner-visible rationale in
  D-28). No public API may return `PlatformError::Unsupported` on a platform for
  a capability another platform offers unless the matrix row says `Limit`.
- Capability flags in `ayas_platform::Capabilities` must reflect runtime
  availability; a false flag is allowed only where the OS forbids the feature
  (for example notifications before permission is granted).
- Every sprint ends with a screenshot, log, browser test or benchmark artifact
  that a reader can open, not only unit tests.

## Sprints

| # | Name | Type | Deliverable and evidence | Status |
| --- | --- | --- | --- | --- |
| 83 | API parity audit and contract | docs | `docs/api-parity.md` (capability x platform matrix with file:line evidence), D-27 contract v2 proposal, sprint table reconciled | ✅ Complete |
| 84 | Platform contract v2 | core | `ayas-platform` capabilities/services (haptics, permissions, notifications state, back, IME, lifecycle), `MockPlatform`, adapter compile fixes, contract tests | ✅ Complete |
| 85 | iOS service parity | iOS | notifications (UNUserNotificationCenter + permission), clipboard_get, haptics, permission helpers, edge-swipe back gesture, theme change observation; simulator log evidence | ✅ Complete |
| 86 | iOS text input and IME | iOS | UITextInput bridge (soft keyboard, composition/marked text, caret/selection, keyboard insets), capability flags true, demo text field, simulator screenshot/log evidence | 🔄 Planned |
| 87 | Android service parity | Android | NotificationManager channels + POST_NOTIFICATIONS, predictive back (OnBackInvokedCallback), uiMode theme + config change, capability flags; redroid evidence | 🔄 Planned |
| 88 | Web platform facade | web | `WebPlatform` implementing the shared `Platform` contract in wasm (clipboard, open_url, theme, safe area, notifications, vibration, permissions, visibility), exposed via `ayas::dom::platform`; browser tests | 🔄 Planned |
| 89 | Lifecycle and state restore | native+web | pause/resume/visibility and save/restore hooks across hosts with persistence tests and docs | 🔄 Planned |
| 90 | Scroll and gesture core | core | horizontal and vertical scroll axes, fling physics, scrollbar paint op, wheel and drag mapping, damage tests and snapshots | 🔄 Planned |
| 91 | Host gestures and multi-touch | native | drag/fling scrolling in Android and iOS hosts, multi-pointer tracking, desktop horizontal wheel/scrollbar, external keyboard focus traversal; redroid and desktop evidence | 🔄 Planned |
| 92 | Animation timeline | core+native | animation/transition API, per-host tickers (display link, frame callback, desktop redraw), damage redraw while animating, reduced-motion capability, deterministic tests | 🔄 Planned |
| 93 | Text and fonts parity | core+native | font registration API, family/weight matching, CJK and emoji fallback, selection/caret interactions, copy/paste shortcuts across hosts | 🔄 Planned |
| 94 | Style engine parity | style | Tailwind subset closure across web and native lowering (`@apply`, `@utility`, variants, opacity modifiers, important, arbitrary values) or explicit diagnostics and support table | 🔄 Planned |
| 95 | Paint parity | gpu+scene | anti-aliased rounded borders, gradients, blur/backdrop, image scaling modes, rounded clipping; pixel tests with checksums | 🔄 Planned |
| 96 | Async PPR and server functions | server | reconcile sync eager `page_ppr` and existing `page_ppr_async` in templates/router with streaming tests, add async `#[server]` expansion and wasm fetch stubs | 🔄 Planned |
| 97 | Dev hot state and HMR state | dev+server | server hot state across dev restarts, signal state preserved across view-edit HMR reloads, dev tests | 🔄 Planned |
| 98 | Browser E2E CI | web+CI | Playwright/Chromium job covering hydration, islands, events, PPR, HMR and persisted state on the templates | 🔄 Planned |
| 99 | Web runtime closure | web | worker offload for compute jobs, wasm threads disposition, complete diagnostic code catalog (8 entries today), gzip wasm budget report | 🔄 Planned |
| 100 | Benchmarks and budget gate | evidence | criterion benches (fibers, SSR, layout, diff, render), template build/disk/wasm sizes checked in CI, `docs/benchmarks.md` baseline | 🔄 Planned |
| 101 | Hardware evidence and accepted limits | evidence | Android hardware run via owner devices, iOS device build, GPU matrix, D-28 accepted limits and remaining N/A rows | 🔄 Planned |
| 102 | API freeze readiness | api | public API snapshot, cargo-semver-checks baseline, rustdoc coverage, feature matrix build, package dry-run, D-29 freeze decision; M6 gate | 🔄 Planned |

## Out of scope (M6 or accepted limits)

- Docs site, handbook, tutorial, component recipes and community growth (M6).
- crates.io publishing and the owner's token (M6 release).
- HDR and wide-gamut surface output: candidate accepted limit in D-28 unless the
  sprint 95 audit finds it small.
- wasm threads requiring SharedArrayBuffer/cross-origin isolation: accepted limit
  unless sprint 99 shows a low-risk path; worker offload is in scope.
- Hardware iPhone run: no device on this VM; iOS device builds are compile proof
  and simulator runtime is the supported CI evidence. Revisit if the owner adds a
  Mac/iPhone to the loop.
