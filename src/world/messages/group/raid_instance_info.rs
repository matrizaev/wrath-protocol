//! Saved raid-instance records (`SMSG_RAID_INSTANCE_INFO`, `0x02CC`).

use std::collections::TryReserveError;

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::codec::{ReadError, WriteError};

const RECORD_LEN: usize = 22;

/// One saved instance record with raw difficulty, flags, and reset-time values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct RaidInstanceInfo {
    /// Raw map identifier.
    pub map_id: u32,
    /// Raw difficulty word.
    pub difficulty: u32,
    /// Raw eight-byte instance identifier.
    pub instance_id: u64,
    /// Raw expired byte.
    pub expired: u8,
    /// Raw extended byte.
    pub extended: u8,
    /// Raw seconds-until-reset word.
    pub time_until_reset: u32,
}

/// Saved-instance list response with count derived from its records.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRaidInstanceInfo {
    entries: Vec<RaidInstanceInfo>,
}

impl SmsgRaidInstanceInfo {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02CC;

    /// Constructs a response with an entry count representable by native `u32`.
    ///
    /// # Errors
    /// Returns an error if record count exceeds its wire field.
    pub fn try_new(entries: Vec<RaidInstanceInfo>) -> Result<Self, GroupError> {
        u32::try_from(entries.len()).map_err(|_| GroupError::InvalidRaidInstanceCount {
            actual: entries.len(),
        })?;
        Ok(Self { entries })
    }

    /// Borrows saved-instance records in transmitted order.
    #[must_use]
    pub fn entries(&self) -> &[RaidInstanceInfo] {
        &self.entries
    }

    /// Decodes a `u32` record count and all fixed-width records.
    ///
    /// Count multiplication and input feasibility are checked before allocation.
    ///
    /// # Errors
    /// Returns truncation, trailing-byte, count-overflow, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        let count =
            usize::try_from(reader.read_u32_le()?).map_err(|_| ReadError::LengthOverflow {
                field: "raid-instance record count",
            })?;
        let records_len = count
            .checked_mul(RECORD_LEN)
            .ok_or(ReadError::LengthOverflow {
                field: "raid-instance record bytes",
            })?;
        reader.require_remaining(records_len)?;
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(count)
            .map_err(|source: TryReserveError| ReadError::Allocation { source })?;
        for _ in 0..count {
            entries.push(RaidInstanceInfo {
                map_id: reader.read_u32_le()?,
                difficulty: reader.read_u32_le()?,
                instance_id: reader.read_u64_le()?,
                expired: reader.read_u8()?,
                extended: reader.read_u8()?,
                time_until_reset: reader.read_u32_le()?,
            });
        }
        Self::try_new(entries)
    }

    /// Returns checked body size including count and all records.
    ///
    /// # Errors
    /// Returns count-width or checked-size errors.
    pub fn encoded_body_len(&self) -> Result<usize, GroupError> {
        u32::try_from(self.entries.len()).map_err(|_| GroupError::InvalidRaidInstanceCount {
            actual: self.entries.len(),
        })?;
        let records_len =
            self.entries
                .len()
                .checked_mul(RECORD_LEN)
                .ok_or(WriteError::LengthOverflow {
                    field: "raid-instance record bytes",
                })?;
        records_len
            .checked_add(4)
            .ok_or(WriteError::LengthOverflow {
                field: "raid-instance info body",
            })
            .map_err(GroupError::from)
    }

    /// Encodes count followed by each fixed-width record.
    ///
    /// # Errors
    /// Returns count-width, checked-size, allocation, or write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let count = u32::try_from(self.entries.len()).map_err(|_| {
            GroupError::InvalidRaidInstanceCount {
                actual: self.entries.len(),
            }
        })?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(count)?;
        for entry in &self.entries {
            writer.write_u32_le(entry.map_id)?;
            writer.write_u32_le(entry.difficulty)?;
            writer.write_u64_le(entry.instance_id)?;
            writer.write_u8(entry.expired)?;
            writer.write_u8(entry.extended)?;
            writer.write_u32_le(entry.time_until_reset)?;
        }
        Ok(writer.finish())
    }
}
