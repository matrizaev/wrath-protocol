//! Wire message: `SMSG_CHAR_DELETE` (S→C, opcode 0x003C).

use super::{CharacterError, encode_with};
use crate::codec::reader::Reader;

/// Server reply to character deletion, opcode `0x003C` (S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCharDelete {
    /// Raw result byte.
    pub result: u8,
}
impl SmsgCharDelete {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x003C;
    /// Decodes one result byte.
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
            result: reader.read_u8()?,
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
