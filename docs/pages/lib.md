# Crate root

The crate root exposes two metadata constants:

```rust
pub const NAME: &str;
pub const VERSION: &str;
```

`NAME` and `VERSION` come from Cargo package metadata. Module namespaces are feature gated; see [Cargo features](getting-started/features.md).

The `log!` macro is available when the `types` feature is enabled. It prints a formatted message to stdout, or emits the value as JSON when the `is_json` argument is true.
