//! Instance-save-created server notification body.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Instance-save-created notification (`SMSG_INSTANCE_SAVE_CREATED`, S→C,
/// opcode `0x02CB`). The word remains raw; native UI behavior is not codec policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInstanceSaveCreated {
    /// Raw native notification word.
    pub value: u32,
}

impl SmsgInstanceSaveCreated {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02CB;

    /// Decodes exactly one raw little-endian word.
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
            value: reader.read_u32_le()?,
        })
    }

    /// Returns exact four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        4
    }

    /// Encodes the raw little-endian word.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.value)?;
        Ok(writer.finish())
    }
}
