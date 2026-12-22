# Crate root

The crate root exposes two metadata constants:

```rust
pub const NAME: &str;
pub const VERSION: &str;
```

`available_modules()` returns the modules compiled into the current build as `ModuleInfo` values. Each value has a `name` field; modules are listed in a stable order, without API generation metadata.

```rust
for module in musutils::available_modules() {
    println!("{}", module.name);
}
```

`NAME` and `VERSION` come from Cargo package metadata. Module namespaces are feature gated; see [Cargo features](getting-started/features.md).

The `log!` macro is available when the `types` feature is enabled. It prints a formatted message to stdout, or emits the value as JSON when the `is_json` argument is true.
