//! The adapters of Casual Enjoyer: everything that touches Steam, files, GSI or the OS.
//!
//! The core decides; these carry its commands out and bring the world's answers back.

pub mod app_log;
pub mod atomic_file;
pub mod coplay_file;
pub mod cs2_package;
pub mod data_dir;
pub mod data_move;
pub mod dpapi;
pub mod game_log;
pub mod gsi_cfg;
pub mod gsi_endpoint;
pub mod gsi_setup;
pub mod gsi_store;
pub mod journal_file;
pub mod json_file;
pub mod legacy_settings;
pub mod locate;
pub mod map_store_file;
pub mod opener;
pub mod settings_store;
pub mod steam;
pub mod win;

#[cfg(test)]
mod test_dir;
