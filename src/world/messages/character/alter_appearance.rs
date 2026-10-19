//! Wire message: `CMSG_ALTER_APPEARANCE` (C→S, opcode 0x0426).

use super::{CharacterError, decode_with, encode_with};

/// Client barber-shop appearance request, opcode `0x0426` (C→S).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAlterAppearance {
    /// Raw hair-style word.
    pub hair: u32,
    /// Raw hair-color word.
    pub hair_color: u32,
    /// Raw facial-hair word.
    pub facial_hair: u32,
}
impl CmsgAlterAppearance {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0426;
    /// Decodes three raw little-endian words.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        decode_with(input, |r| {
            Ok(Self {
                hair: r.read_u32_le()?,
                hair_color: r.read_u32_le()?,
                facial_hair: r.read_u32_le()?,
            })
        })
    }
    /// Returns the exact body size.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        12
    }
    /// Encodes the complete body.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(12, |w| {
            w.write_u32_le(self.hair)?;
            w.write_u32_le(self.hair_color)?;
            w.write_u32_le(self.facial_hair)?;
            Ok(())
        })
    }
}
