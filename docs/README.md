# musutils

Small, optional Rust utilities for filesystem operations, HTTP, terminal output, platform detection, common types and JSON tables.

Enable only the modules you need with Cargo features. The crate has one public API per module and supports building and checking all modules together.

```toml
[dependencies]
musutils = { version = "0.8", features = ["fs", "http", "types"] }
```

See the [module overview](pages/modules/index.md), [feature guide](pages/getting-started/features.md), and [crate root](pages/lib.md).
