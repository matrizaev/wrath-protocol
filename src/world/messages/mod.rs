//! Typed build-12340 world message payloads.

/// Authentication exchange and contextual addon negotiation messages.
pub mod authentication;
/// Character-screen and character-service message bodies.
pub mod character;
/// World login/logout, ping/pong, keep-alive, movie and time-sync bodies.
pub mod liveness;
/// Reviewed query bodies; other query opcodes remain unimplemented.
pub mod query;
