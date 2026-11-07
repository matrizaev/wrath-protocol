//! Quest-giver invalid-quest response (`SMSG_QUESTGIVER_QUEST_INVALID`, opcode `0x018F`).

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server response preserving raw quest-failure reason word.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestgiverQuestInvalid {
    reason: u32,
}

impl SmsgQuestgiverQuestInvalid {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x018F;

    /// Creates a response without filtering failure-reason values.
    pub const fn new(reason: u32) -> Self {
        Self { reason }
    }

    /// Returns raw failure-reason word.
    #[must_use]
    pub const fn reason(&self) -> u32 {
        self.reason
    }

    /// Decodes one complete four-byte little-endian body.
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
            reason: reader.read_u32_le()?,
        })
    }

    /// Returns exact fixed body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(4)
    }

    /// Encodes raw failure reason as little-endian u32.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.reason)?;
        Ok(writer.finish())
    }
}
