#[cfg(feature = "fs-v1")]
pub mod v1;
#[cfg(feature = "fs-v2")]
pub mod v2;

#[cfg(feature = "fs-v1")]
pub use self::v1::*;
#[cfg(all(feature = "fs-v2", not(feature = "fs-v1")))]
pub use self::v2::*;
