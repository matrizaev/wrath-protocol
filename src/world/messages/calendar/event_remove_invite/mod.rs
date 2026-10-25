//! `CMSG_CALENDAR_EVENT_REMOVE_INVITE` (C→S, opcode `0x0433`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, CalendarInviteId, Guid};

/// Removes one invite using native packed-GUID and ID order.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarEventRemoveInvite {
    /// Invitee character GUID.
    pub invitee: Guid,
    /// Invitation being removed.
    pub invite_id: CalendarInviteId,
    /// Moderator/owner invitation identifier.
    pub moderator_invite_id: CalendarInviteId,
    /// Event identifier.
    pub event_id: CalendarEventId,
}

impl CmsgCalendarEventRemoveInvite {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0433;

    /// Decodes packed invitee GUID followed by three full u64 IDs.
    ///
    /// # Errors
    /// Returns reader, packed-GUID, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self {
            invitee: Guid::read_packed(&mut reader)?,
            invite_id: CalendarInviteId::new(reader.read_u64_le()?),
            moderator_invite_id: CalendarInviteId::new(reader.read_u64_le()?),
            event_id: CalendarEventId::new(reader.read_u64_le()?),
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
            .checked_add(24)
            .ok_or(CalendarError::LengthOverflow {
                field: "remove-invite body",
            })
    }

    /// Encodes packed invitee GUID and the native ID sequence.
    ///
    /// # Errors
    /// Returns allocation, writer, or packed-GUID failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.invitee.write_packed(&mut writer)?;
        writer.write_u64_le(self.invite_id.value())?;
        writer.write_u64_le(self.moderator_invite_id.value())?;
        writer.write_u64_le(self.event_id.value())?;
        Ok(writer.finish())
    }
}
