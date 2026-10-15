//! Wire message: `CMSG_ALTER_APPEARANCE` (C→S, opcode 0x0426).

use super::{CharacterError, decode_with, encode_with};

/// Client barber-shop appearance request, opcode `0x0426` (C→S).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAlterAppearance {
    hair: u32,
    hair_color: u32,
    facial_hair: u32,
}
impl CmsgAlterAppearance {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0426;
    /// Constructs raw hair, color, and facial-hair words.
    pub const fn new(hair: u32, hair_color: u32, facial_hair: u32) -> Self {
        Self {
            hair,
            hair_color,
            facial_hair,
        }
    }
    /// Returns hair style.
    #[must_use]
    pub const fn hair(&self) -> u32 {
        self.hair
    }
    /// Returns hair color.
    #[must_use]
    pub const fn hair_color(&self) -> u32 {
        self.hair_color
    }
    /// Returns facial hair.
    #[must_use]
    pub const fn facial_hair(&self) -> u32 {
        self.facial_hair
    }
    /// Decodes three raw little-endian words.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        decode_with(input, |r| {
            Ok(Self::new(
                r.read_u32_le()?,
                r.read_u32_le()?,
                r.read_u32_le()?,
            ))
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
