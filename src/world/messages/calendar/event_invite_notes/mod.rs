//! `SMSG_CALENDAR_EVENT_INVITE_NOTES` (S→C, opcode `0x0460`).

use super::CalendarError;
use super::common::{add_len, c_string_len};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, Guid, WireCString};

/// Invite-notes update with a raw clear-pending marker.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarEventInviteNotes {
    /// Invitee character GUID.
    pub invitee: Guid,
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Notes bytes; safe native-input maximum is 127 payload bytes.
    pub notes: WireCString,
    /// Raw clear-pending marker.
    pub clear_pending_marker: u8,
}

impl SmsgCalendarEventInviteNotes {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0460;

    /// Decodes packed GUID, event ID, bounded notes, and marker.
    ///
    /// Native code passes an oversized `GetString` limit into a 128-byte buffer;
    /// reject notes over 127 bytes rather than reproducing the native hazard.
    ///
    /// # Errors
    /// Returns truncation, string-bound, packed-GUID, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CalendarError> {
        let invitee = Guid::read_packed(reader)?;
        let event_id = CalendarEventId::new(reader.read_u64_le()?);
        let notes =
            WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(reader, 128, 1)?;
        let clear_pending_marker = reader.read_u8()?;
        Ok(Self {
            invitee,
            event_id,
            notes,
            clear_pending_marker,
        })
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns string-bound or checked-size failure.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        let length = add_len(9, self.invitee.encoded_packed_len(), "invite-notes body")?;
        add_len(
            length,
            c_string_len(&self.notes, "invite notes", Some(127))?,
            "invite-notes body",
        )
    }

    /// Encodes the bounded notes update.
    ///
    /// # Errors
    /// Returns string-bound, primitive, allocation, or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.invitee.write_packed(&mut writer)?;
        writer.write_u64_le(self.event_id.value())?;
        self.notes.write_terminated(&mut writer)?;
        writer.write_u8(self.clear_pending_marker)?;
        Ok(writer.finish())
    }
}
