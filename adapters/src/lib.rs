//! The adapters of Casual Enjoyer: everything that touches Steam, files, GSI or the OS.
//!
//! The core decides; these carry its commands out and bring the world's answers back.

pub mod atomic_file;
pub mod data_dir;
pub mod dpapi;
pub mod gsi_store;
pub mod journal_file;
pub mod json_file;
pub mod map_store_file;
pub mod settings_store;
pub mod steam;

#[cfg(test)]
mod test_dir;
