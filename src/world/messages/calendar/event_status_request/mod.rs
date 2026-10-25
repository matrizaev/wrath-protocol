//! `CMSG_CALENDAR_EVENT_STATUS` (C→S, opcode `0x0434`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, CalendarInviteId, Guid};

/// Sets one invite's raw u32 status using native packed-GUID and ID order.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarEventStatus {
    /// Invitee character GUID.
    pub invitee: Guid,
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Invitation identifier.
    pub invite_id: CalendarInviteId,
    /// Moderator/owner invitation identifier.
    pub moderator_invite_id: CalendarInviteId,
    /// Raw four-byte status selector.
    pub status: u32,
}

impl CmsgCalendarEventStatus {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0434;

    /// Decodes packed GUID, three u64 IDs, and u32 status.
    ///
    /// # Errors
    /// Returns reader, packed-GUID, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            invitee: Guid::read_packed(&mut reader)?,
            event_id: CalendarEventId::new(reader.read_u64_le()?),
            invite_id: CalendarInviteId::new(reader.read_u64_le()?),
            moderator_invite_id: CalendarInviteId::new(reader.read_u64_le()?),
            status: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns checked-size failure.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        self.invitee
            .encoded_packed_len()
            .checked_add(28)
            .ok_or(CalendarError::LengthOverflow {
                field: "event-status body",
            })
    }

    /// Encodes the native packed-GUID, ID, and selector layout.
    ///
    /// # Errors
    /// Returns allocation, writer, or packed-GUID failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.invitee.write_packed(&mut writer)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u64_le(self.invite_id.value())?;
        writer.write_u64_le(self.moderator_invite_id.value())?;
        writer.write_u32_le(self.status)?;
        Ok(writer.finish())
    }
}
