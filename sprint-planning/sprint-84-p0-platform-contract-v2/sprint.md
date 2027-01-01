# Sprint 84: P0 Platform contract v2

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Platform contract v2 |
| **Sprint Goal** | Implement ADR D-27 in `ayas-platform` and `ayas-native`: capability flags for wheel, multi-touch, haptics, permissions, theme changes and lifecycle; `PermissionState`, `NotifyOutcome`, haptics/permission/notification-permission services on `Platform`; `PlatformChange` plus lifecycle and save/restore hooks on `NativeApp`; keep desktop, Android, iOS and examples compiling with contract tests |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Architecture / Core API |
| **Primary Owner** | Hermes orchestrator (writer subagent) |
| **Source** | `docs/decisions.md` D-27; `docs/api-parity.md` sections 1 and 4; `sprint-planning/PLAN-M5.1.md` sprint 84 |
| **Depends On** | Sprint 83 |
| **Status** | ✅ Complete, commit 3842d0e |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

- `cargo xtask ci --report artifacts/m5.1/sprint-84.json` (twelve gates)
- `cargo clippy -p ayas-platform -p ayas-native -p ayas-desktop -p ayas-android -p ayas-ios --all-targets -- -D warnings`
- `cargo check -p ayas-ios --target aarch64-apple-ios` and `--target aarch64-apple-ios-sim`
- `cargo test -p ayas-platform -p ayas-native -p ayas-desktop -p ayas-android -p ayas-ios`

## Sprint Goal Statement

Sprint 83 confirmed that the shared platform contract is narrower than what the
hosts actually do: haptics and permissions exist only as Android inherent
methods, notifications conflate toast and system notification, theme and
safe-area changes have no push path, lifecycle events never reach apps and there
is no app state save/restore hook. This sprint implements the D-27 contract in
the shared crates and adapters. Real service implementations on iOS and Android
are sprints 85 and 87; the web facade is sprint 88; lifecycle host wiring is
sprint 89; input detail on `EventPayload` (pointer id, wheel deltas) lands with
the host gesture work in sprint 91. Here the contract, its default behavior,
mock coverage and compile fixes across all adapters and examples must land green.

## Tickets

### S84-001: Platform services, capability flags and value types

| Field | Value |
| --- | --- |
| **Ticket ID** | S84-001 |
| **Title** | Extend `Capabilities`, add `PermissionState`, `NotifyOutcome`, haptics, permissions, notification permission and push change type; update `Platform`, `MockPlatform` and tests |
| **Priority** | P0 |
| **Type** | Architecture |
| **Estimated Effort** | M |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] `ayas_platform::Capabilities` adds `wheel`, `multi_touch`, `haptics`,
      `permissions`, `theme_change_events`, `lifecycle` (existing flags stay,
      documented, `Default` false).
- [x] New public types with docs: `PermissionState { Granted, Denied,
      NotDetermined }`, `NotifyOutcome { Toast, System }`,
      `PlatformChange { Theme(ThemeMode), SafeArea(SafeArea), ImeHeight(f32) }`
      (derive Debug/Clone/Copy/PartialEq as appropriate).
- [x] `Platform` adds: `fn vibrate(&self, ms: u32) -> Result<(), PlatformError>`,
      `fn has_permission(&self, name: &str) -> PermissionState` (or Result, pick
      one and document), `fn request_permission(&self, name: &str) ->
      Result<PermissionState, PlatformError>`,
      `fn notification_permission(&self) -> PermissionState`,
      `fn request_notification_permission(&self) -> Result<PermissionState,
      PlatformError>`, and `notify(&self, title: &str, body: &str) ->
      Result<NotifyOutcome, PlatformError>` (signature change documented in D-27).
      Default implementations are allowed only where `Unsupported` is the
      correct N/A answer; methods are object-safe.
- [x] `PlatformError::Unsupported` doc states it is reserved for N/A platforms
      and runtime-forbidden operations; permission denial is a state, not an
      error.
- [x] `MockPlatform` implements the new methods with recorded calls and
      configurable permission states/notification outcome; unit tests assert
      capability defaults, each new method, Unsupported behavior and
      `PlatformChange` equality.

### S84-002: NativeApp lifecycle, platform change and state hooks

| Field | Value |
| --- | --- |
| **Ticket ID** | S84-002 |
| **Title** | Add default no-op `NativeApp` hooks for platform changes, pause/resume/visibility and save/restore state with versioned bytes |
| **Priority** | P0 |
| **Type** | Architecture |
| **Estimated Effort** | S |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] `ayas_native::NativeApp` gains default no-op hooks: `on_platform_change(&mut
      self, change: PlatformChange)`, `on_pause(&mut self)`, `on_resume(&mut
      self)`, `on_visibility(&mut self, visible: bool)`,
      `on_save_state(&mut self) -> Option<Vec<u8>>` (or state struct with
      format version, see D-27), `on_restore_state(&mut self, state: &[u8]) ->
      bool`, and `state_format_version(&self) -> u32`. Document that hosts call
      them on Android pause/stop, iOS background/foreground/terminate, desktop
      close/reopen and web visibility, and that iOS/desktop `on_data_dir` wiring
      happens in sprint 89.
- [x] Doc comments and a focused test using a small `NativeApp` stub verifying
      default behavior and `PlatformChange` delivery through `on_platform_change`.
- [x] `crates/ayas-native` stays free of platform-specific dependencies.

### S84-003: Adapter compile fixes, Android trait delegation and contract tests

| Field | Value |
| --- | --- |
| **Ticket ID** | S84-003 |
| **Title** | Implement the v2 `Platform` surface in desktop, Android and iOS adapters (existing behavior wired, future services Unsupported/N/A with correct flags); keep examples, smokes and docs in sync |
| **Priority** | P0 |
| **Type** | Architecture |
| **Estimated Effort** | M |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] Desktop: `notify` returns `NotifyOutcome`; vibrate/permissions/notification
      permission return `Unsupported`; capability flags set truthfully (haptics,
      permissions, theme_change_events and lifecycle false until hosts wire them;
      wheel true based on the existing input path). Existing desktop tests updated.
- [x] Android: inherent `vibrate`, `has_permission`, `request_permission` move
      behind the `Platform` trait methods (delegating to the existing JNI code,
      no duplicated implementation); `notification_permission` reports Granted
      (no runtime permission before Android 13, and the Android 13+
      POST_NOTIFICATIONS check lands in sprint 87), `request_notification_permission`
      returns `Unsupported` for now, `notify` returns `NotifyOutcome::System`;
      capabilities haptics/permissions true, wheel false, multi_touch false, theme
      change false until sprint 87. Keep smoke tests passing, including the
      Android compile check `cargo check -p ayas-android --target
      aarch64-linux-android`.
- [x] iOS: adapt `notify` signature (`Unsupported`), implement stubs returning
      `Unsupported` for haptics/permissions/notification permission with
      flags false (real implementations in sprint 85); `cargo check -p ayas-ios
      --target aarch64-apple-ios` and `-sim` pass, clippy clean, host tests pass.
- [x] `examples/desktop-notes`, `examples/android-demo`, `examples/ios-demo` and
      crate smokes compile against the new signatures (no behavior regressions);
      `rg "fn notify|PlatformError::Unsupported" crates examples` reviewed.
- [x] Full gate 12/12 (`artifacts/m5.1/sprint-84.json`) and hosted CI run green
      (gate x4, native x4, android, ios) on the sprint commit. No API freeze
      claim; ADR D-27 stays proposal status and `docs/api-parity.md` rows are
      updated only where this sprint closes them.

## Completion notes

- Commit `3842d0e`, gate report `artifacts/m5.1/sprint-84.json` (12/12 PASS).
- `ayas-platform`: six new capability flags, `PermissionState`, `NotifyOutcome`,
  `PlatformChange`, haptics/permission/notification-permission methods on
  `Platform`, documented `Unsupported` semantics, MockPlatform recording and
  contract tests. `ayas-native`: `NativeApp` hooks for platform changes,
  pause/resume/visibility, state format version, save/restore state plus
  `contract_tests.rs`. Desktop/Android/iOS adapters updated; Android inherent
  vibrate/permissions delegate behind the trait; Android smoke updated.
- 54 tests passed across the five crates; workspace clippy, `--quick` gate,
  `cargo deny`, Android target check and iOS device/simulator checks/clippy
  passed. Host wiring of lifecycle/platform-change hooks and real iOS/Android
  services are intentionally deferred to sprints 85, 87, 88, 89 and 91.

## Sprint commit message

```bash
git add -A
git commit -m "feat(platform): platform and native app contract v2 (p0)

- S84-001: capability flags, PermissionState, NotifyOutcome and Platform services
- S84-002: NativeApp lifecycle, platform change and state hooks
- S84-003: adapter implementations, Android trait delegation and contract tests"
```
