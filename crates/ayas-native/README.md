# ayas-native

Platform-neutral native application contract and host components shared by Ayas
native adapters. Desktop applications can continue importing the API through
`ayas-desktop` re-exports; other native hosts can implement `NativeApp` directly.

```rust
use ayas_native::NativeApp;
use ayas_core::Node;

struct App;
impl NativeApp for App {
    fn render(&mut self) -> Node { Node::element("main").build() }
}
```
