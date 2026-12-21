#[cfg(feature = "os-v1")]
pub mod v1;
#[cfg(feature = "os-v2")]
pub mod v2;

#[cfg(feature = "os-v1")]
pub use self::v1::*;
#[cfg(all(feature = "os-v2", not(feature = "os-v1")))]
pub use self::v2::*;
