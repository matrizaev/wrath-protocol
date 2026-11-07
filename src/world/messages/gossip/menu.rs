//! Wire message: `SMSG_GOSSIP_MESSAGE` (S→C, opcode `0x017D`).

use std::collections::TryReserveError;

use super::GossipError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// One selectable option in a gossip menu.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GossipMenuEntry {
    /// Option identifier.
    pub id: u32,
    /// Raw client icon selector.
    pub item_icon: u8,
    /// Raw coded-flag octet; client tests bit 0.
    pub coded: u8,
    /// Required money in copper units.
    pub money_required: u32,
    /// Option label, excluding its NUL terminator.
    pub message: WireCString,
    /// Money confirmation label, excluding its NUL terminator.
    pub accept_text: WireCString,
}

/// One quest row embedded in a gossip menu.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GossipQuestEntry {
    /// Quest identifier.
    pub quest_id: u32,
    /// Raw client icon selector.
    pub quest_icon: u32,
    /// Raw quest level.
    pub level: u32,
    /// Quest flags, preserved without interpretation.
    pub flags: u32,
    /// Raw repeatable octet; client treats any nonzero value as true.
    pub repeatable: u8,
    /// Quest title, excluding its NUL terminator.
    pub title: WireCString,
}

/// Mixed gossip-option and quest menu (`SMSG_GOSSIP_MESSAGE`, S→C, opcode `0x017D`).
///
/// Body is full source GUID, menu and title IDs, u32-counted options, then a
/// u32-counted quest list. The native client clamps option count to 32, reads
/// at most those records, then reads quest count at that cursor. Decode follows
/// that cursor even when declared count exceeds 32; encode derives a canonical
/// count from content and rejects more than 32 options. Count feasibility is
/// checked against the clamped count before allocation.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGossipMessage {
    /// Full GUID of the gossip source.
    pub guid: Guid,
    /// Server-provided menu identifier.
    pub menu_id: u32,
    /// Localized title text identifier.
    pub title_text_id: u32,
    /// Options in wire order.
    pub gossips: Vec<GossipMenuEntry>,
    /// Quest rows in wire order.
    pub quests: Vec<GossipQuestEntry>,
}

impl SmsgGossipMessage {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x017D;

    const FIXED_LEN: usize = 24;
    const MAX_GOSSIP_OPTIONS: u32 = 32;
    const MAX_GOSSIP_QUESTS: u32 = 32;
    const OPTION_STRING_MAX_CONTENT_BYTES: usize = 2047;
    const OPTION_STRING_MAX_WIRE_BYTES: usize = 2048;
    const QUEST_TITLE_MAX_CONTENT_BYTES: usize = 511;
    const QUEST_TITLE_MAX_WIRE_BYTES: usize = 512;
    const MIN_GOSSIP_ENTRY_LEN: usize = 12;
    const MIN_QUEST_ENTRY_LEN: usize = 18;
    const MIN_QUEST_COUNT_LEN: usize = 4;

    /// Decodes one complete mixed menu.
    ///
    /// The u32 option count is clamped to the native client's 32-option
    /// processing limit before checking 12 minimum bytes per processed option
    /// plus the required quest-count field. Quest count is checked against 18
    /// minimum bytes per quest. Checks happen before reserve or iteration.
    /// A decoded oversized declaration is normalized to its processed records;
    /// re-encoding derives the canonical count from that content.
    ///
    /// # Errors
    /// Returns truncation, infeasible count, allocation, malformed string, or
    /// trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GossipError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GossipError> {
        let guid = Guid::read_full(reader)?;
        let menu_id = reader.read_u32_le()?;
        let title_text_id = reader.read_u32_le()?;
        let gossip_count_raw = reader.read_u32_le()?;
        let gossip_count = usize::try_from(gossip_count_raw.min(Self::MAX_GOSSIP_OPTIONS))
            .map_err(|_| GossipError::LengthOverflow {
                field: "gossip option count conversion",
            })?;
        ensure_count_fits(
            reader,
            "gossip options",
            gossip_count,
            Self::MIN_GOSSIP_ENTRY_LEN,
            Self::MIN_QUEST_COUNT_LEN,
        )?;

        let mut gossips = Vec::new();
        gossips
            .try_reserve_exact(gossip_count)
            .map_err(|source: TryReserveError| GossipError::Allocation { source })?;
        for _ in 0..gossip_count {
            let id = reader.read_u32_le()?;
            let item_icon = reader.read_u8()?;
            let coded = reader.read_u8()?;
            let money_required = reader.read_u32_le()?;
            let message = read_c_string(reader, Self::OPTION_STRING_MAX_WIRE_BYTES)?;
            let accept_text = read_c_string(reader, Self::OPTION_STRING_MAX_WIRE_BYTES)?;
            gossips.push(GossipMenuEntry {
                id,
                item_icon,
                coded,
                money_required,
                message,
                accept_text,
            });
        }

        let quest_count_raw = reader.read_u32_le()?;
        if quest_count_raw > Self::MAX_GOSSIP_QUESTS {
            let count =
                usize::try_from(quest_count_raw).map_err(|_| GossipError::LengthOverflow {
                    field: "gossip quest count conversion",
                })?;
            return Err(GossipError::CountTooLarge {
                field: "gossip quests",
                count,
                maximum: Self::MAX_GOSSIP_QUESTS,
            });
        }
        let quest_count =
            usize::try_from(quest_count_raw).map_err(|_| GossipError::LengthOverflow {
                field: "gossip quest count conversion",
            })?;
        ensure_count_fits(
            reader,
            "gossip quests",
            quest_count,
            Self::MIN_QUEST_ENTRY_LEN,
            0,
        )?;

        let mut quests = Vec::new();
        quests
            .try_reserve_exact(quest_count)
            .map_err(|source: TryReserveError| GossipError::Allocation { source })?;
        for _ in 0..quest_count {
            let quest_id = reader.read_u32_le()?;
            let quest_icon = reader.read_u32_le()?;
            let level = reader.read_u32_le()?;
            let flags = reader.read_u32_le()?;
            let repeatable = reader.read_u8()?;
            let title = read_c_string(reader, Self::QUEST_TITLE_MAX_WIRE_BYTES)?;
            quests.push(GossipQuestEntry {
                quest_id,
                quest_icon,
                level,
                flags,
                repeatable,
                title,
            });
        }
        Ok(Self {
            guid,
            menu_id,
            title_text_id,
            gossips,
            quests,
        })
    }

    /// Returns exact encoded body length, deriving both u32 counts.
    ///
    /// # Errors
    /// Returns native collection-count or string limits, count overflow, or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, GossipError> {
        self.checked_counts_and_len().map(|(_, _, length)| length)
    }

    /// Encodes body without opcode or frame header.
    ///
    /// Native option count, all other counts, string lengths, and aggregate
    /// size are checked before output allocation. Failure exposes no partial
    /// output buffer.
    ///
    /// # Errors
    /// Returns native collection-count or string limits, count overflow,
    /// checked-size, or allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GossipError> {
        let (gossip_count, quest_count, body_len) = self.checked_counts_and_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.menu_id)?;
        writer.write_u32_le(self.title_text_id)?;
        writer.write_u32_le(gossip_count)?;
        for entry in &self.gossips {
            writer.write_u32_le(entry.id)?;
            writer.write_u8(entry.item_icon)?;
            writer.write_u8(entry.coded)?;
            writer.write_u32_le(entry.money_required)?;
            write_c_string(&mut writer, &entry.message)?;
            write_c_string(&mut writer, &entry.accept_text)?;
        }
        writer.write_u32_le(quest_count)?;
        for entry in &self.quests {
            writer.write_u32_le(entry.quest_id)?;
            writer.write_u32_le(entry.quest_icon)?;
            writer.write_u32_le(entry.level)?;
            writer.write_u32_le(entry.flags)?;
            writer.write_u8(entry.repeatable)?;
            write_c_string(&mut writer, &entry.title)?;
        }
        Ok(writer.finish())
    }

    fn checked_counts_and_len(&self) -> Result<(u32, u32, usize), GossipError> {
        let gossip_count =
            u32::try_from(self.gossips.len()).map_err(|_| GossipError::CountTooLarge {
                field: "gossip options",
                count: self.gossips.len(),
                maximum: Self::MAX_GOSSIP_OPTIONS,
            })?;
        if gossip_count > Self::MAX_GOSSIP_OPTIONS {
            return Err(GossipError::CountTooLarge {
                field: "gossip options",
                count: self.gossips.len(),
                maximum: Self::MAX_GOSSIP_OPTIONS,
            });
        }
        let quest_count =
            u32::try_from(self.quests.len()).map_err(|_| GossipError::CountTooLarge {
                field: "gossip quests",
                count: self.quests.len(),
                maximum: Self::MAX_GOSSIP_QUESTS,
            })?;
        if quest_count > Self::MAX_GOSSIP_QUESTS {
            return Err(GossipError::CountTooLarge {
                field: "gossip quests",
                count: self.quests.len(),
                maximum: Self::MAX_GOSSIP_QUESTS,
            });
        }
        let mut body_len = Self::FIXED_LEN;
        for entry in &self.gossips {
            body_len = body_len
                .checked_add(10)
                .ok_or(GossipError::LengthOverflow {
                    field: "gossip option fields",
                })?;
            body_len = add_string_length(
                body_len,
                &entry.message,
                "gossip option message",
                Self::OPTION_STRING_MAX_CONTENT_BYTES,
            )?;
            body_len = add_string_length(
                body_len,
                &entry.accept_text,
                "gossip option accept text",
                Self::OPTION_STRING_MAX_CONTENT_BYTES,
            )?;
        }
        for entry in &self.quests {
            body_len = body_len
                .checked_add(17)
                .ok_or(GossipError::LengthOverflow {
                    field: "gossip quest fields",
                })?;
            body_len = add_string_length(
                body_len,
                &entry.title,
                "gossip quest title",
                Self::QUEST_TITLE_MAX_CONTENT_BYTES,
            )?;
        }
        Ok((gossip_count, quest_count, body_len))
    }
}

fn ensure_count_fits(
    reader: &Reader<'_>,
    field: &'static str,
    count: usize,
    minimum_entry_len: usize,
    required_suffix_len: usize,
) -> Result<(), GossipError> {
    let needed = count
        .checked_mul(minimum_entry_len)
        .and_then(|length| length.checked_add(required_suffix_len))
        .ok_or(GossipError::LengthOverflow {
            field: "gossip count feasibility",
        })?;
    let remaining = reader.remaining()?;
    if needed > remaining {
        return Err(GossipError::CountInfeasible {
            field,
            count,
            needed,
            remaining,
        });
    }
    Ok(())
}

fn read_c_string(
    reader: &mut Reader<'_>,
    maximum_wire_bytes: usize,
) -> Result<WireCString, GossipError> {
    let bytes = reader.c_string_with_wire_limit(maximum_wire_bytes)?;
    WireCString::try_from_bytes(bytes).map_err(GossipError::from)
}

fn write_c_string(writer: &mut Writer, value: &WireCString) -> Result<(), GossipError> {
    value.write_terminated(writer).map_err(GossipError::from)
}

fn add_string_length(
    length: usize,
    value: &WireCString,
    field: &'static str,
    maximum_content_bytes: usize,
) -> Result<usize, GossipError> {
    ensure_string_length(value, field, maximum_content_bytes)?;
    length
        .checked_add(value.encoded_nul_len()?)
        .ok_or(GossipError::LengthOverflow {
            field: "gossip strings",
        })
}

fn ensure_string_length(
    value: &WireCString,
    field: &'static str,
    maximum: usize,
) -> Result<(), GossipError> {
    let length = value.as_bytes().len();
    if length > maximum {
        return Err(GossipError::StringTooLong {
            field,
            length,
            maximum,
        });
    }
    Ok(())
}
