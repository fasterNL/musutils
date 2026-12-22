mod client;
mod download_to;
mod download_to_sha1;
mod error;
mod get_file;
mod get_github_json_str;
mod get_json_str;

pub mod async_downloader;

pub use client::client;
pub use download_to::download_to;
pub use download_to_sha1::{download_to_sha1, download_to_sha256, download_to_sha512};
pub use error::HttpError;
pub use get_file::get_file;
pub use get_github_json_str::get_github_json_str;
pub use get_json_str::get_json_str;
