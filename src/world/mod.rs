//! World-protocol metadata and codecs for build 12340.

/// Compression and compound packet envelopes.
pub mod envelope;
/// World frame readers and plaintext preparation.
pub mod framing;
/// Typed world message payload codecs.
pub mod messages;
/// Shared movement wire structures.
pub mod movement;
/// World opcode catalog and direction metadata.
pub mod opcode;
/// Shared object update-field values and indices.
pub mod update;
