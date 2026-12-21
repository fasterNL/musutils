#[cfg(feature = "http-v1")]
pub mod v1;
#[cfg(feature = "http-v2")]
pub mod v2;

#[cfg(feature = "http-v1")]
pub use self::v1::*;
#[cfg(all(feature = "http-v2", not(feature = "http-v1")))]
pub use self::v2::*;
