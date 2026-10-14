//! Hand-maintained client/server wire protocol for World of Warcraft:
//! Wrath of the Lich King 3.3.5a, client build 12340.
//!
//! This standalone crate owns wire representations, opcodes, codecs, and framing.
//! Callers own sockets, session orchestration, application policy, and conversions
//! between protocol values and application types.
//!
//! Fixed-target metadata is available in [`types`]. Initial logon/reconnect
//! challenge requests, server logon challenge replies, and realm-list packets are
//! available in [`login`]; remaining protocol messages and framing are not implied
//! to be implemented.

#![forbid(unsafe_code)]
// Cargo.toml allows `disallowed_macros` so tests can assert; enforce it for production here.
#![cfg_attr(not(test), deny(clippy::disallowed_macros))]

/// Shared checked byte-reader and writer errors.
pub mod codec;
/// Login protocol messages and codecs.
pub mod login;
/// Fixed-target build and protocol metadata.
pub mod types;
