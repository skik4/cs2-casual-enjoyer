//! The core of Casual Enjoyer: the rules of `docs/spec` as pure state machines.
//!
//! Nothing here touches files, the network, the clock, threads or the environment.
//! Events and the current time come in; state and commands go out
//! (`docs/architecture.md`, "Principles"). `clippy.toml` beside this crate turns the
//! types and calls that would break this into lint errors.

#![forbid(unsafe_code)]

pub mod app;
pub mod credential;
pub mod gsi;
pub mod gsi_state;
pub mod join;
pub mod keyvalues;
pub mod launch;
pub mod links;
pub mod lobby;
pub mod location;
pub mod map_store;
pub mod maps;
pub mod planner;
pub mod profile_link;
pub mod settings;
pub mod steam;
pub mod steam_id;
pub mod steam_log;
pub mod time;
pub mod update;
