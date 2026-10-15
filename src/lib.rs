//! Hand-maintained client/server wire protocol for World of Warcraft:
//! Wrath of the Lich King 3.3.5a, client build 12340.
//!
//! This standalone crate owns wire representations, opcodes, codecs, and framing.
//! Callers own sockets, session orchestration, application policy, and conversions
//! between protocol values and application types.
//!
//! Fixed-target metadata is available in [`types`]. Implemented login protocol
//! messages and framing are available in [`login`], with SRP adapters in
//! [`crypto::login`] and Wrath header crypto in [`crypto::header`]. The world
//! opcode catalog and framing are available in [`world::opcode`] and
//! [`world::framing`]. Authentication and addon payloads live in
//! [`world::messages::authentication`]. Bounded zlib primitives live in
//! [`compression`], and SPEC-013 envelopes live in [`world::envelope`]. Other
//! world payload codecs remain unimplemented. Login-integrity and 2FA evidence verification remains
//! caller-owned where published APIs are absent.

#![forbid(unsafe_code)]
// Cargo.toml allows `disallowed_macros` so tests can assert; enforce it for production here.
#![cfg_attr(not(test), deny(clippy::disallowed_macros))]

/// Shared checked byte-reader and writer errors.
pub mod codec;
/// Bounded zlib compression primitives.
pub mod compression;
/// Cryptographic boundaries backed by approved public APIs.
pub mod crypto;
/// Login protocol messages and codecs.
pub mod login;
/// Fixed-target build and protocol metadata.
pub mod types;
/// World-protocol catalogs and codecs.
pub mod world;
