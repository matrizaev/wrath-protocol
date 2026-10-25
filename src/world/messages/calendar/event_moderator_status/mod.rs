//! `CMSG_CALENDAR_EVENT_MODERATOR_STATUS` (C→S, opcode `0x0435`).

use super::CalendarError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, CalendarInviteId, Guid};

/// Sets one invite's raw u32 moderator rank in native wire order.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarEventModeratorStatus {
    /// Invitee character GUID.
    pub invitee: Guid,
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Invitation identifier.
    pub invite_id: CalendarInviteId,
    /// Moderator/owner invitation identifier.
    pub moderator_invite_id: CalendarInviteId,
    /// Raw four-byte moderator-rank selector.
    pub rank: u32,
}

impl CmsgCalendarEventModeratorStatus {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0435;

    /// Decodes packed GUID, three u64 IDs, and u32 rank.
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
            rank: reader.read_u32_le()?,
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
                field: "moderator-status body",
            })
    }

    /// Encodes the native packed-GUID, ID, and rank layout.
    ///
    /// # Errors
    /// Returns allocation, writer, or packed-GUID failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.invitee.write_packed(&mut writer)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u64_le(self.invite_id.value())?;
        writer.write_u64_le(self.moderator_invite_id.value())?;
        writer.write_u32_le(self.rank)?;
        Ok(writer.finish())
    }
}
