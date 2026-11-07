//! Wire message: `SMSG_QUESTGIVER_QUEST_LIST` (S→C, opcode `0x0185`).

use std::collections::TryReserveError;

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// One quest-menu entry with raw fixed fields and NUL-terminated title bytes.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct QuestListEntry {
    /// Raw quest identifier.
    pub quest_id: u32,
    /// Raw quest icon/status selector.
    pub icon: u32,
    /// Raw quest level.
    pub level: u32,
    /// Raw quest flags.
    pub flags: u32,
    /// Raw repeatable octet.
    pub repeatable: u8,
    /// Raw entry title, excluding wire NUL.
    pub title: WireCString,
}

/// Questgiver menu (`SMSG_QUESTGIVER_QUEST_LIST`, S→C, opcode `0x0185`).
///
/// Count is u8. Entry records are variable-width because each title is a
/// NUL-terminated byte string. Native's 32-entry backing storage is not applied
/// as a codec count cap; the complete declared list must fit the body.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestgiverQuestList {
    /// Full NPC GUID.
    pub npc_guid: Guid,
    /// Raw menu title, excluding wire NUL.
    pub title: WireCString,
    /// Raw player-emote delay.
    pub emote_delay: u32,
    /// Raw NPC emote.
    pub emote: u32,
    /// Quest entries in wire order.
    pub entries: Vec<QuestListEntry>,
}

impl SmsgQuestgiverQuestList {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0185;

    const FIXED_PREFIX_LEN: usize = 17;
    const MIN_ENTRY_LEN: usize = 18;

    /// Decodes one complete count-selected quest menu.
    ///
    /// Before allocation or iteration, u8 count is checked against the minimum
    /// entry width of 18 bytes (four u32s, repeatable u8, empty-title NUL).
    ///
    /// # Errors
    /// Returns typed truncation, count-feasibility, allocation, terminator, or
    /// trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        let npc_guid = Guid::read_full(reader)?;
        let title = read_c_string(reader)?;
        let emote_delay = reader.read_u32_le()?;
        let emote = reader.read_u32_le()?;
        let count = usize::from(reader.read_u8()?);
        let minimum_bytes =
            count
                .checked_mul(Self::MIN_ENTRY_LEN)
                .ok_or(QuestError::LengthOverflow {
                    field: "quest-menu minimum record bytes",
                })?;
        let remaining = reader.remaining()?;
        if minimum_bytes > remaining {
            return Err(QuestError::CountInfeasible {
                field: "quest-menu entries",
                count,
                needed: minimum_bytes,
                remaining,
            });
        }

        let mut entries = Vec::new();
        entries
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| QuestError::Allocation { source })?;
        for _ in 0..count {
            entries.push(QuestListEntry {
                quest_id: reader.read_u32_le()?,
                icon: reader.read_u32_le()?,
                level: reader.read_u32_le()?,
                flags: reader.read_u32_le()?,
                repeatable: reader.read_u8()?,
                title: read_c_string(reader)?,
            });
        }
        Ok(Self {
            npc_guid,
            title,
            emote_delay,
            emote,
            entries,
        })
    }

    /// Returns exact body length, deriving u8 entry count from the vector.
    ///
    /// # Errors
    /// Returns u8 count overflow, string terminator, or checked-size errors.
    #[must_use = "the encoded body length result must be handled"]
    pub fn encoded_body_len(&self) -> Result<usize, QuestError> {
        self.checked_count_and_len().map(|(_, length)| length)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns count, string, checked-size, or output-allocation errors; no
    /// partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let (count, body_len) = self.checked_count_and_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u64_le(self.npc_guid.value())?;
        write_c_string(&mut writer, &self.title)?;
        writer.write_u32_le(self.emote_delay)?;
        writer.write_u32_le(self.emote)?;
        writer.write_u8(count)?;
        for entry in &self.entries {
            writer.write_u32_le(entry.quest_id)?;
            writer.write_u32_le(entry.icon)?;
            writer.write_u32_le(entry.level)?;
            writer.write_u32_le(entry.flags)?;
            writer.write_u8(entry.repeatable)?;
            write_c_string(&mut writer, &entry.title)?;
        }
        Ok(writer.finish())
    }

    fn checked_count_and_len(&self) -> Result<(u8, usize), QuestError> {
        let count = u8::try_from(self.entries.len()).map_err(|_| QuestError::CountTooLarge {
            field: "quest-menu entries",
            count: self.entries.len(),
            maximum: u32::from(u8::MAX),
        })?;
        let mut body_len = Self::FIXED_PREFIX_LEN;
        body_len = add_string_length(body_len, &self.title)?;
        for entry in &self.entries {
            body_len = body_len.checked_add(17).ok_or(QuestError::LengthOverflow {
                field: "quest-menu entry fields",
            })?;
            body_len = add_string_length(body_len, &entry.title)?;
        }
        Ok((count, body_len))
    }
}

fn read_c_string(reader: &mut Reader<'_>) -> Result<WireCString, QuestError> {
    let bytes = WireCString::read_terminated_bytes(reader)?;
    WireCString::try_from_bytes(bytes).map_err(QuestError::from)
}

fn write_c_string(writer: &mut Writer, value: &WireCString) -> Result<(), QuestError> {
    value.write_terminated(writer).map_err(QuestError::from)
}

fn add_string_length(length: usize, value: &WireCString) -> Result<usize, QuestError> {
    length
        .checked_add(value.encoded_nul_len()?)
        .ok_or(QuestError::LengthOverflow {
            field: "quest-menu strings",
        })
}
