# Ayas API parity matrix (M5.1)

Sprint 83 audit of `main` at `f0bbecc`. Each cell is `Closed` (implemented, tested
or evidenced), `Partial` (implemented with a contract gap or host-only), `Missing`
(no implementation), `N/A` (the concept does not apply to that platform) or a
`Limit` candidate (accepted for 1.0 through D-28). Evidence is repo-relative
`file:line`. The matrix is the contract for the API freeze in sprint 102: a public
API may not return `PlatformError::Unsupported` on a platform for a capability
another platform offers unless the row says `Limit`.

## 1. Platform contract (`ayas-platform::Platform`, `Capabilities`, `NativeApp`)

Contract v2 (D-27) landed in sprint 84 (`3842d0e`): the trait and capability flags now include the new services and hooks. Cells below track host implementations from the sprint 83 audit and are updated as sprints 85 to 102 close. Sprint 85 closed the iOS service rows listed below (notifications, clipboard, haptics, permissions, back gesture, theme events).

| Capability / service | Desktop | Android | iOS | Web |
| --- | --- | --- | --- | --- |
| Pointer | Closed: `crates/ayas-desktop/src/input.rs:18-40` | Partial: touch mapped, no mouse (`crates/ayas-android/src/touch.rs:30-49`) | Partial: touch mapped (`crates/ayas-ios/src/ios/view.rs:47-50,73-86`) | Partial: DOM pointer/mouse events only (`crates/ayas-render-dom/src/web.rs:188-192`) |
| Touch | N/A: mouse device; no touch capability (`crates/ayas-desktop/src/platform.rs:100-107`) | Closed: capability true, host dispatch `crates/ayas-android/src/host.rs:517-530` | Closed: capability true, UIKit callbacks `crates/ayas-ios/src/ios/view.rs:47-50` | Partial: pointer events, no touch contract |
| Hover | Closed: `crates/ayas-desktop/src/platform.rs:100-107`, `input.rs:18-20` | N/A: no hover device | N/A: no hover device | Partial: `mousemove` only, no flag (`crates/ayas-render-dom/src/web.rs:188-192`) |
| Wheel | Closed: `crates/ayas-desktop/src/input.rs:22-29,62-75` | N/A: no wheel input device | N/A: no wheel input device | Missing: no wheel mapping in `crates/ayas-render-dom/src/events.rs:13-20` |
| Multi-touch | N/A | Missing: single pointer index selected (`crates/ayas-android/src/host.rs:517-530`) | Missing: `anyObject()` only (`crates/ayas-ios/src/ios/view.rs:73-86`) | Partial: browser pointer events, no multi-pointer abstraction |
| Virtual keyboard | N/A | Closed: capability true, soft input `crates/ayas-android/src/host.rs:311-325` | Missing: `ime:false` (`crates/ayas-ios/src/platform.rs:89-97`) | Partial: browser keyboard through DOM controls, no facade |
| IME (composition/text) | Partial: `ime:true` capability, no composition bridge in `input.rs:10-58` | Closed: `crates/ayas-android/src/host.rs:327-350,377-392` | Missing: `ime:false`, key presses only (`crates/ayas-ios/src/ios/view.rs:51-52,87-129`) | Partial: composition events `crates/ayas-render-dom/src/events.rs:19,80-85`, no native `text_input_state` |
| A11y tree and actions | Closed: `crates/ayas-desktop/src/host.rs:269-318,417-435` | Closed: `crates/ayas-android/src/host.rs:182-195`, `host_actions.rs:17-52` | Closed: `crates/ayas-ios/src/ios/host.rs:208-234,278-313` | Partial: DOM semantics only, no platform action facade |
| Back gesture | N/A: no system back | Partial: capability true and handled `crates/ayas-android/src/host.rs:254-265`, no gesture API on `Platform` | Closed: right-edge pan recognizer calls `on_back`, logs `ios_back` (sprint 85) | N/A: browser history is not a native back contract |
| Notifications | Partial: `notify-send`, no permission/state (`crates/ayas-desktop/src/platform.rs:124-126`) | Partial: notification path `crates/ayas-android/src/platform.rs:361-384`, permission not on `Platform` | Closed: `UNUserNotificationCenter` authorization cache, request and local scheduling (`crates/ayas-ios/src/platform.rs`, sprint 85); prompts only on explicit request | Missing: no browser notification facade |
| Safe area | Partial: zero default `crates/ayas-desktop/src/platform.rs:109-110` | Closed: `crates/ayas-android/src/platform.rs:80-101,301-306` | Closed: `crates/ayas-ios/src/platform.rs:73-100` | Missing: no `safe-area` query in web backend |
| Theme and change events | Partial: current theme and host change `crates/ayas-desktop/src/host.rs:188-197`; no event on `Platform` | Missing: hardcoded `Light` `crates/ayas-android/src/platform.rs:307-309` | Closed: `traitCollectionDidChange` emits `PlatformChange::Theme` (sprint 85) | Missing: no theme service/events |
| Clipboard get | Closed: `crates/ayas-desktop/src/platform.rs:54-59,118-120` | Closed: `crates/ayas-android/src/platform.rs:315-360` | Closed: `UIPasteboard.generalPasteboard().string()` (sprint 85) | Missing: no clipboard facade |
| Clipboard set | Closed: `crates/ayas-desktop/src/platform.rs:48-53,121-123` | Closed: `crates/ayas-android/src/platform.rs:310-314` | Closed: `UIPasteboard` (sprint 85) | Missing: no clipboard facade |
| `open_url` | Closed: `crates/ayas-desktop/src/platform.rs:127-130` | Closed: `crates/ayas-android/src/platform.rs:386-435` | Closed: main-thread `UIApplication.openURL` (sprint 85) | Missing: no URL facade |
| Haptics / vibrate | N/A | Closed: `Platform::vibrate` delegates to the JNI vibrator (sprint 84) | Closed: `UIImpactFeedbackGenerator` (sprint 85) | Missing: no `vibrate` API |
| Permissions query/request | N/A | Closed: `Platform` methods delegate to JNI checks/requests (sprint 84) | Closed: camera/microphone (AVFoundation) and photos (PHPhotoLibrary) (sprint 85) | Missing |
| `raw_handle` | Closed: `crates/ayas-desktop/src/platform.rs:131-133` | Closed: `crates/ayas-android/src/platform.rs:436-438` | Partial: UIKit handle when present (`crates/ayas-ios/src/platform.rs:163-178`) | N/A |
| Lifecycle pause/resume/visibility/terminate | Partial: winit loop only, no `NativeApp` hooks (`crates/ayas-desktop/src/host.rs:450`) | Partial: handled internally, not exposed (`crates/ayas-android/src/host.rs:486-491,563-570`) | Partial: delegate handles events, no callbacks (`crates/ayas-ios/src/ios/delegate.rs:88-108`) | Partial: DOM hooks exist, no visibility contract |
| Menus | Partial: menu model re-exported (`crates/ayas-desktop/src/lib.rs:13-14`), no platform menu bar service | N/A: no menu bar concept | N/A: no menu bar concept | N/A: DOM menus are app UI |
| Keyboard shortcuts | Closed: `crates/ayas-desktop/src/host.rs:355-362` | Closed: `crates/ayas-android/src/host.rs:268-276` | Closed: `crates/ayas-ios/src/ios/host.rs:369-378` | Partial: key events only, no `ShortcutMap` in DOM |
| Data dir | Missing: `on_data_dir` not called (`crates/ayas-desktop/src/host.rs:450`) | Closed: `crates/ayas-android/src/host.rs:479-480` | Missing: not called (`crates/ayas-ios/src/ios/host.rs:1-417`) | N/A |
| Focus request | Closed: consumed `crates/ayas-desktop/src/host.rs:281-284` | Missing: `take_focus_request` not called (`crates/ayas-android/src/host.rs:170-240`) | Missing: not called (`crates/ayas-ios/src/ios/host.rs:208-246`) | N/A |
| `text_input_state` | Missing: not consumed by desktop host | Closed: `crates/ayas-android/src/host.rs:327-350` | Missing: not consumed (`crates/ayas-ios/src/ios/host.rs:1-417`) | N/A for `NativeApp` |
| App state save/restore | Missing: no hooks (`crates/ayas-native/src/lib.rs:42-98`) | Missing | Missing | N/A |

### Contract gaps confirmed by the audit

- `ayas-platform::Platform` exposes only `name`, `capabilities`, `safe_area`,
  `theme`, `clipboard_get`, `clipboard_set`, `notify`, `open_url` and `raw_handle`
  (`crates/ayas-platform/src/lib.rs:10-29,73-93`). Haptics, permissions, theme
  changes, lifecycle, wheel/touch detail and notification permission are absent
  from the shared contract.
- Android `vibrate`, `has_permission` and `request_permission` are inherent
  methods, not trait methods (`crates/ayas-android/src/platform.rs:215-284`).
- iOS advertises `ime=false`, `notifications=false`, `back_gesture=false` and
  returns Unsupported for `notify` and `clipboard_get`
  (`crates/ayas-ios/src/platform.rs:89-142`).
- Android `theme()` is hardcoded `Light` (`crates/ayas-android/src/platform.rs:307-309`).
- Desktop sets only pointer, hover, IME and notifications in `Capabilities`
  (`crates/ayas-desktop/src/platform.rs:100-107`).
- Web islands have event, fetch and persistence helpers but no `Platform`
  implementation (`crates/ayas-render-dom/src/web.rs:159-175,240-256`).
- `take_focus_request` and `text_input_state` exist on `NativeApp` but are
  consumed inconsistently (`crates/ayas-native/src/lib.rs:79-93`).

## 2. Native UI, input, style and paint gaps

| Area | Status | Evidence | Owner sprint |
| --- | --- | --- | --- |
| Scroll axes | Partial: vertical only | `crates/ayas-scene/src/tree.rs:27-28,214-221`; no horizontal overflow in `crates/ayas-style/src/utility.rs:151-165` | 90 |
| Wheel / drag / fling / momentum | Partial (desktop wheel) / Missing (mobile drag, fling, momentum) | `crates/ayas-desktop/src/input.rs:22-32,62-75`; no scroll recognizer in `crates/ayas-android/src/host.rs` or `crates/ayas-ios/src/ios/host.rs` | 90, 91 |
| Scrollbar painting | Missing: no scrollbar op | `crates/ayas-scene/src/display.rs:36-125` | 90 |
| Scroll clipping | Implemented for rectangular vertical containers | `crates/ayas-scene/src/layout_paint.rs:34-59`, `crates/ayas-scene/src/interact.rs:32-57` | Closed |
| Multi-touch / pointer capture | Missing | `crates/ayas-ios/src/ios/view.rs:73-86`; `crates/ayas-android/src/touch.rs:30-59` | 91 |
| External keyboard focus traversal | Partial: shared `FocusManager` Tab/Shift-Tab exists | `crates/ayas-scene/src/interact.rs:63-100`, `crates/ayas-native/src/focus.rs:59-72` | 91 |
| Animation / transition timeline | Missing | `crates/ayas-native/src/lib.rs:37-98`; native style has static fields `crates/ayas-style/src/native.rs:185-242` | 92 |
| Font registration, family/weight matching, CJK/emoji fallback | Partial: hard-coded candidates, no registration API | `crates/ayas-scene/src/text.rs:32-35,73-150,214-279` | 93 |
| Selection, caret, copy/paste integration | Partial: model-level `TextEdit`; no host clipboard shortcuts across platforms | `crates/ayas-native/src/text_edit.rs:8-17,67-90`; `crates/ayas-native/src/text_edit/decorations.rs:9-45` | 93 |
| iOS soft keyboard, `UITextInput`, keyboard insets | Missing | `crates/ayas-ios/src/ios/view.rs:46-52,73-125`; `crates/ayas-ios/src/platform.rs:89-97` | 86 |
| Style/Tailwind parity | Partial: variants, `/opacity`, `!`, `@apply`, `@utility`, `@custom-variant` missing; native rejects every variant | `crates/ayas-style/src/engine.rs:42-149`; `crates/ayas-style/src/scanner.rs:1-10`; `crates/ayas-style/src/utility.rs:9-48` | 94 |
| Rounded borders | Partial: SDF shader uses per-corner distance and inner rounded width | `crates/ayas-gpu/src/shader.wgsl:32-49`; `crates/ayas-scene/src/layout_paint.rs:7-9,65` | 95 |
| Gradients, backdrop blur | Missing: no op in display list | `crates/ayas-scene/src/display.rs:36-125`; SDF shadows only `crates/ayas-gpu/src/shadow.wgsl:32-46` | 95 |
| Image scaling modes and rounded clip | Partial: nearest sampler fixed | `crates/ayas-gpu/src/render/effects.rs:357-367`; Clip op is rectangular `crates/ayas-scene/src/display.rs:112-117` | 95 |
| HDR / wide gamut | Missing | `crates/ayas-gpu/src/target.rs:34-43` | 95, D-28 limit candidate |
| Lifecycle save/restore | Missing | `crates/ayas-native/src/lib.rs:42-98` | 89 |

## 3. Web, fullstack, tooling and evidence gaps

| Area | Status | Evidence | Owner sprint |
| --- | --- | --- | --- |
| Sync PPR vs async PPR | Partial: sync `page_ppr` eager; async API exists (`page_ppr_async` streams shell then holes); file-route templates use sync | `crates/ayas-server/src/router.rs:135-164`, `crates/ayas-server/src/ppr_async.rs:17-38` | 96 |
| Async `#[server]` functions | Missing: macro rejects `async fn` | `crates/ayas-macros/src/server.rs:197-204` | 96 |
| Dev hot state across restarts | Missing | `crates/ayas-dev/src/dev.rs:145-168`; `docs/decisions.md:263-265` | 97 |
| HMR state on view edits | Partial: full reload; `persisted_signal` opt-in | `README.md:185-192`; `docs/decisions.md:253-256` | 97 |
| Browser E2E tests | Missing: CI never executes browser JS | `xtask/src/ci.rs:129-138`; `xtask/src/smoke_hmr.rs:10-60`; `.github/workflows/ci.yml:28-110` | 98 |
| Web platform facade | Missing | `crates/ayas-platform/src/lib.rs:73-93`; `crates/ayas-render-dom/src/web.rs:159-175` | 88 |
| Worker offload / wasm threads | Missing: main-thread microtask `WebExecutor` only | `crates/ayas-render-dom/src/executor.rs:3-22`; `docs/decisions.md:228-233` | 99 |
| Diagnostics catalog | Partial: 8 entries, 4 `AYAS-*` codes | `crates/ayas-mcp/src/docs.rs:58-93` | 99 |
| Benchmarks and PRD budgets in CI | Missing: no criterion benches, no gzip wasm or cold-build threshold | `xtask/src/ci.rs:148-180`; `xtask/src/islands.rs:65-69`; `docs/PRD.md:664-679` | 100 |
| Runtime evidence | Desktop/Android/iOS present; no web browser evidence | `artifacts/m5/evidence.md:3-68`; browser proof owned by 98 | 98, 101 |
| Public API freeze checks | Missing: no API snapshot, semver baseline or feature matrix gate | `sprint-planning/PLAN-M5.1.md:56` | 102 |

### Notes

- README line about async PPR has been corrected in sprint 83: sync `page_ppr`
  stays eager and `page_ppr_async` streams holes; async `#[server]` remains open
  for sprint 96.
- Accepted-limit candidates for D-28: HDR/wide gamut, wasm threads requiring
  SharedArrayBuffer/cross-origin isolation, hardware iPhone execution, hardware
  GPU coverage on the VM. Each needs an explicit disposition before sprint 102.

## 4. API freeze gate (sprint 102)

- Every row in sections 1 to 3 is `Closed`, `N/A` with a reason, or `Limit` with a
  D-28 entry.
- No `PlatformError::Unsupported` remains on a platform for a capability another
  platform offers unless the matrix row is `Limit`.
- `Capabilities` flags match runtime behavior; contract tests cover every method
  on `MockPlatform` and each adapter where the host permits host tests.
- Public API snapshot and semver baseline checked in CI, rustdoc coverage green,
  feature matrix builds (`ssr`, `dom`, native targets), package dry-run passes.
