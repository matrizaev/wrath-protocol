//! `SMSG_CRITERIA_UPDATE` (S→C, opcode `0x046A`).

use super::AchievementError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, PackedCalendarTime};

/// Criteria-progress update body.
///
/// Wire layout: raw `u32` criterion ID, packed counter GUID, packed player
/// GUID, raw flags `u32`, packed-calendar `u32`, elapsed `u32`, and second raw
/// `u32`. No ID, flag, or timer policy is imposed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCriteriaUpdate {
    /// Raw criterion ID.
    pub criteria_id: u32,
    /// Raw packed counter GUID.
    pub counter: Guid,
    /// Player GUID associated with this update.
    pub player: Guid,
    /// Raw flags word, including unknown bits.
    pub flags: u32,
    /// Raw packed calendar word.
    pub occurred_at: PackedCalendarTime,
    /// Raw elapsed-time word.
    pub time_elapsed: u32,
    /// Raw second timer word.
    pub time_elapsed_2: u32,
}

impl SmsgCriteriaUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x046A;

    /// Decodes exactly one complete criteria update body.
    ///
    /// # Errors
    /// Returns a typed reader, packed-GUID, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, AchievementError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, AchievementError> {
        Ok(Self {
            criteria_id: reader.read_u32_le()?,
            counter: Guid::read_packed(reader)?,
            player: Guid::read_packed(reader)?,
            flags: reader.read_u32_le()?,
            occurred_at: PackedCalendarTime::from_bits(reader.read_u32_le()?),
            time_elapsed: reader.read_u32_le()?,
            time_elapsed_2: reader.read_u32_le()?,
        })
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns [`AchievementError::LengthOverflow`] if checked size arithmetic
    /// exceeds platform capacity.
    pub fn encoded_body_len(&self) -> Result<usize, AchievementError> {
        20_usize
            .checked_add(self.counter.encoded_packed_len())
            .and_then(|length| length.checked_add(self.player.encoded_packed_len()))
            .ok_or(AchievementError::LengthOverflow {
                field: "SMSG_CRITERIA_UPDATE body",
            })
    }

    /// Encodes complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or writer errors. No partial buffer
    /// escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, AchievementError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.criteria_id)?;
        self.counter.write_packed(&mut writer)?;
        self.player.write_packed(&mut writer)?;
        writer.write_u32_le(self.flags)?;
        writer.write_u32_le(self.occurred_at.bits())?;
        writer.write_u32_le(self.time_elapsed)?;
        writer.write_u32_le(self.time_elapsed_2)?;
        Ok(writer.finish())
    }
}
