//! Wire message: `CMSG_REALM_SPLIT` (C→S, opcode 0x038C).

use super::{CharacterError, decode_with, encode_with};

/// Client realm-split query, opcode `0x038C` (C→S).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgRealmSplit {
    realm_id: u32,
}
impl CmsgRealmSplit {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x038C;
    /// Constructs a query with its raw realm identifier.
    pub const fn new(realm_id: u32) -> Self {
        Self { realm_id }
    }
    /// Returns the raw realm identifier.
    #[must_use]
    pub const fn realm_id(&self) -> u32 {
        self.realm_id
    }
    /// Decodes one little-endian realm identifier.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        decode_with(input, |r| Ok(Self::new(r.read_u32_le()?)))
    }
    /// Returns the exact body size.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }
    /// Encodes the complete body.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(4, |w| {
            w.write_u32_le(self.realm_id)?;
            Ok(())
        })
    }
}
