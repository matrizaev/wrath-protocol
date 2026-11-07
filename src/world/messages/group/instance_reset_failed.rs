//! Instance-reset failure notification body.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server instance-reset failure (`SMSG_INSTANCE_RESET_FAILED`, S→C, opcode
/// `0x031F`). Reason and map fields stay raw; enum membership and map
/// availability belong to application handling.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInstanceResetFailed {
    /// Raw failure reason word.
    pub reason: u32,
    /// Raw map identifier.
    pub map_id: u32,
}

impl SmsgInstanceResetFailed {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x031F;

    /// Decodes exactly two raw little-endian words.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        Ok(Self {
            reason: reader.read_u32_le()?,
            map_id: reader.read_u32_le()?,
        })
    }

    /// Returns exact eight-byte body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        8
    }

    /// Encodes both raw little-endian words.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.reason)?;
        writer.write_u32_le(self.map_id)?;
        Ok(writer.finish())
    }
}
