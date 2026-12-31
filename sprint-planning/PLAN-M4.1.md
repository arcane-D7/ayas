# PLAN-M4.1: Ayas native completion (M4 gaps)

Status: complete (2026-12-30; multi-OS CI confirmation 2026-12-31, ADR D-23). Source: M4 audit against PLAN-M4, PRD sections
9.5/9.6 and FR-C6, FR-P2, FR-P4 (sprints 56-64 closed, gaps still open before M5).

## Rules

- Same as PLAN-M4: one sprint = one `feat/fix` commit plus `docs(sprint-NN): record
  completion hash`, push to `main`; every sprint closes with
  `cargo xtask ci --report artifacts/m4/sprint-NN.json` green (12 gates);
  GPU/window checks run in Docker (`tools/m4-vm/m4-docker.sh`); 100% of tickets;
  one writer subagent per sprint; files <= 600 lines; English; no em/en dash.
- Tests for every behaviour change. Evidence that only exists in chat does not count:
  Docker outputs and screenshots go to `artifacts/m4/`.

## Sprints

| Sprint | Name | Type | Exit evidence | Status |
| --- | --- | --- | --- | --- |
| 65 | Desktop platform services, shortcuts and a11y SetValue | feat | real DesktopPlatform (clipboard, validated open_url, notify-send, raw handle, theme mode) handed to the app via `on_platform`; `ShortcutMap` + `shortcuts`/`on_shortcut`; AccessKit `SetValue` via `on_node_value`; unit tests + Docker clipboard smoke | ✅ Complete, commit 3cb1e71 |
| 66 | TextEdit v2: caret, selection, focus ring, clipboard editing | feat | `on_layout` + `Decorations` overlay in the host; caret and selection rects from shared shaping metrics; host focus ring; copy/cut/paste through Platform + shortcuts; tests + Docker check | ✅ Complete, commit a2f0b74 |
| 67 | Scrolling | feat | `EventPayload::Scroll`, MouseWheel mapping, `overflow-y-auto` style, scroll-top offset with clip in paint/a11y/hit-test, scroll-ancestor dispatch to `on_node_event`, scroll-into-view helper; tests | ✅ Complete, commit 928d29d |
| 68 | Menu bar | feat | `MenuBar` model/state rendered as scene nodes with pointer and keyboard (Alt+letter, arrows, Enter, Esc); exemplar integration; tests | ✅ Complete, commit 34af028 |
| 69 | Damage rendering substrate and scene layers | feat | scene emits `Layer` for scroll/clip containers; `ayas-gpu` persistent frame target + `render_damage` (scissored per damage rect with partial clear) + `blit_frame`; `RenderStats { damage_rects, full_redraw }`; Docker GPU tests prove damaged frame checksum equals a fresh full render and layer reuse across frames | ✅ Complete, commit 595ff0c |
| 70 | Host damage-driven redraw | feat | desktop host keeps the previous display list, uses `diff_in`, renders damaged into a persistent frame, blits to the surface every frame (unchanged frame presents cached pixels), `DesktopApp::on_frame_stats`, smokes print stats; Docker smokes + gate | ✅ Complete, commit 73e263e |
| 71 | Exemplar v2 and evidence | feat | notes app with signals, search, responsive scroll height, Xvfb xdotool interaction smoke, PNG screenshot committed; `artifacts/m4/evidence.md` | ✅ Complete, commit 1621be5 |
| 72 | M4.1 close | docs/test | Windows/macOS `cargo check` (compile proof, VM has no linker), Wayland if deny allows, ADR D-22, README limits updated, PLAN-M4/M4.1 closed, `artifacts/m4/sprint-72.json` | ✅ Complete, commit 07716c2 |

## Out of scope

- Executing Windows/macOS binaries on the VM itself: they run on the owner's Windows
  11 PC and on GitHub-hosted runners (gate matrix and native job, D-23); the VM only
  cross-checks compilation.
- Vello backend, hot-patching, HDR, native animations timeline, RTL/bidi beyond
  parley defaults, soft keyboard (Android, M5).
