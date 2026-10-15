//! Wire message: `SMSG_BARBER_SHOP_RESULT` (S→C, opcode 0x0428).

use super::{CharacterError, decode_with, encode_with};

/// Barber-shop result body, opcode `0x0428` (S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBarberShopResult {
    result: u32,
}
impl SmsgBarberShopResult {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0428;
    /// Constructs a reply preserving its raw result word.
    pub const fn new(result: u32) -> Self {
        Self { result }
    }
    /// Returns the raw result word.
    #[must_use]
    pub const fn result(&self) -> u32 {
        self.result
    }
    /// Decodes one little-endian result word.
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
            w.write_u32_le(self.result)?;
            Ok(())
        })
    }
}
