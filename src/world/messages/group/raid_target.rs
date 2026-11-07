//! Raid-target icon updates in both message directions.

use std::collections::TryReserveError;
use std::num::NonZeroU8;

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::codec::{ReadError, WriteError};
use crate::types::Guid;

const ENTRY_LEN: usize = 9;

/// Raid-target icon index for a set operation, excluding request sentinel `0xFF`.
///
/// Values `0..=0xFE` are retained without interpreting application-defined icons.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct RaidTargetIndex(u8);

impl RaidTargetIndex {
    /// Returns raw index byte.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

impl TryFrom<u8> for RaidTargetIndex {
    type Error = GroupError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        if value == u8::MAX {
            Err(GroupError::InvalidRaidTargetIndex { value })
        } else {
            Ok(Self(value))
        }
    }
}

/// One raw raid-target icon index and full target GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct RaidTargetEntry {
    /// Raw icon index; native reader ignores indices at or above eight.
    pub index: u8,
    /// Full eight-byte target GUID.
    pub target: Guid,
}

/// Client raid-target update (`MSG_RAID_TARGET_UPDATE`, C→S, opcode `0x0321`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum CmsgRaidTargetUpdate {
    /// Request current icon list; body is sentinel byte `0xFF` only.
    RequestIcons,
    /// Set one icon to a full GUID.
    Set {
        /// Validated raw icon index; request sentinel `0xFF` cannot occur.
        target_index: RaidTargetIndex,
        /// Full target GUID.
        target: Guid,
    },
}

impl CmsgRaidTargetUpdate {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0321;

    /// Decodes one request-sentinel byte or index plus full GUID.
    ///
    /// # Errors
    /// Returns truncation, trailing-byte, or malformed-body errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let target_index = reader.read_u8()?;
        let message = if target_index == u8::MAX {
            Self::RequestIcons
        } else {
            Self::Set {
                target_index: RaidTargetIndex::try_from(target_index)?,
                target: Guid::read_full(&mut reader)?,
            }
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        match self {
            Self::RequestIcons => 1,
            Self::Set { .. } => 9,
        }
    }

    /// Encodes the request sentinel or validated index and GUID.
    ///
    /// # Errors
    /// Returns a typed output allocation/write error without exposing partial output.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        match self {
            Self::RequestIcons => writer.write_u8(u8::MAX)?,
            Self::Set {
                target_index,
                target,
            } => {
                writer.write_u8(target_index.get())?;
                writer.write_u64_le(target.value())?;
            }
        }
        Ok(writer.finish())
    }
}

/// Server raid-target update (`MSG_RAID_TARGET_UPDATE`, S→C, opcode `0x0321`).
/// Full-list messages carry nonzero marker then zero or more entries; partial
/// messages carry zero marker, setter GUID, then zero or more entries.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum SmsgRaidTargetUpdate {
    /// Full-list/clear update; preserves any nonzero raw marker.
    Full {
        /// Raw nonzero full-list marker.
        marker: NonZeroU8,
        /// Zero or more raw icon/GUID entries until body end.
        entries: Vec<RaidTargetEntry>,
    },
    /// Partial update; native layout includes setter GUID before entries.
    Partial {
        /// Full GUID of player who changed icons.
        setter: Guid,
        /// Raw icon/GUID entries until body end.
        entries: Vec<RaidTargetEntry>,
    },
}

impl SmsgRaidTargetUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0321;

    /// Decodes marker, optional setter GUID, and all complete remaining entries.
    ///
    /// Trailing entry bytes must be a multiple of nine. Entry count is inferred
    /// from bounded input before allocation; no application roster cap is used.
    ///
    /// # Errors
    /// Returns truncation, trailing-byte, malformed-entry, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        let marker = reader.read_u8()?;
        match NonZeroU8::new(marker) {
            Some(marker) => Ok(Self::Full {
                marker,
                entries: read_entries(reader)?,
            }),
            None => Ok(Self::Partial {
                setter: Guid::read_full(reader)?,
                entries: read_entries(reader)?,
            }),
        }
    }

    /// Returns exact body length with checked entry-count arithmetic.
    ///
    /// # Errors
    /// Returns a typed size-overflow error.
    pub fn encoded_body_len(&self) -> Result<usize, GroupError> {
        let (prefix_len, entries) = match self {
            Self::Full { entries, .. } => (1_usize, entries),
            Self::Partial { entries, .. } => (9_usize, entries),
        };
        let entries_len =
            entries
                .len()
                .checked_mul(ENTRY_LEN)
                .ok_or(WriteError::LengthOverflow {
                    field: "raid-target entry bytes",
                })?;
        prefix_len
            .checked_add(entries_len)
            .ok_or(WriteError::LengthOverflow {
                field: "raid-target update body",
            })
            .map_err(GroupError::from)
    }

    /// Encodes marker, optional setter GUID, and every raw entry.
    ///
    /// # Errors
    /// Returns a typed size, allocation, or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        match self {
            Self::Full { marker, entries } => {
                writer.write_u8(marker.get())?;
                write_entries(&mut writer, entries)?;
            }
            Self::Partial { setter, entries } => {
                writer.write_u8(0)?;
                writer.write_u64_le(setter.value())?;
                write_entries(&mut writer, entries)?;
            }
        }
        Ok(writer.finish())
    }
}

fn read_entries(reader: &mut Reader<'_>) -> Result<Vec<RaidTargetEntry>, GroupError> {
    let remaining = reader.remaining()?;
    let remainder = remaining % ENTRY_LEN;
    if remainder != 0 {
        let complete_bytes = remaining
            .checked_sub(remainder)
            .ok_or(ReadError::LengthOverflow {
                field: "raid-target complete entry bytes",
            })?;
        let offset =
            reader
                .position()
                .checked_add(complete_bytes)
                .ok_or(ReadError::LengthOverflow {
                    field: "raid-target partial entry offset",
                })?;
        return Err(ReadError::Truncated {
            offset,
            needed: ENTRY_LEN,
            remaining: remainder,
        }
        .into());
    }
    let count = remaining / ENTRY_LEN;
    let mut entries = Vec::new();
    entries
        .try_reserve_exact(count)
        .map_err(|source: TryReserveError| ReadError::Allocation { source })?;
    for _ in 0..count {
        entries.push(RaidTargetEntry {
            index: reader.read_u8()?,
            target: Guid::read_full(reader)?,
        });
    }
    Ok(entries)
}

fn write_entries(writer: &mut Writer, entries: &[RaidTargetEntry]) -> Result<(), GroupError> {
    for entry in entries {
        writer.write_u8(entry.index)?;
        writer.write_u64_le(entry.target.value())?;
    }
    Ok(())
}
