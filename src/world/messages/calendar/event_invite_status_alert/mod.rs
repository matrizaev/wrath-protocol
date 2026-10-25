//! `SMSG_CALENDAR_EVENT_INVITE_STATUS_ALERT` (S→C, opcode `0x0442`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, PackedCalendarTime};

/// Native client-reader layout for the invite-status alert.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarEventInviteStatusAlert {
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Raw packed event-time word.
    pub event_time: PackedCalendarTime,
    /// Raw flags, including unknown bits.
    pub flags: u32,
    /// Raw pending marker; native tests zero/nonzero, not strict boolean values.
    pub pending_marker: u8,
}

impl SmsgCalendarEventInviteStatusAlert {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0442;

    /// Decodes the exact 17-byte native reader layout.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure. Native reader evidence does
    /// not establish trailing-byte policy; strict suffix rejection follows the
    /// complete-body codec contract.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            event_id: CalendarEventId::new(reader.read_u64_le()?),
            event_time: PackedCalendarTime::from_bits(reader.read_u32_le()?),
            flags: reader.read_u32_le()?,
            pending_marker: reader.read_u8()?,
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

    /// Encodes the native field sequence while preserving raw values.
    ///
    /// # Errors
    /// Returns allocation or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(17)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u32_le(self.event_time.bits())?;
        writer.write_u32_le(self.flags)?;
        writer.write_u8(self.pending_marker)?;
        Ok(writer.finish())
    }
}
