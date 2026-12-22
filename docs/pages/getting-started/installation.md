# Installation

`musutils` is installed as a Git or path dependency.

```toml
[dependencies]
musutils = { git = "https://github.com/musdev13/musutils", features = ["fs", "http", "types"] }
```

For local development:

```toml
musutils = { path = "../musutils", features = ["fs", "http", "types"] }
```

No module is enabled by default. Available features are `color`, `fs`, `http`, `os`, `types`, and `vec`; `types` enables `color`. See the [feature guide](features.md).

```rust
use musutils::os::{get_arch, get_os};

fn main() {
    println!("os = {:?}, arch = {:?}", get_os(), get_arch());
}
```

The crate uses Rust edition 2024. The `http` module depends on `reqwest` and `tokio`; filesystem and JSON helpers use `serde` and `serde_json`.
