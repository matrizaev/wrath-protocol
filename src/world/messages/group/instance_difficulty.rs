//! Instance-difficulty notification body.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server instance-difficulty notification (`SMSG_INSTANCE_DIFFICULTY`,
/// S→C, opcode `0x033B`). Both words remain raw; the second is not
/// canonicalized to `bool`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgInstanceDifficulty {
    /// Raw difficulty word.
    pub difficulty: u32,
    /// Raw dynamic-difficulty word.
    pub dynamic_difficulty: u32,
}

impl SmsgInstanceDifficulty {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x033B;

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
            difficulty: reader.read_u32_le()?,
            dynamic_difficulty: reader.read_u32_le()?,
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
        writer.write_u32_le(self.difficulty)?;
        writer.write_u32_le(self.dynamic_difficulty)?;
        Ok(writer.finish())
    }
}
