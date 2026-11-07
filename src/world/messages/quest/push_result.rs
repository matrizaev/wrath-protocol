//! Direction-specific quest-share result bodies for `MSG_QUEST_PUSH_RESULT` (`0x0276`).

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client-to-server quest-share result (`MSG_QUEST_PUSH_RESULT`, C→S).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQuestPushResult {
    /// Full quest-sharer GUID.
    pub guid: Guid,
    /// Raw quest identifier included only in client-to-server body.
    pub quest_id: u32,
    /// Raw result selector; unknown values are preserved.
    pub result: u8,
}

impl CmsgQuestPushResult {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0276;

    /// Decodes one complete 13-byte client-to-server body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self {
            guid: Guid::read_full(&mut reader)?,
            quest_id: reader.read_u32_le()?,
            result: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width body has no length calculation failure.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(13)
    }

    /// Encodes the client-to-server body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(13)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.quest_id)?;
        writer.write_u8(self.result)?;
        Ok(writer.finish())
    }
}

/// Server-to-client quest-share result (`MSG_QUEST_PUSH_RESULT`, S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestPushResult {
    /// Full quest-sharer GUID.
    pub guid: Guid,
    /// Raw result selector; unknown values are preserved.
    pub result: u8,
}

impl SmsgQuestPushResult {
    /// Bidirectional message opcode.
    pub const OPCODE: u16 = 0x0276;

    /// Decodes one complete 9-byte server-to-client body.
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
            guid: Guid::read_full(reader)?,
            result: reader.read_u8()?,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width body has no length calculation failure.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(9)
    }

    /// Encodes the server-to-client body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(9)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u8(self.result)?;
        Ok(writer.finish())
    }
}
