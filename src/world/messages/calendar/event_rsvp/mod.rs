//! `CMSG_CALENDAR_EVENT_RSVP` (C→S, opcode `0x0432`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, CalendarInviteId};

/// Event RSVP with raw u32 status value.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarEventRsvp {
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Invitation identifier.
    pub invite_id: CalendarInviteId,
    /// Raw status selector, preserving values outside known catalogs.
    pub status: u32,
}

impl CmsgCalendarEventRsvp {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0432;

    /// Decodes two u64 IDs and one raw u32 status.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            event_id: CalendarEventId::new(reader.read_u64_le()?),
            invite_id: CalendarInviteId::new(reader.read_u64_le()?),
            status: reader.read_u32_le()?,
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

    /// Encodes two IDs and the raw status word.
    ///
    /// # Errors
    /// Returns allocation or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(20)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u64_le(self.invite_id.value())?;
        writer.write_u32_le(self.status)?;
        Ok(writer.finish())
    }
}
