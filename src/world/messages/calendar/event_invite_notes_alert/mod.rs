//! `SMSG_CALENDAR_EVENT_INVITE_NOTES_ALERT` (S→C, opcode `0x0461`).

use super::CalendarError;
use super::common::{add_len, c_string_len};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, WireCString};

/// Invite-notes alert with bounded raw note bytes.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarEventInviteNotesAlert {
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Notes bytes; safe native-input maximum is 127 payload bytes.
    pub notes: WireCString,
}

impl SmsgCalendarEventInviteNotesAlert {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0461;

    /// Decodes event ID and one bounded NUL-terminated notes field.
    ///
    /// # Errors
    /// Returns truncation, string-bound, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CalendarError> {
        let event_id = CalendarEventId::new(reader.read_u64_le()?);
        let notes = WireCString::read_from_reader_with_wire_limit(reader, 128)?;
        Ok(Self { event_id, notes })
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns string-bound or checked-size failure.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        add_len(
            8,
            c_string_len(&self.notes, "invite-notes alert", Some(127))?,
            "invite-notes alert body",
        )
    }

    /// Encodes event ID and bounded notes.
    ///
    /// # Errors
    /// Returns string-bound, allocation, or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.event_id.value())?;
        self.notes.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}
