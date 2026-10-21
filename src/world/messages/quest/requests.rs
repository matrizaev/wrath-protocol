//! Client-to-server bodies: `CMSG_QUEST_QUERY` (`0x005C`),
//! `CMSG_QUESTGIVER_STATUS_QUERY` (`0x0182`), `CMSG_QUESTGIVER_HELLO`
//! (`0x0184`), `CMSG_QUESTGIVER_QUERY_QUEST` (`0x0186`),
//! `CMSG_QUESTGIVER_ACCEPT_QUEST` (`0x0189`),
//! `CMSG_QUESTGIVER_COMPLETE_QUEST` (`0x018A`),
//! `CMSG_QUESTGIVER_REQUEST_REWARD` (`0x018C`), and
//! `CMSG_QUESTGIVER_CHOOSE_REWARD` (`0x018E`).

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Quest-template query (`CMSG_QUEST_QUERY`, C→S, opcode `0x005C`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQuestQuery {
    /// Raw quest identifier.
    pub quest_id: u32,
}

impl CmsgQuestQuery {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x005C;

    /// Decodes one complete 4-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self {
            quest_id: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(4)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.quest_id)?;
        Ok(writer.finish())
    }
}

/// Questgiver-status query (`CMSG_QUESTGIVER_STATUS_QUERY`, C→S, opcode `0x0182`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQuestgiverStatusQuery {
    /// Full questgiver GUID.
    pub guid: Guid,
}

impl CmsgQuestgiverStatusQuery {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0182;

    /// Decodes one complete 8-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self {
            guid: Guid::read_full(&mut reader)?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(8)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}

/// Questgiver greeting (`CMSG_QUESTGIVER_HELLO`, C→S, opcode `0x0184`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQuestgiverHello {
    /// Full questgiver GUID.
    pub guid: Guid,
}

impl CmsgQuestgiverHello {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0184;

    /// Decodes one complete 8-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self {
            guid: Guid::read_full(&mut reader)?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(8)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}

/// Questgiver-detail query (`CMSG_QUESTGIVER_QUERY_QUEST`, C→S, opcode `0x0186`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQuestgiverQueryQuest {
    /// Full questgiver GUID.
    pub guid: Guid,
    /// Raw quest identifier.
    pub quest_id: u32,
    /// Preserved unknown octet; native sender writes one.
    pub unknown: u8,
}

impl CmsgQuestgiverQueryQuest {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0186;

    /// Decodes one complete 13-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self {
            guid: Guid::read_full(&mut reader)?,
            quest_id: reader.read_u32_le()?,
            unknown: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(13)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(13)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.quest_id)?;
        writer.write_u8(self.unknown)?;
        Ok(writer.finish())
    }
}

/// Quest acceptance (`CMSG_QUESTGIVER_ACCEPT_QUEST`, C→S, opcode `0x0189`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQuestgiverAcceptQuest {
    /// Full questgiver GUID.
    pub guid: Guid,
    /// Raw quest identifier.
    pub quest_id: u32,
    /// Preserved unknown u32 word.
    pub unknown: u32,
}

impl CmsgQuestgiverAcceptQuest {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0189;

    /// Decodes one complete 16-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self {
            guid: Guid::read_full(&mut reader)?,
            quest_id: reader.read_u32_le()?,
            unknown: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(16)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(16)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.quest_id)?;
        writer.write_u32_le(self.unknown)?;
        Ok(writer.finish())
    }
}

/// Quest completion request (`CMSG_QUESTGIVER_COMPLETE_QUEST`, C→S, opcode `0x018A`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQuestgiverCompleteQuest {
    /// Full questgiver GUID.
    pub guid: Guid,
    /// Raw quest identifier.
    pub quest_id: u32,
}

impl CmsgQuestgiverCompleteQuest {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x018A;

    /// Decodes one complete 12-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self {
            guid: Guid::read_full(&mut reader)?,
            quest_id: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(12)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.quest_id)?;
        Ok(writer.finish())
    }
}

/// Quest reward request (`CMSG_QUESTGIVER_REQUEST_REWARD`, C→S, opcode `0x018C`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQuestgiverRequestReward {
    /// Full questgiver GUID.
    pub guid: Guid,
    /// Raw quest identifier.
    pub quest_id: u32,
}

impl CmsgQuestgiverRequestReward {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x018C;

    /// Decodes one complete 12-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self {
            guid: Guid::read_full(&mut reader)?,
            quest_id: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(12)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.quest_id)?;
        Ok(writer.finish())
    }
}

/// Quest reward selection (`CMSG_QUESTGIVER_CHOOSE_REWARD`, C→S, opcode `0x018E`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQuestgiverChooseReward {
    /// Full questgiver GUID.
    pub guid: Guid,
    /// Raw quest identifier.
    pub quest_id: u32,
    /// Raw selected reward index.
    pub reward: u32,
}

impl CmsgQuestgiverChooseReward {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x018E;

    /// Decodes one complete 16-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self {
            guid: Guid::read_full(&mut reader)?,
            quest_id: reader.read_u32_le()?,
            reward: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(16)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(16)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.quest_id)?;
        writer.write_u32_le(self.reward)?;
        Ok(writer.finish())
    }
}
