//! `CMSG_CALENDAR_UPDATE_EVENT` (C→S, opcode `0x042E`).

use super::CalendarError;
use super::common::{add_len, c_string_len};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, CalendarInviteId, PackedCalendarTime, WireCString};

/// Complete event-update request.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarUpdateEvent {
    /// Updated event identifier.
    pub event_id: CalendarEventId,
    /// Moderator/owner invitation identifier.
    pub moderator_invite_id: CalendarInviteId,
    /// Raw title bytes, excluding NUL.
    pub title: WireCString,
    /// Raw description bytes, excluding NUL.
    pub description: WireCString,
    /// Raw event-type byte.
    pub event_type: u8,
    /// Raw repeat-option byte.
    pub repeat_option: u8,
    /// Maximum invite count value; not a codec cap.
    pub maximum_invites: u32,
    /// Signed dungeon/texture identifier.
    pub dungeon_id: i32,
    /// Raw packed event-time word.
    pub event_time: PackedCalendarTime,
    /// Raw packed timezone-time word.
    pub time_zone_time: PackedCalendarTime,
    /// Raw event flags, including unknown bits.
    pub flags: u32,
}

impl CmsgCalendarUpdateEvent {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x042E;

    /// Decodes the ordered event IDs, C strings, selectors, and time words.
    ///
    /// # Errors
    /// Returns reader, primitive, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let event_id = CalendarEventId::new(reader.read_u64_le()?);
        let moderator_invite_id = CalendarInviteId::new(reader.read_u64_le()?);
        let title = WireCString::read_from_reader_with_minimum_remaining(&mut reader, 23)?;
        let description = WireCString::read_from_reader_with_minimum_remaining(&mut reader, 22)?;
        let message = Self {
            event_id,
            moderator_invite_id,
            title,
            description,
            event_type: reader.read_u8()?,
            repeat_option: reader.read_u8()?,
            maximum_invites: reader.read_u32_le()?,
            dungeon_id: reader.read_i32_le()?,
            event_time: PackedCalendarTime::from_bits(reader.read_u32_le()?),
            time_zone_time: PackedCalendarTime::from_bits(reader.read_u32_le()?),
            flags: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns string-size or checked-length failure.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        let mut length = 38;
        length = add_len(
            length,
            c_string_len(&self.title, "update-event title", None)?,
            "update-event body",
        )?;
        add_len(
            length,
            c_string_len(&self.description, "update-event description", None)?,
            "update-event body",
        )
    }

    /// Encodes the full request without applying gameplay validation.
    ///
    /// # Errors
    /// Returns string-size, allocation, or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u64_le(self.moderator_invite_id.value())?;
        self.title.write_terminated(&mut writer)?;
        self.description.write_terminated(&mut writer)?;
        writer.write_u8(self.event_type)?;
        writer.write_u8(self.repeat_option)?;
        writer.write_u32_le(self.maximum_invites)?;
        writer.write_i32_le(self.dungeon_id)?;
        writer.write_u32_le(self.event_time.bits())?;
        writer.write_u32_le(self.time_zone_time.bits())?;
        writer.write_u32_le(self.flags)?;
        Ok(writer.finish())
    }
}
