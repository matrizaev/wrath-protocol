//! Cryptographic boundaries for protocol algorithms.
//!
//! This module owns validated adaptation to approved public cryptography APIs;
//! callers retain connection and authentication orchestration.

pub mod header;
/// Login SRP and credential adaptation.
pub mod login;
