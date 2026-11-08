//! The few Windows calls the adapters need beyond the standard library, each in a module
//! of its own so that `unsafe` stays within them.

pub mod aes_gcm;
mod file;
mod process;
mod random;
pub mod registry;
mod shell;
mod time;

pub use file::file_id;
pub use process::process_runs;
pub use random::random_bytes;
pub use shell::shell_open;
pub use time::local_to_unix;
