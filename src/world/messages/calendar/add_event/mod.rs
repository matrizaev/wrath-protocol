//! `CMSG_CALENDAR_ADD_EVENT` (C→S, opcode `0x042D`).

use super::common::{add_len, c_string_len, count_u32, read_count, records_vec};
use super::{CalendarAddEventInviteList, CalendarAddInvitee, CalendarError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, PackedCalendarTime, WireCString};

/// Add-event request with the native bit-`0x40` invite-list branch.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCalendarAddEvent {
    /// Raw title bytes, excluding wire NUL.
    pub title: WireCString,
    /// Raw description bytes, excluding wire NUL.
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
    /// Flag-selected invite-list branch, preserving all flag bits.
    pub invite_list: CalendarAddEventInviteList,
}

impl CmsgCalendarAddEvent {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x042D;

    /// Decodes the native conditional invite-list layout.
    ///
    /// The invite count and records exist only when bit `0x40` is clear.
    ///
    /// # Errors
    /// Returns reader, primitive, allocation, count, or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let title = WireCString::read_from_reader_with_minimum_remaining(&mut reader, 23)?;
        let description = WireCString::read_from_reader_with_minimum_remaining(&mut reader, 22)?;
        let event_type = reader.read_u8()?;
        let repeat_option = reader.read_u8()?;
        let maximum_invites = reader.read_u32_le()?;
        let dungeon_id = reader.read_i32_le()?;
        let event_time = PackedCalendarTime::from_bits(reader.read_u32_le()?);
        let time_zone_time = PackedCalendarTime::from_bits(reader.read_u32_le()?);
        let flags = reader.read_u32_le()?;
        let invite_list = if flags & 0x40 == 0 {
            let count = read_count(&mut reader, "CMSG_CALENDAR_ADD_EVENT invitees", 3, 0)?;
            let mut invitees = records_vec(count, "CMSG_CALENDAR_ADD_EVENT invitees")?;
            for _ in 0..count {
                invitees.push(CalendarAddInvitee {
                    character: Guid::read_packed(&mut reader)?,
                    status: reader.read_u8()?,
                    rank: reader.read_u8()?,
                });
            }
            CalendarAddEventInviteList::with_invitees(flags, invitees)?
        } else {
            CalendarAddEventInviteList::without_invitees(flags)?
        };

        reader.finish()?;
        Ok(Self {
            title,
            description,
            event_type,
            repeat_option,
            maximum_invites,
            dungeon_id,
            event_time,
            time_zone_time,
            invite_list,
        })
    }

    /// Returns checked complete-body length.
    ///
    /// # Errors
    /// Returns length, count-width, or string-bound failure.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        let invitees = self.invite_list.invitees();
        let mut length = c_string_len(&self.title, "add-event title", None)?;
        length = add_len(
            length,
            c_string_len(&self.description, "add-event description", None)?,
            "add-event body",
        )?;
        length = add_len(length, 22, "add-event fixed fields")?;
        if let Some(invitees) = invitees {
            count_u32(invitees.len(), "CMSG_CALENDAR_ADD_EVENT invitees")?;
            length = add_len(length, 4, "add-event invite count")?;
            for invitee in invitees {
                length = add_len(
                    length,
                    invitee.character.encoded_packed_len(),
                    "add-event packed GUID",
                )?;
                length = add_len(length, 2, "add-event invite selectors")?;
            }
        }
        Ok(length)
    }

    /// Encodes the native conditional invite-list layout.
    ///
    /// # Errors
    /// Returns string, count, allocation, or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let length = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(length)?;
        self.title.write_terminated(&mut writer)?;
        self.description.write_terminated(&mut writer)?;
        writer.write_u8(self.event_type)?;
        writer.write_u8(self.repeat_option)?;
        writer.write_u32_le(self.maximum_invites)?;
        writer.write_i32_le(self.dungeon_id)?;
        writer.write_u32_le(self.event_time.bits())?;
        writer.write_u32_le(self.time_zone_time.bits())?;
        writer.write_u32_le(self.invite_list.flags())?;
        if let Some(invitees) = self.invite_list.invitees() {
            writer.write_u32_le(count_u32(
                invitees.len(),
                "CMSG_CALENDAR_ADD_EVENT invitees",
            )?)?;
            for invitee in invitees {
                invitee.character.write_packed(&mut writer)?;
                writer.write_u8(invitee.status)?;
                writer.write_u8(invitee.rank)?;
            }
        }
        Ok(writer.finish())
    }
}
