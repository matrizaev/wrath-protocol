//! Quest force-removal notification (`SMSG_QUEST_FORCE_REMOVE`, opcode `0x021E`).

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server-to-client quest force-removal notification.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestForceRemove {
    quest_id: u32,
}

impl SmsgQuestForceRemove {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x021E;

    /// Creates a notification preserving raw quest-ID bits.
    pub const fn new(quest_id: u32) -> Self {
        Self { quest_id }
    }

    /// Returns raw quest ID without catalog validation.
    #[must_use]
    pub const fn quest_id(&self) -> u32 {
        self.quest_id
    }

    /// Decodes exactly one little-endian u32 quest ID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        Ok(Self {
            quest_id: reader.read_u32_le()?,
        })
    }

    /// Returns the fixed four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes the raw quest ID as little-endian u32.
    ///
    /// # Errors
    /// Returns output-allocation errors. No partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.quest_id)?;
        Ok(writer.finish())
    }
}
