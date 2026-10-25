//! `CMSG_CALENDAR_EVENT_SIGNUP` (C→S, opcode `0x04BA`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::CalendarEventId;

/// Calendar signup request with raw tentative marker.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarEventSignup {
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Raw tentative marker byte.
    pub tentative_marker: u8,
}

impl CmsgCalendarEventSignup {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x04BA;

    /// Decodes event ID and raw tentative marker.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            event_id: CalendarEventId::new(reader.read_u64_le()?),
            tentative_marker: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width body's length cannot overflow.
    pub const fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        Ok(9)
    }

    /// Encodes event ID and the unmodified marker byte.
    ///
    /// # Errors
    /// Returns allocation or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(9)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u8(self.tentative_marker)?;
        Ok(writer.finish())
    }
}
