# musutils

`musutils` is a modular Rust utility crate for filesystem operations, HTTP requests, terminal output, platform detection, common types, and JSON tables. Each module has one public API and is enabled independently through Cargo features. No module is enabled by default; `types` also enables `color`.

| Feature | Module | Purpose |
| --- | --- | --- |
| `color` | `musutils::color` | ANSI colors and colored text |
| `fs` | `musutils::fs` | Filesystem and JSON configuration helpers |
| `http` | `musutils::http` | HTTP requests, downloads, and async downloader |
| `os` | `musutils::os` | OS and architecture detection |
| `types` | `musutils::types` | Status labels and line drawing; enables `color` |
| `vec` | `musutils::vec` | Pagination and JSON table helpers |

## Add musutils to a project

The crate is not published on crates.io. Add it as a Git dependency and select the modules you need:

```toml
[dependencies]
musutils = { git = "https://github.com/musdev13/musutils", features = ["fs", "http", "types"] }
```

## Development checks

```sh
cargo fmt --all
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
```

The same checks are available through `make check`. The MkDocs site can be built with `mkdocs build --strict`.

## Documentation

- [Installation](pages/getting-started/installation.md)
- [Cargo features](pages/getting-started/features.md)
- [Module overview](pages/modules/index.md)
- [Crate root and enabled module list](pages/lib.md)

The documentation site is built from `mkdocs.yml`.
