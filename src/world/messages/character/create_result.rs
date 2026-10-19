//! Wire message: `SMSG_CHAR_CREATE` (S→C, opcode 0x003A).

use super::{CharacterError, decode_with, encode_with};

/// Server reply to character creation, opcode `0x003A` (S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCharCreate {
    /// Raw result byte.
    pub result: u8,
}
impl SmsgCharCreate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x003A;
    /// Decodes one result byte.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        decode_with(input, |r| {
            Ok(Self {
                result: r.read_u8()?,
            })
        })
    }
    /// Returns the exact body size.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        1
    }
    /// Encodes the complete body.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(1, |w| {
            w.write_u8(self.result)?;
            Ok(())
        })
    }
}
