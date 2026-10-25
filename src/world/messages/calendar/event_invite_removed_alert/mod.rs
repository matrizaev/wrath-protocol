//! `SMSG_CALENDAR_EVENT_INVITE_REMOVED_ALERT` (S→C, opcode `0x0441`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, PackedCalendarTime};

/// Invite-removed alert preserving event flags and raw status.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarEventInviteRemovedAlert {
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Raw packed event-time word.
    pub event_time: PackedCalendarTime,
    /// Raw event flags.
    pub flags: u32,
    /// Raw invitation-status byte.
    pub status: u8,
}

impl SmsgCalendarEventInviteRemovedAlert {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0441;

    /// Decodes the fixed-width alert body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            event_id: CalendarEventId::new(reader.read_u64_le()?),
            event_time: PackedCalendarTime::from_bits(reader.read_u32_le()?),
            flags: reader.read_u32_le()?,
            status: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width body's length cannot overflow.
    pub const fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        Ok(17)
    }

    /// Encodes the fixed-width alert body.
    ///
    /// # Errors
    /// Returns allocation or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(17)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u32_le(self.event_time.bits())?;
        writer.write_u32_le(self.flags)?;
        writer.write_u8(self.status)?;
        Ok(writer.finish())
    }
}
