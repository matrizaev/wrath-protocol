//! `SMSG_CALENDAR_EVENT_INVITE` (S→C, opcode `0x043A`).

use super::{CalendarError, CalendarInviteResponseTime};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, CalendarInviteId, Guid};

/// Invitation notification with the native invite-type-conditioned time word.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarEventInvite {
    /// Invitee character GUID.
    pub invitee: Guid,
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Invitation identifier.
    pub invite_id: CalendarInviteId,
    /// Raw character level byte.
    pub level: u8,
    /// Raw invitation-status byte.
    pub status: u8,
    /// Validated invite-type selector and optional response-time word.
    pub invite_time: CalendarInviteResponseTime,
    /// Raw clear-pending marker.
    pub clear_pending_marker: u8,
}

impl SmsgCalendarEventInvite {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x043A;

    /// Decodes the conditional invite response-time layout.
    ///
    /// # Errors
    /// Returns truncation, packed-GUID, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CalendarError> {
        let invitee = Guid::read_packed(reader)?;
        let event_id = CalendarEventId::new(reader.read_u64_le()?);
        let invite_id = CalendarInviteId::new(reader.read_u64_le()?);
        let level = reader.read_u8()?;
        let status = reader.read_u8()?;
        let invite_type = reader.read_u8()?;
        let response_time = if invite_type == 1 {
            CalendarInviteResponseTime::with_time(reader.read_u32_le()?)
        } else {
            CalendarInviteResponseTime::without_time(invite_type)?
        };
        let clear_pending_marker = reader.read_u8()?;
        Ok(Self {
            invitee,
            event_id,
            invite_id,
            level,
            status,
            invite_time: response_time,
            clear_pending_marker,
        })
    }

    /// Returns exact checked body length.
    ///
    /// # Errors
    /// Returns checked body-size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        let time_length = if self.invite_time.response_time().is_some() {
            4
        } else {
            0
        };
        self.invitee
            .encoded_packed_len()
            .checked_add(20)
            .and_then(|length| length.checked_add(time_length))
            .ok_or(CalendarError::LengthOverflow {
                field: "calendar event invite body",
            })
    }

    /// Encodes the conditional response-time word and raw markers.
    ///
    /// # Errors
    /// Returns primitive, allocation, or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.invitee.write_packed(&mut writer)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u64_le(self.invite_id.value())?;
        writer.write_u8(self.level)?;
        writer.write_u8(self.status)?;
        writer.write_u8(self.invite_time.invite_type())?;
        if let Some(response_time) = self.invite_time.response_time() {
            writer.write_u32_le(response_time)?;
        }
        writer.write_u8(self.clear_pending_marker)?;
        Ok(writer.finish())
    }
}
