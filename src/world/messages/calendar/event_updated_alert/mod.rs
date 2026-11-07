//! `SMSG_CALENDAR_EVENT_UPDATED_ALERT` (S→C, opcode `0x0444`).

use super::CalendarError;
use super::common::{add_len, c_string_len};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, PackedCalendarTime, WireCString};

/// Full event-updated alert; body fields do not depend on client event state.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarEventUpdatedAlert {
    /// Raw show-alert marker.
    pub show_alert_marker: u8,
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Old packed event time.
    pub old_event_time: PackedCalendarTime,
    /// Raw event flags.
    pub flags: u32,
    /// New packed event time.
    pub new_event_time: PackedCalendarTime,
    /// Raw event-type byte.
    pub event_type: u8,
    /// Signed dungeon/texture identifier.
    pub dungeon_id: i32,
    /// Event title; native destination capacity is 128 bytes including NUL.
    pub title: WireCString,
    /// Event description; native destination capacity is 1024 bytes including NUL.
    pub description: WireCString,
    /// Raw repeat-option byte.
    pub repeat_option: u8,
    /// Maximum invite count value; not a codec cap.
    pub maximum_invites: u32,
    /// Raw packed timezone-time word.
    pub time_zone_time: PackedCalendarTime,
}

impl SmsgCalendarEventUpdatedAlert {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0444;

    /// Decodes the entire update-alert body, including fields a native client
    /// may skip when no matching event is active.
    ///
    /// # Errors
    /// Returns reader, string-bound, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CalendarError> {
        let show_alert_marker = reader.read_u8()?;
        let event_id = CalendarEventId::new(reader.read_u64_le()?);
        let old_event_time = PackedCalendarTime::from_bits(reader.read_u32_le()?);
        let flags = reader.read_u32_le()?;
        let new_event_time = PackedCalendarTime::from_bits(reader.read_u32_le()?);
        let event_type = reader.read_u8()?;
        let dungeon_id = reader.read_i32_le()?;
        let title =
            WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(reader, 128, 10)?;
        let description =
            WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(reader, 1024, 9)?;
        Ok(Self {
            show_alert_marker,
            event_id,
            old_event_time,
            flags,
            new_event_time,
            event_type,
            dungeon_id,
            title,
            description,
            repeat_option: reader.read_u8()?,
            maximum_invites: reader.read_u32_le()?,
            time_zone_time: PackedCalendarTime::from_bits(reader.read_u32_le()?),
        })
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns string-bound or checked-size failure.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        let mut length = 35;
        length = add_len(
            length,
            c_string_len(&self.title, "updated-alert title", Some(127))?,
            "updated-alert body",
        )?;
        add_len(
            length,
            c_string_len(&self.description, "updated-alert description", Some(1023))?,
            "updated-alert body",
        )
    }

    /// Encodes every field in native wire order.
    ///
    /// # Errors
    /// Returns string-bound, allocation, or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.show_alert_marker)?;
        writer.write_u64_le(self.event_id.value())?;
        writer.write_u32_le(self.old_event_time.bits())?;
        writer.write_u32_le(self.flags)?;
        writer.write_u32_le(self.new_event_time.bits())?;
        writer.write_u8(self.event_type)?;
        writer.write_i32_le(self.dungeon_id)?;
        self.title.write_terminated(&mut writer)?;
        self.description.write_terminated(&mut writer)?;
        writer.write_u8(self.repeat_option)?;
        writer.write_u32_le(self.maximum_invites)?;
        writer.write_u32_le(self.time_zone_time.bits())?;
        Ok(writer.finish())
    }
}
