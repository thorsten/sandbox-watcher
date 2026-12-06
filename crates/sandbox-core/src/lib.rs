//! Core library for Sandbox Watcher.
//!
//! Everything the app knows about MaibornWolff Sandbox containers lives here:
//! the domain model, the `RuntimeAdapter` contract that every container
//! runtime implements, sandbox's on-disk and in-container conventions, and a
//! mock adapter for tests and demos.

pub mod actions;
pub mod activity;
pub mod adapter;
pub mod allowlist;
pub mod allowlist_remote;
pub mod apple;
pub mod command_error;
pub mod config;
pub mod detect;
pub mod diagnostics;
pub mod docker;
pub mod docker_compat;
pub mod editor;
pub mod endpoints;
pub mod error;
pub mod files;
pub mod history;
pub mod host;
pub mod i18n;
pub mod live;
pub mod metrics;
pub mod mock;
pub mod model;
pub mod mounts;
pub mod network;
pub mod notify;
pub mod overview;
pub mod paths;
pub mod refresh;
pub mod remote;
pub mod remote_hosts;
pub mod runner;
pub mod sandbox;
pub mod sandbox_status;
pub mod sessions;
pub mod settings;
pub mod shell_env;
pub mod ssh;
pub mod stats_hub;
pub mod timestamp;
pub mod transcripts;
pub mod turns;
pub mod usage;

pub use adapter::RuntimeAdapter;
pub use command_error::CommandError;
pub use error::{Error, Result};
