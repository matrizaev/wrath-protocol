//! `SMSG_CALENDAR_EVENT_INVITE_REMOVED` (S→C, opcode `0x043B`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, Guid};

/// Invite-removal notification with raw flags and clear-pending marker.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarEventInviteRemoved {
    /// Invitee character GUID.
    pub invitee: Guid,
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Raw event flags.
    pub flags: u32,
    /// Raw clear-pending marker.
    pub clear_pending_marker: u8,
}

impl SmsgCalendarEventInviteRemoved {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x043B;

    /// Decodes packed GUID, event ID, flags, and marker.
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
            flags: reader.read_u32_le()?,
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
            .checked_add(13)
            .ok_or(CalendarError::LengthOverflow {
                field: "invite-removed body",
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
        writer.write_u32_le(self.flags)?;
        writer.write_u8(self.clear_pending_marker)?;
        Ok(writer.finish())
    }
}
