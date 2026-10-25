//! `CMSG_CALENDAR_EVENT_INVITE` (C→S, opcode `0x0431`).

use super::CalendarError;
use super::common::{add_len, c_string_len};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, CalendarInviteId, WireCString};

/// Invitation request with raw native marker bytes.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarEventInvite {
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Moderator/owner invitation identifier.
    pub moderator_invite_id: CalendarInviteId,
    /// Character-name bytes, excluding NUL.
    pub character_name: WireCString,
    /// Raw new-event marker.
    pub new_event_marker: u8,
    /// Raw guild-event marker.
    pub guild_event_marker: u8,
}

impl CmsgCalendarEventInvite {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0431;

    /// Decodes the IDs, NUL-terminated name, and two raw marker bytes.
    ///
    /// # Errors
    /// Returns reader, primitive, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let event_id = CalendarEventId::new(reader.read_u64_le()?);
        let moderator_invite_id = CalendarInviteId::new(reader.read_u64_le()?);
        let character_name = WireCString::read_from_reader_with_minimum_remaining(&mut reader, 2)?;
        let message = Self {
            event_id,
            moderator_invite_id,
            character_name,
            new_event_marker: reader.read_u8()?,
            guild_event_marker: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns string-size or checked-length failure.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        add_len(
            18,
            c_string_len(&self.character_name, "invite character name", None)?,
            "event invite body",
        )
    }

    /// Encodes the native request without interpreting marker values.
    ///
    /// # Errors
    /// Returns string-size, allocation, or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u64_le(self.moderator_invite_id.value())?;
        self.character_name.write_terminated(&mut writer)?;
        writer.write_u8(self.new_event_marker)?;
        writer.write_u8(self.guild_event_marker)?;
        Ok(writer.finish())
    }
}
