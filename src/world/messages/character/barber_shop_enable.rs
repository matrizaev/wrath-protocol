//! Wire message: `SMSG_ENABLE_BARBER_SHOP` (S→C, opcode 0x0427).

use super::{CharacterError, encode_with};
use crate::codec::reader::Reader;

/// Empty server notification enabling the barber shop, opcode `0x0427` (S→C).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgEnableBarberShop;
impl SmsgEnableBarberShop {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0427;
    /// Constructs the empty notification.
    pub const fn new() -> Self {
        Self
    }
    /// Decodes an exact empty body.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if input is truncated, malformed, or contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, CharacterError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader);
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
    }
    /// Returns the exact empty-body size.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }
    /// Encodes the empty body.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(0, |_| Ok(()))
    }
}
