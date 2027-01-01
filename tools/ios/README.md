# Ayas iOS demo

`ios-demo` is a small `rsx!` application compiled as a Rust static library and
launched by a thin Objective-C `main.m`. It exercises the UIKit/Metal host with a
blue screen, two item cards, and a tappable counter.

## Build the simulator app

On a Mac with Xcode and the iOS Simulator SDK installed:

```sh
rustup target add aarch64-apple-ios-sim
tools/ios/build-sim-app.sh --out build/ios
```

The script builds `libios_demo.a`, compiles `tools/ios/main.m`, links the native
static libraries and Apple frameworks, assembles `build/ios/AyasDemo.app`, and
ad-hoc signs it. The minimum deployment target is iOS 17.

To boot an available iPhone simulator, install and launch the app, and capture
evidence:

```sh
tools/ios/run-sim-app.sh build/ios/AyasDemo.app artifacts/m5
```

The helper waits up to 60 seconds for `ios_demo: ready frames=2`, then saves
`artifacts/m5/ios-window.png` and `artifacts/m5/ios-run.log`. It exits nonzero
and prints the captured log when the app does not reach that marker.

## CI and limits

The `ios` job in `.github/workflows/ci.yml` runs the iOS host checks, builds the
simulator app on `macos-latest`, launches it on an available iPhone simulator,
and uploads the screenshot and console output as the `ios-demo-evidence`
artifact (including on failure when a log exists).

The current iOS host does not implement a software keyboard or `UITextInput` IME
integration. Platform notifications are unsupported. Simulator execution
requires Xcode and an installed simulator runtime, so it runs in CI or on a Mac,
not on the Linux development VM.
