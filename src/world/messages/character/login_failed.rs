//! Wire message: `SMSG_CHARACTER_LOGIN_FAILED` (S→C, opcode 0x0041).

use super::{CharacterError, decode_with, encode_with};

/// Server character-login failure reply, opcode `0x0041` (S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCharacterLoginFailed {
    result: u8,
}
impl SmsgCharacterLoginFailed {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0041;
    /// Constructs a reply preserving its raw result byte.
    pub const fn new(result: u8) -> Self {
        Self { result }
    }
    /// Returns the raw result byte.
    #[must_use]
    pub const fn result(&self) -> u8 {
        self.result
    }
    /// Decodes one result byte.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        decode_with(input, |r| Ok(Self::new(r.read_u8()?)))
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
