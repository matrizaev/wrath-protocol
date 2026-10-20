//! Wire message: `SMSG_PLAYERBINDERROR` (S→C, opcode `0x01B6`).

use super::GossipError;
use crate::codec::reader::Reader;

/// Empty notification that reports a player binding failure.
///
/// The native `OnPlayerEvent` branch selects localized text without reading
/// packet-body fields. Complete body decoding rejects any trailing bytes.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPlayerBindError;

impl SmsgPlayerBindError {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01B6;

    /// Constructs the empty notification.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes an exactly empty complete body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for any nonempty body.
    pub fn decode_body(input: &[u8]) -> Result<Self, GossipError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Returns the exact body length, zero bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes the empty body without opcode or frame header.
    #[must_use]
    pub const fn encode_body(&self) -> Vec<u8> {
        Vec::new()
    }
}
