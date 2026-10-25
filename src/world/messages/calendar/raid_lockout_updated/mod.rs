//! `SMSG_CALENDAR_RAID_LOCKOUT_UPDATED` (S→C, opcode `0x0471`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::PackedCalendarTime;

/// Lockout update with raw unsigned native map, difficulty, and duration words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarRaidLockoutUpdated {
    /// Raw packed event-time word.
    pub event_time: PackedCalendarTime,
    /// Raw unsigned map identifier.
    pub map_id: u32,
    /// Raw unsigned difficulty word.
    pub difficulty: u32,
    /// Raw unsigned old reset-duration word.
    pub old_reset_duration: u32,
    /// Raw unsigned new reset-duration word.
    pub new_reset_duration: u32,
}

impl SmsgCalendarRaidLockoutUpdated {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0471;

    /// Decodes packed time followed by four raw u32 words.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            event_time: PackedCalendarTime::from_bits(reader.read_u32_le()?),
            map_id: reader.read_u32_le()?,
            difficulty: reader.read_u32_le()?,
            old_reset_duration: reader.read_u32_le()?,
            new_reset_duration: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width body's length cannot overflow.
    pub const fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        Ok(20)
    }

    /// Encodes all raw words without gameplay validation.
    ///
    /// # Errors
    /// Returns allocation or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(20)?;
        writer.write_u32_le(self.event_time.bits())?;
        writer.write_u32_le(self.map_id)?;
        writer.write_u32_le(self.difficulty)?;
        writer.write_u32_le(self.old_reset_duration)?;
        writer.write_u32_le(self.new_reset_duration)?;
        Ok(writer.finish())
    }
}
