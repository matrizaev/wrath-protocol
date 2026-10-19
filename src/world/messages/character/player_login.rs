//! Wire message: `CMSG_PLAYER_LOGIN` (C→S, opcode 0x003D).

use super::{CharacterError, decode_with, encode_with};
use crate::types::Guid;

/// Client request to enter a character, opcode `0x003D` (C→S).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPlayerLogin {
    /// Complete character GUID.
    pub character: Guid,
}
impl CmsgPlayerLogin {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x003D;
    /// Decodes exactly one full GUID.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        decode_with(input, |r| {
            Ok(Self {
                character: Guid::new(r.read_u64_le()?),
            })
        })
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
