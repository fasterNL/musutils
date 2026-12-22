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
