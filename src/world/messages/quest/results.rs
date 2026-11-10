//! Server-to-client bodies: `SMSG_QUESTGIVER_STATUS` (`0x0183`),
//! `SMSG_QUESTGIVER_QUEST_COMPLETE` (`0x0191`), `SMSG_QUESTUPDATE_COMPLETE`
//! (`0x0198`), `SMSG_QUESTUPDATE_ADD_KILL` (`0x0199`), and
//! `SMSG_QUESTUPDATE_ADD_PVP_KILL` (`0x046F`).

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
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        Ok(Self {
            guid: Guid::read_full(reader)?,
            status: reader.read_u8()?,
        })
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

/// Quest reward summary (`SMSG_QUESTGIVER_QUEST_COMPLETE`, S→C, opcode
/// `0x0191`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestgiverQuestComplete {
    /// Completed quest identifier.
    pub quest_id: u32,
    /// Experience awarded for the quest.
    pub experience: u32,
    /// Signed copper reward represented as raw u32 bits.
    pub money: u32,
    /// Honor awarded for the quest.
    pub honor: u32,
    /// Talent points awarded for the quest.
    pub talents: u32,
    /// Arena points awarded for the quest.
    pub arena_points: u32,
}

impl SmsgQuestgiverQuestComplete {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0191;

    /// Decodes one complete 24-byte reward summary.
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
            experience: reader.read_u32_le()?,
            money: reader.read_u32_le()?,
            honor: reader.read_u32_le()?,
            talents: reader.read_u32_le()?,
            arena_points: reader.read_u32_le()?,
        })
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
        writer.write_u32_le(self.experience)?;
        writer.write_u32_le(self.money)?;
        writer.write_u32_le(self.honor)?;
        writer.write_u32_le(self.talents)?;
        writer.write_u32_le(self.arena_points)?;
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
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        Ok(Self {
            quest_id: reader.read_u32_le()?,
        })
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
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        Ok(Self {
            quest_id: reader.read_u32_le()?,
            creature_id: reader.read_u32_le()?,
            kill_count: reader.read_u32_le()?,
            required_kill_count: reader.read_u32_le()?,
            guid: Guid::read_full(reader)?,
        })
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

/// `PvP` quest-kill progress (`SMSG_QUESTUPDATE_ADD_PVP_KILL`, S→C, opcode
/// `0x046F`). The native client consumes quest ID and current count; the third
/// word carries required count (`players_slain` in wowm).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestUpdateAddPvpKill {
    /// Raw quest identifier.
    pub quest_id: u32,
    /// Raw current player-kill count.
    pub kill_count: u32,
    /// Raw required player-kill count (`players_slain` in wowm).
    pub required_count: u32,
}

impl SmsgQuestUpdateAddPvpKill {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x046F;

    /// Decodes one complete 12-byte body.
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
            kill_count: reader.read_u32_le()?,
            required_count: reader.read_u32_le()?,
        })
    }

    /// Returns exact 12-byte body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(12)
    }

    /// Encodes the three words without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u32_le(self.quest_id)?;
        writer.write_u32_le(self.kill_count)?;
        writer.write_u32_le(self.required_count)?;
        Ok(writer.finish())
    }
}
