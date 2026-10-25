//! `CMSG_CALENDAR_GET_EVENT` (C→S, opcode `0x042A`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::CalendarEventId;

/// Request for one calendar event.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarGetEvent {
    /// Requested calendar event identifier.
    pub event_id: CalendarEventId,
}

impl CmsgCalendarGetEvent {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x042A;

    /// Decodes one complete event-ID request.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            event_id: CalendarEventId::new(reader.read_u64_le()?),
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width body's length cannot overflow.
    pub const fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        Ok(8)
    }

    /// Encodes the event identifier as one little-endian u64.
    ///
    /// # Errors
    /// Returns allocation or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.event_id.value())?;
        Ok(writer.finish())
    }
}
