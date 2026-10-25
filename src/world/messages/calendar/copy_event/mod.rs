//! `CMSG_CALENDAR_COPY_EVENT` (C→S, opcode `0x0430`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, CalendarInviteId, PackedCalendarTime};

/// Copies one event to a raw packed-calendar time.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarCopyEvent {
    /// Copied event identifier.
    pub event_id: CalendarEventId,
    /// Copied invitation identifier.
    pub invite_id: CalendarInviteId,
    /// Target packed calendar-time word.
    pub time: PackedCalendarTime,
}

impl CmsgCalendarCopyEvent {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0430;

    /// Decodes two u64 IDs and one packed-time word.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            event_id: CalendarEventId::new(reader.read_u64_le()?),
            invite_id: CalendarInviteId::new(reader.read_u64_le()?),
            time: PackedCalendarTime::from_bits(reader.read_u32_le()?),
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

    /// Encodes both IDs and the raw calendar-time word.
    ///
    /// # Errors
    /// Returns allocation or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(20)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u64_le(self.invite_id.value())?;
        writer.write_u32_le(self.time.bits())?;
        Ok(writer.finish())
    }
}
