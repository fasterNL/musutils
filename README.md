# musutils

Rust utilities for files, HTTP downloads, terminal output and tables.
Enable only the modules you use. For a sibling checkout, add this to Cargo.toml.

```toml
[dependencies]
musutils = { path = "../musutils", version = "0.8", features = ["fs-v2", "http-v2"] }
```

```rust
fn main() -> std::io::Result<()> {
    musutils::fs::v2::write_atomic_private("config/session.json", b"{}")
}
```

Private writes use mode 0600 on Unix. When both generations are enabled,
the short imports resolve to v1. Use explicit v2 paths for new code.
In v2, get_curr_dir returns an io::Result, get_json_str preserves whitespace,
and AsyncDownloader reports progress via join_with_progress. Legacy message
arguments are ignored. Page indices start at zero.

Run `make check` to test v1, v2 and both together.
