//! The few Windows calls the adapters need beyond the standard library, each in a module
//! of its own so that `unsafe` stays within them.

mod file;
mod random;
pub mod registry;
mod time;

pub use file::file_id;
pub use random::random_bytes;
pub use time::local_to_unix;
