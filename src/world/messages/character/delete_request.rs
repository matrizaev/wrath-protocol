//! Wire message: `CMSG_CHAR_DELETE` (C→S, opcode 0x0038).

use super::{CharacterError, decode_with, encode_with};
use crate::types::Guid;

/// Client request to delete a character, opcode `0x0038` (C→S).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCharDelete {
    character: Guid,
}
impl CmsgCharDelete {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0038;
    /// Constructs a deletion request with its complete GUID.
    pub const fn new(character: Guid) -> Self {
        Self { character }
    }
    /// Returns the character GUID.
    pub const fn character(&self) -> Guid {
        self.character
    }
    /// Decodes exactly one full GUID.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        decode_with(input, |r| Ok(Self::new(Guid::new(r.read_u64_le()?))))
    }
    /// Returns the exact body size.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }
    /// Encodes the complete body.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(8, |w| {
            w.write_u64_le(self.character.value())?;
            Ok(())
        })
    }
}
