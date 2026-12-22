/* This Source Code Form is subject to the terms of the
 * Mozilla Public License, v. 2.0. */

#[cfg(feature = "color")]
pub mod color;
#[cfg(feature = "fs")]
pub mod fs;
#[cfg(feature = "http")]
pub mod http;
#[cfg(feature = "os")]
pub mod os;
#[cfg(feature = "types")]
pub mod types;
#[cfg(feature = "vec")]
pub mod vec;

#[cfg(feature = "types")]
mod types_macros;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const NAME: &str = env!("CARGO_PKG_NAME");

/// Describes a module compiled into this build of `musutils`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleInfo {
    pub name: &'static str,
}

/// Returns the modules enabled in this build, in a stable order.
pub fn available_modules() -> Vec<ModuleInfo> {
    vec![
        #[cfg(feature = "color")]
        ModuleInfo { name: "color" },
        #[cfg(feature = "fs")]
        ModuleInfo { name: "fs" },
        #[cfg(feature = "http")]
        ModuleInfo { name: "http" },
        #[cfg(feature = "os")]
        ModuleInfo { name: "os" },
        #[cfg(feature = "types")]
        ModuleInfo { name: "types" },
        #[cfg(feature = "vec")]
        ModuleInfo { name: "vec" },
    ]
}
