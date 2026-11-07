//! Quest timer failure notification (`SMSG_QUESTUPDATE_FAILEDTIMER`, opcode `0x0197`).

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server notification carrying raw quest ID whose timer failed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestUpdateFailedTimer {
    quest_id: u32,
}

impl SmsgQuestUpdateFailedTimer {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0197;

    /// Creates a timer-failure notification without catalog validation.
    pub const fn new(quest_id: u32) -> Self {
        Self { quest_id }
    }

    /// Returns raw quest ID.
    #[must_use]
    pub const fn quest_id(&self) -> u32 {
        self.quest_id
    }

    /// Decodes one complete four-byte little-endian quest ID.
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
        })
    }

    /// Returns exact fixed body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(4)
    }

    /// Encodes raw quest ID as a little-endian u32.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.quest_id)?;
        Ok(writer.finish())
    }
}
