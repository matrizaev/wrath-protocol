//! Exploration experience notification (`SMSG_EXPLORATION_EXPERIENCE`, opcode `0x01F8`).

use super::ProgressionError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server notification carrying raw area ID and awarded experience words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgExplorationExperience {
    area_id: u32,
    experience: u32,
}

impl SmsgExplorationExperience {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01F8;

    /// Creates the two-word notification without content validation.
    pub const fn new(area_id: u32, experience: u32) -> Self {
        Self {
            area_id,
            experience,
        }
    }

    /// Returns raw area ID.
    #[must_use]
    pub const fn area_id(&self) -> u32 {
        self.area_id
    }

    /// Returns raw experience amount.
    #[must_use]
    pub const fn experience(&self) -> u32 {
        self.experience
    }

    /// Decodes exactly two little-endian u32 words.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ProgressionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ProgressionError> {
        Ok(Self {
            area_id: reader.read_u32_le()?,
            experience: reader.read_u32_le()?,
        })
    }

    /// Returns fixed eight-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }

    /// Encodes area ID then experience as raw little-endian words.
    ///
    /// # Errors
    /// Returns output-allocation errors. No partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, ProgressionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.area_id)?;
        writer.write_u32_le(self.experience)?;
        Ok(writer.finish())
    }
}
