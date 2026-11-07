//! Wire message: `SMSG_BARBER_SHOP_RESULT` (S→C, opcode 0x0428).

use super::{CharacterError, encode_with};
use crate::codec::reader::Reader;

/// Barber-shop result body, opcode `0x0428` (S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBarberShopResult {
    /// Raw result word.
    pub result: u32,
}
impl SmsgBarberShopResult {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0428;
    /// Decodes one little-endian result word.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CharacterError> {
        Ok(Self {
            result: reader.read_u32_le()?,
        })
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
