//! Quest-giver failure response (`SMSG_QUESTGIVER_QUEST_FAILED`, opcode `0x0192`).

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server response preserving raw quest ID and failure-reason words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestgiverQuestFailed {
    quest_id: u32,
    reason: u32,
}

impl SmsgQuestgiverQuestFailed {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0192;

    /// Creates a response without validating quest or reason catalogs.
    pub const fn new(quest_id: u32, reason: u32) -> Self {
        Self { quest_id, reason }
    }

    /// Returns raw quest ID.
    #[must_use]
    pub const fn quest_id(&self) -> u32 {
        self.quest_id
    }

    /// Returns raw failure reason, including values absent from wowm's enum.
    #[must_use]
    pub const fn reason(&self) -> u32 {
        self.reason
    }

    /// Decodes one complete eight-byte body containing two little-endian words.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        Ok(Self {
            quest_id: reader.read_u32_le()?,
            reason: reader.read_u32_le()?,
        })
    }

    /// Returns exact fixed body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(8)
    }

    /// Encodes quest ID and reason as raw little-endian u32 values.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u32_le(self.quest_id)?;
        writer.write_u32_le(self.reason)?;
        Ok(writer.finish())
    }
}
