//! `SMSG_CALENDAR_SEND_NUM_PENDING` (S→C, opcode `0x0448`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server response carrying the raw pending-event count.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarSendNumPending {
    /// Raw pending-event count.
    pub pending_events: u32,
}

impl SmsgCalendarSendNumPending {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0448;

    /// Decodes one complete u32 count response.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            pending_events: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width body's length cannot overflow.
    pub const fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        Ok(4)
    }

    /// Encodes one little-endian u32 count.
    ///
    /// # Errors
    /// Returns allocation or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.pending_events)?;
        Ok(writer.finish())
    }
}
