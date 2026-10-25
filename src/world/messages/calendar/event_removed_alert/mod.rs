//! `SMSG_CALENDAR_EVENT_REMOVED_ALERT` (S→C, opcode `0x0443`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, PackedCalendarTime};

/// Event-removal alert with a raw clear-pending marker.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarEventRemovedAlert {
    /// Raw clear-pending marker.
    pub clear_pending_marker: u8,
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Raw packed event-time word.
    pub event_time: PackedCalendarTime,
}

impl SmsgCalendarEventRemovedAlert {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0443;

    /// Decodes marker, event ID, and packed time.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            clear_pending_marker: reader.read_u8()?,
            event_id: CalendarEventId::new(reader.read_u64_le()?),
            event_time: PackedCalendarTime::from_bits(reader.read_u32_le()?),
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width body's length cannot overflow.
    pub const fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        Ok(13)
    }

    /// Encodes marker, event ID, and packed time.
    ///
    /// # Errors
    /// Returns allocation or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(13)?;
        writer.write_u8(self.clear_pending_marker)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u32_le(self.event_time.bits())?;
        Ok(writer.finish())
    }
}
