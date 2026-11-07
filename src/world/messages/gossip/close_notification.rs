//! Wire message: `SMSG_GOSSIP_COMPLETE` (S→C, opcode `0x017E`).

use super::GossipError;
use crate::codec::reader::Reader;

/// Empty server gossip-close notification.
///
/// The complete message body has exactly zero bytes.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGossipComplete;

impl SmsgGossipComplete {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x017E;

    /// Constructs the empty notification.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes an exactly empty complete body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for any nonempty body.
    pub fn decode_body(input: &[u8]) -> Result<Self, GossipError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader);
        reader.finish()?;
        Ok(value)
    }

    pub(crate) const fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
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
