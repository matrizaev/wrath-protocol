//! `SMSG_MINIGAME_STATE` (S→C, opcode `0x02F7`).

use super::DanceMinigameError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Nine raw board cells and trailing unknown octet.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMinigameState {
    /// Raw board bytes in native order.
    pub board: [u8; 9],
    /// Trailing raw unknown byte.
    pub unknown: u8,
}

impl SmsgMinigameState {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02F7;

    /// Decodes exactly nine board bytes and one unknown byte.
    ///
    /// # Errors
    /// Returns a typed error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, DanceMinigameError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, DanceMinigameError> {
        Ok(Self {
            board: reader.read_array()?,
            unknown: reader.read_u8()?,
        })
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        10
    }

    /// Encodes the fixed ten-byte body.
    ///
    /// # Errors
    /// Returns a typed error if output allocation or writing fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, DanceMinigameError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_bytes(&self.board)?;
        writer.write_u8(self.unknown)?;
        Ok(writer.finish())
    }
}
