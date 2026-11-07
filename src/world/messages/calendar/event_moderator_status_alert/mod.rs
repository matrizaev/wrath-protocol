//! `SMSG_CALENDAR_EVENT_MODERATOR_STATUS_ALERT` (S→C, opcode `0x0445`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, Guid};

/// Moderator-status alert preserving raw rank and marker values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarEventModeratorStatusAlert {
    /// Invitee character GUID.
    pub invitee: Guid,
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Raw rank/status byte.
    pub rank: u8,
    /// Raw clear-pending marker.
    pub clear_pending_marker: u8,
}

impl SmsgCalendarEventModeratorStatusAlert {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0445;

    /// Decodes packed GUID, event ID, rank, and marker.
    ///
    /// # Errors
    /// Returns reader, packed-GUID, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CalendarError> {
        Ok(Self {
            invitee: Guid::read_packed(reader)?,
            event_id: CalendarEventId::new(reader.read_u64_le()?),
            rank: reader.read_u8()?,
            clear_pending_marker: reader.read_u8()?,
        })
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns packed-length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        self.invitee
            .encoded_packed_len()
            .checked_add(10)
            .ok_or(CalendarError::LengthOverflow {
                field: "moderator-status alert body",
            })
    }

    /// Encodes the complete notification.
    ///
    /// # Errors
    /// Returns primitive, allocation, or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.invitee.write_packed(&mut writer)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u8(self.rank)?;
        writer.write_u8(self.clear_pending_marker)?;
        Ok(writer.finish())
    }
}
