mod arch;
mod detect;
mod platform;

pub use arch::Arch;
pub use detect::{get_arch, get_os};
pub use platform::OS;
