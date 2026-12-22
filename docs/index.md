#

<div align="center" markdown="1">


<h1> musutils </h1>

<b>Rust utilities for your projects</b><br>

<a href="https://github.com/musdev13/musutils">GitHub</a>
<a href="https://github.com/musdev13/musutils/blob/dev/CONTRIBUTING.md">Contributing</a>
<a href="https://github.com/musdev13/musutils/blob/dev/LICENSE">License: MPL-2.0</a>


</div>

---

## What is musutils

`musutils` is a small Rust utility crate: colored terminal output, filesystem and configuration helpers, HTTP downloads, OS/architecture detection, vector pagination, JSON table formatting, and supporting types.

The crate is modular. Every module is optional and enabled with its Cargo feature. Each module has one public API.

## Quick start

```toml
[dependencies]
musutils = { git = "https://github.com/musdev13/musutils", features = [
    "color",
    "types",
    "fs",
    "os",
] }
```

```rust
use musutils::color::{Colors, color_str};
use musutils::types::Status;
use musutils::os::{get_os, get_arch};

fn main() {
    println!("{}", color_str("hello, musutils", Colors::Cyan));
    println!("{}", Status::Ok.as_colored_str());
    println!("os = {:?}, arch = {:?}", get_os(), get_arch());
}
```

## Where to go next

- **[Installation](pages/getting-started/installation.md)** — how to add `musutils` to a project.
- **[Features](pages/getting-started/features.md)** — how to enable optional modules.
- **[Modules overview](pages/modules/index.md)** — the available modules and their APIs.
- **[Core API](pages/lib.md)** — crate metadata constants and the `log!` macro.

## Requirements

- Rust `edition = "2024"` (stable toolchain).

## License

`musutils` is distributed under the [Mozilla Public License 2.0](https://github.com/musdev13/musutils/blob/dev/LICENSE).
