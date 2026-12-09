//! Typed configuration for an authorized Merino/SMB integration.
//!
//! This crate parses and validates configuration only; it does not establish
//! network connections or create tunnels.

pub mod config;

pub use config::{Config, ConfigError, Credentials, Endpoint, SmbTarget};
