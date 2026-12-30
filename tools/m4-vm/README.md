# M4 VM environment

The host user has no sudo, so the M4 native build dependencies run in Docker. The
recipe builds a Debian trixie arm64 image with Rust 1.99.0, Xvfb, Mesa lavapipe,
Vulkan, X11/Wayland, fontconfig, dbus and audio development packages. The copied
wgpu probe source is under `probe/`.

## Build and run

From the repository root:

```sh
docker build -t ayas-m4-env:latest tools/m4-vm
# After changing the Dockerfile, rebuild with the same command.
./tools/m4-vm/m4-docker.sh cargo --version
./tools/m4-vm/m4-docker.sh cargo test --workspace
./tools/m4-vm/m4-docker.sh --xvfb sh -c 'xdpyinfo | head -3'
```

`m4-docker.sh` finds the repository root relative to itself, stages the workspace
with tar and `docker cp`, and excludes `target/`, `.git`, `node_modules`, `build`
and `dist`. The container uses the persistent Docker volume `m4-cargo-target`
at `/work/m4-target`, so cargo artifacts survive helper runs. The helper creates
and removes a detached container for each invocation.

## Runtime notes

Attached `docker run` and blocking `docker exec` calls on the target VM can be
killed after roughly 0.5 seconds and lose output. The helper avoids this by
running the container and command detached, polling marker files for completion,
and copying output back to the host. `--xvfb` starts Xvfb at `:99` with a
1280x800x24 screen before running the requested command.

Verified environment facts: image ID `sha256:2dbaa00...`; the wgpu probe exited
0 and created a device and queue on llvmpipe, Mesa `25.0.7-2+deb13u1`; `xdpyinfo`
reported a 1280x800 display. Rendering uses CPU lavapipe, not a hardware GPU.
These checks validate the probe and virtual display, not a full winit window
lifecycle test.

## Cross-target checks

From the repository root, run `./tools/m4-vm/cross-check.sh` to install the
Windows GNU and macOS ARM Rust targets, then check `ayas-desktop` and the
`desktop-notes` example for both targets. The script prints a PASS line after
each completed target installation and cargo check.
