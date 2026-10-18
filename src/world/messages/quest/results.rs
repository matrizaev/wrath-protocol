//! Server-to-client bodies: `SMSG_QUESTGIVER_STATUS` (`0x0183`),
//! `SMSG_QUESTGIVER_QUEST_COMPLETE` (`0x0191`), `SMSG_QUESTUPDATE_COMPLETE`
//! (`0x0198`), and `SMSG_QUESTUPDATE_ADD_KILL` (`0x0199`).

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Questgiver status (`SMSG_QUESTGIVER_STATUS`, S→C, opcode `0x0183`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestgiverStatus {
    /// Full questgiver GUID.
    pub guid: Guid,
    /// Raw native status octet; unknown values are retained.
    pub status: u8,
}

impl SmsgQuestgiverStatus {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0183;

    /// Decodes one complete 9-byte native body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self {
            guid: Guid::read_full(&mut reader)?,
            status: reader.read_u8()?,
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
        Ok(9)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(9)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u8(self.status)?;
        Ok(writer.finish())
    }
}

/// Quest completion rewards (`SMSG_QUESTGIVER_QUEST_COMPLETE`, S→C, opcode `0x0191`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestgiverQuestComplete {
    /// Raw quest identifier.
    pub quest_id: u32,
    /// Raw experience reward.
    pub experience_reward: u32,
    /// Raw money reward.
    pub money_reward: u32,
    /// Raw honor reward.
    pub honor_reward: u32,
    /// Raw talent reward.
    pub talent_reward: u32,
    /// Raw arena-point reward.
    pub arena_point_reward: u32,
}

impl SmsgQuestgiverQuestComplete {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0191;

    /// Decodes one complete 24-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self {
            quest_id: reader.read_u32_le()?,
            experience_reward: reader.read_u32_le()?,
            money_reward: reader.read_u32_le()?,
            honor_reward: reader.read_u32_le()?,
            talent_reward: reader.read_u32_le()?,
            arena_point_reward: reader.read_u32_le()?,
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
        Ok(24)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(24)?;
        writer.write_u32_le(self.quest_id)?;
        writer.write_u32_le(self.experience_reward)?;
        writer.write_u32_le(self.money_reward)?;
        writer.write_u32_le(self.honor_reward)?;
        writer.write_u32_le(self.talent_reward)?;
        writer.write_u32_le(self.arena_point_reward)?;
        Ok(writer.finish())
    }
}

/// Quest-complete progress notification (`SMSG_QUESTUPDATE_COMPLETE`, S→C, opcode `0x0198`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestUpdateComplete {
    /// Raw quest identifier.
    pub quest_id: u32,
}

impl SmsgQuestUpdateComplete {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0198;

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

/// Quest kill-progress notification (`SMSG_QUESTUPDATE_ADD_KILL`, S→C, opcode `0x0199`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestUpdateAddKill {
    /// Raw quest identifier.
    pub quest_id: u32,
    /// Raw creature or objective identifier.
    pub creature_id: u32,
    /// Raw current objective count.
    pub kill_count: u32,
    /// Raw required objective count.
    pub required_kill_count: u32,
    /// Full objective GUID.
    pub guid: Guid,
}

impl SmsgQuestUpdateAddKill {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0199;

    /// Decodes one complete 24-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self {
            quest_id: reader.read_u32_le()?,
            creature_id: reader.read_u32_le()?,
            kill_count: reader.read_u32_le()?,
            required_kill_count: reader.read_u32_le()?,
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
        Ok(24)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(24)?;
        writer.write_u32_le(self.quest_id)?;
        writer.write_u32_le(self.creature_id)?;
        writer.write_u32_le(self.kill_count)?;
        writer.write_u32_le(self.required_kill_count)?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
