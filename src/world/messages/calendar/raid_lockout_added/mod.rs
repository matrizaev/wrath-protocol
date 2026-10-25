//! `SMSG_CALENDAR_RAID_LOCKOUT_ADDED` (S→C, opcode `0x043E`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarInstanceId, PackedCalendarTime};

/// Lockout-added response preserving native unsigned map and lockout words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarRaidLockoutAdded {
    /// Raw packed event-time word.
    pub event_time: PackedCalendarTime,
    /// Raw unsigned map identifier.
    pub map_id: u32,
    /// Raw unsigned difficulty.
    pub difficulty: u32,
    /// Raw unsigned reset duration.
    pub reset_duration: u32,
    /// Full instance identifier.
    pub instance_id: CalendarInstanceId,
}

impl SmsgCalendarRaidLockoutAdded {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x043E;

    /// Decodes packed time, unsigned map/difficulty/reset words, and full instance ID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            event_time: PackedCalendarTime::from_bits(reader.read_u32_le()?),
            map_id: reader.read_u32_le()?,
            difficulty: reader.read_u32_le()?,
            reset_duration: reader.read_u32_le()?,
            instance_id: CalendarInstanceId::new(reader.read_u64_le()?),
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width body's length cannot overflow.
    pub const fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        Ok(24)
    }

    /// Encodes the complete lockout record.
    ///
    /// # Errors
    /// Returns allocation or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(24)?;
        writer.write_u32_le(self.event_time.bits())?;
        writer.write_u32_le(self.map_id)?;
        writer.write_u32_le(self.difficulty)?;
        writer.write_u32_le(self.reset_duration)?;
        writer.write_u64_le(self.instance_id.value())?;
        Ok(writer.finish())
    }
}
