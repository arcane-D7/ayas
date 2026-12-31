# M4 and M4.1 verification evidence

Recorded on the Oracle ARM64 VM (no hardware GPU, no display). Native GPU/window
checks ran in Docker image `ayas-m4-env:latest` (Debian trixie, Mesa llvmpipe
llvmpipe Vulkan, Xvfb 1280x800) through `tools/m4-vm/m4-docker.sh`.

Every sprint closed with `cargo xtask ci --report artifacts/m4/sprint-NN.json`:
twelve gates (FMT, CLIPPY, TEST, DEPS, SIZE, DENY, DOC, WASM, SNAP, SCHEMA,
ISLANDS, CLI) all `ok`. Reports 56-71 are committed in this directory.

## GPU pixel tests (`cargo test -p ayas-gpu --features gpu-tests`)

23 tests pass on llvmpipe Vulkan. Recorded checksum proofs:

- text `2746647e099e2cc9`
- shadow `3e1e5a01b4734385`
- image `e83bfc47a11d8ec5`
- layer cache `3f9430f05ba88c05`
- layer alpha `d9111120b102ce71`
- nested layer `474819ae2387b525`
- damage equivalence: `damage: checksum=6b4338ca9a226b0d equal=true`
  (damaged render of a mutated list equals a fresh full render, including a
  removed op area)
- blit equivalence: `blit: checksum=2a01f1d878ac319d equal=true`
  (persistent frame blitted to a surface-format target equals direct render)
- damaged layer cache: `cached=1 rendered=0`

## Window smokes (`tools/m4-vm/m4-docker.sh --xvfb`)

`cargo run -p ayas-desktop --features window-tests --bin window_smoke`:

```text
surface capabilities formats: [Bgra8UnormSrgb, Bgra8Unorm]
surface chosen format: Bgra8UnormSrgb
desktop adapter: llvmpipe (LLVM 19.1.7, 128 bits), Vulkan, Cpu
window_smoke: stats frame=1 full_redraw=true damage_rects=0 layers_cached=0 layers_rendered=0
window_smoke: stats frame=2 full_redraw=false damage_rects=0 layers_cached=0 layers_rendered=0
window_smoke: frames_rendered=2 status=presented
```

With `dbus-run-session -- window_smoke` the AccessKit adapter activates on
`org.a11y.Bus` and prints `a11y: tree nodes=2` with no inactive warning; without
a bus it prints `accessibility: adapter inactive (no AT-SPI D-Bus session)` and
still presents both frames.

## Notes exemplar (`examples/desktop-notes`)

`cargo run -p desktop-notes --features smoke --bin notes_smoke` (final, sprint 71):

```text
a11y: tree nodes=26
notes_smoke: stats frame=1 full_redraw=true damage_rects=0 layers_cached=0 layers_rendered=1
notes_smoke: stats frame=2 full_redraw=false damage_rects=1 layers_cached=1 layers_rendered=0
notes_smoke: frames_rendered=2 status=presented notes=1
notes_smoke: rgba checksum=c75f54076a90dbc1
```

The second frame performs one damaged rect repaint and reuses the cached scroll
layer instead of redrawing it.

### Real interaction under Xvfb (xdotool)

Command (run twice, identical output):

```bash
tools/m4-vm/m4-docker.sh --xvfb --copy /tmp/notes-screenshot.png:/opt/data/cache/scratch/m4-notes-screenshot.png \
  sh -c 'cd /work/ayas && cargo build -p desktop-notes --bin notes >/dev/null 2>&1 && bash tools/m4-vm/notes-interaction.sh'
```

Output:

```text
notes-interaction: json ok notes=1
notes-interaction: screenshot bytes=18007 size=1280x800
m4-docker: copied /tmp/notes-screenshot.png -> /opt/data/cache/scratch/m4-notes-screenshot.png bytes=18007
```

The script starts the real `notes` window, presses Ctrl+N, types the uppercase
title `Interaction Test`, tabs to the body and types `Body interaction line`,
then verifies `/tmp/notes-it.json` and captures the X root window with `xwd`.
`tools/m4-vm/xwd_to_png.py` converts the XWD capture to PNG.

Artifact: [notes-screenshot.png](notes-screenshot.png) (18007 bytes, 1280x800;
the 900x560 window on the 1280x800 Xvfb root, rest black). Reviewed visually:
horizontal File/Edit menu bar, Notes sidebar with New note button (white label),
search box, selected note row, bordered title input, bordered body textarea with
inline caret, Delete note button, status `1 note`.

## Platform and accessibility

- Docker test with feature `platform-tests` (Xvfb): 17 passed, prints
  `platform: clipboard roundtrip ok`.
- Desktop host shortcuts (`ShortcutMap`), `on_platform` (clipboard, validated
  `open_url`, `notify-send`, raw window handle, theme mode), AccessKit
  `SetValue` -> `on_node_value`, focus requests (`take_focus_request`).
- `deny.toml`: ignores RUSTSEC-2026-0370/0371/0372 (unmaintained zbus v5 split
  crates) and allows BSL-1.0 (Windows-only `clipboard-win`/`error-code` from
  arboard); zbus/zvariant pinned to patched 5.19.2/5.15.2.

## Portability (sprint 72)

`tools/m4-vm/cross-check.sh` prints PASS for `cargo check` of `ayas-desktop` and
`desktop-notes` on `x86_64-pc-windows-gnu` and `aarch64-apple-darwin` (compile
proof only; no Windows/macOS linker or runtime on this VM). winit builds with the
`x11` and `wayland` features; host check, `cargo deny check`, `cargo test -p
ayas-desktop` (29 tests) and the Docker Xvfb `window_smoke` (`frames_rendered=2
status=presented`) pass with Wayland enabled.

## Native Windows verification (2026-12-30, PC over A2A)

Verified on the owner's PC (Windows 11 x86_64, Intel Arc B390 GPU, Vulkan,
Hermes v1.1.2) at commit `2a338b0` in `C:/Users/mafsc/projects/ayas`, cloned
from `origin/main`:

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.
- `cargo test --workspace --no-fail-fast`: 475 passed, 0 failed, 0 ignored
  (60 suites).
- `window_smoke.exe`: exit 0, adapter `Intel(R) Arc(TM) B390 GPU`, Vulkan,
  `a11y: tree nodes=2` (Windows UIA active), `window_smoke: stats frame=1
  full_redraw=true ... frame=2 full_redraw=false damage_rects=0`,
  `window_smoke: frames_rendered=2 status=presented`.
- `notes_smoke.exe`: exit 0, same adapter, `a11y: tree nodes=26`,
  frame 2 `damage_rects=1 layers_cached=1 layers_rendered=0`,
  `notes_smoke: frames_rendered=2 status=presented notes=1`,
  `notes_smoke: rgba checksum=4e87c6b038d0e141` (GPU AA and real Segoe UI
  glyphs; differs from the llvmpipe checksum by design).
- Visual proof on a real Windows desktop: `notes.exe` window 900x560 client
  area, horizontal File/Edit menu bar, sidebar with white-on-dark New note
  button, search box, note list, bordered title input and body textarea; all
  labels (Ayas Notes, File, Edit, Notes, New note, Delete note, 0 notes) render
  as readable Segoe UI glyphs, no tofu.

Full gate on the PC at commit `e5132d6` (report copied to
`artifacts/m4/windows-gate.json`): `cargo xtask ci` exited 0 with all 12 gates
PASS (`FMT, CLIPPY, TEST, DEPS, SIZE, DENY, DOC, WASM, SNAP, SCHEMA, ISLANDS,
CLI`, generated 2026-12-30T22:06:37Z). The CLI smoke on Windows went through
`ayas new hello`, `ayas dev`, CSS hot-swap, HMR, error overlay, MCP
`get_errors`, doctor, cache-hit build, agent CLI and process-tree shutdown.
PC prerequisites for the full gate: `wasm32-unknown-unknown` target,
`cargo-insta 1.49.0`, `wasm-bindgen-cli 0.2.131`, and temporarily disabling the
user's `sccache` `rustc-wrapper` (it crashes spawning rustc for `web-sys`;
config restored afterwards).

Windows portability fixes found by this run and committed on `main`:
`78eae60` (unused `Read` import, unix symlink test gated), `343b625` (real
`process_alive` via OpenProcess/GetExitCodeProcess, portable clean-test path
message), `ee74ffa` (clean test per-component joins), `d8e716d` (getrandom for
Windows token entropy), `5666722` (portable token mode status assertion),
`8ae82d1` (cross-platform default font discovery: DejaVu on Linux, Segoe UI
then Arial on Windows, Arial on macOS, loaded family used for shaping),
`2a338b0` (Linux-only font-metric rect snapshot, portable positive text rect
assertion), `9df1cb9` (scaffold facade path without `\\?\` prefix, CRLF-tolerant
schema check), `1b114c0` (`EXE_SUFFIX` for built app binaries), `0f4d37e`,
`4fa7d72`, `071080f` (overlay/MCP path matching across Windows separators and
JSON escaping), `1ffd299` (`taskkill /T /F` to stop dev tree on Windows),
`6ee0a46` (xtask report keeps leading error line), `e5132d6` (stop dev server
before cache build smoke to avoid the Windows exe lock).

## Multi-OS CI (2026-12-31, GitHub-hosted runners)

GitHub Actions run 52900531296 at `80150c4`: 8/8 jobs green across the four-runner
matrix (`ubuntu-latest` linux-x64, `windows-latest` windows-x64, `macos-latest`
macos-arm64, `macos-15-intel` macos-x64). Every runner has a `gate` job (full
`cargo xtask ci`, 12/12 gates PASS) and a `native` job (`cargo test -p ayas-gpu
--features gpu-tests -- --nocapture` plus `window_smoke` and `notes_smoke`).

Native job results on all four runners: 23 GPU tests pass (11 lib, 4 damage,
3 effects, 1 headless, 4 layers); `window_smoke` and `notes_smoke` print
`frames_rendered=2 status=presented` with accesskit trees of 2 and 26 nodes.
Adapters and notes checksums by runner:

- linux-x64: `llvmpipe (LLVM 22.1.2, 256 bits) (Vulkan, Cpu)` under
  `xvfb-run -a`, notes checksum `5f4d4393dc50827c`
- windows-x64: `Microsoft Basic Render Driver (Dx12, Cpu)`, notes checksum
  `905a298d0f846ade`
- macos-arm64: `Apple Paravirtual device (Metal, IntegratedGpu)`, notes checksum
  `7c02ba911c6f6632`
- macos-x64: `Apple Paravirtual device (Metal, DiscreteGpu)`, notes checksum
  `ad8a895223cf7e12`

The image checksum `e83bfc47a11d8ec5` is identical on every runner. The `gate`
reports are uploaded as workflow artifacts (`gate-<name>`). Run date 2026-12-31,
commit `80150c4`.

## Environment notes

- llvmpipe software Vulkan was used in the Docker Xvfb runs and on the
  `ubuntu-latest` CI runner; the Windows PC above adds a hardware Vulkan (Intel
  Arc B390) and native UIA run; macOS runtime (Metal) and Windows D3D12 are
  covered by the GitHub-hosted `native` job (section "Multi-OS CI").
- GitHub-hosted macOS runners do have a WindowServer session: both desktop
  smokes present frames directly, no display setup needed; on Linux the `native`
  job installs Xvfb, Mesa Vulkan and the X11/xkbcommon runtime libraries.
- Xvfb has no AT-SPI session; adapter activation was proven separately with
  `dbus-run-session`.
- Border painting uses four straight strips, so rounded borders are approximate.
