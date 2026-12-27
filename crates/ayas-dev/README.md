# ayas-dev

Development-time project preparation, builds, and hot-reload orchestration for Ayas.

The crate owns `ayas.toml` parsing, route/CSS/asset/island preparation, `ayas build`, and the `ayas dev` process loop. Development watches use `notify` 8 (CC0-1.0) with a configurable 80 ms debounce by default. `ayas-cli` delegates its `dev` and `build` commands here.

```rust,no_run
use ayas_dev::config::Config;
use std::path::Path;
let project = Config::load(Path::new("."))?;
# Ok::<(), anyhow::Error>(())
```
