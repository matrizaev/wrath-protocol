//! Wire message: `SMSG_REALM_SPLIT` (S→C, opcode 0x038B).

use super::{CharacterError, add_len, c_string_len, encode_with, read_c_string, write_c_string};
use crate::codec::reader::Reader;
use crate::types::WireCString;

/// Server realm-split status body, opcode `0x038B` (S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgRealmSplit {
    /// Raw realm identifier.
    pub realm_id: u32,
    /// Raw split-state word.
    pub state: u32,
    /// Split-date bytes excluding NUL.
    pub split_date: WireCString,
}
impl SmsgRealmSplit {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x038B;
    /// Decodes the two words followed by a NUL-terminated date.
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
            realm_id: reader.read_u32_le()?,
            state: reader.read_u32_le()?,
            split_date: read_c_string(reader)?,
        })
    }
    /// Returns the checked exact body size.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if the checked encoded size cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, CharacterError> {
        add_len(8, c_string_len(&self.split_date)?, "SMSG_REALM_SPLIT")
    }
    /// Encodes the complete body.
    ///
    /// # Errors
    ///
    /// Returns [`CharacterError`] if checked size calculation or output-buffer preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, CharacterError> {
        encode_with(self.encoded_body_len()?, |w| {
            w.write_u32_le(self.realm_id)?;
            w.write_u32_le(self.state)?;
            write_c_string(&self.split_date, w)
        })
    }
}
