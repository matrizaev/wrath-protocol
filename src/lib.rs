//! Hand-maintained client/server wire protocol for World of Warcraft:
//! Wrath of the Lich King 3.3.5a, client build 12340.
//!
//! This standalone crate owns wire representations, opcodes, codecs, and framing.
//! Callers own sockets, session orchestration, application policy, and conversions
//! between protocol values and application types.
//!
//! Shared [`codec`] resource accounting and typed failures are available. Native
//! message codecs remain unimplemented; these foundations do not imply packet
//! compatibility or a completed protocol surface.

#![forbid(unsafe_code)]
// Cargo.toml allows `disallowed_macros` so tests can assert; enforce it for production here.
#![cfg_attr(not(test), deny(clippy::disallowed_macros))]

pub mod codec;
pub mod types;
