//! `SMSG_CALENDAR_SEND_EVENT` (S→C, opcode `0x0437`).

use super::common::{add_len, c_string_len, count_u32, read_count, records_vec};
use super::{CalendarError, CalendarEvent, CalendarInvite};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{CalendarEventId, CalendarInviteId, Guid, PackedCalendarTime, WireCString};

/// Full calendar-event response.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarSendEvent {
    /// Raw response-type byte.
    pub send_type: u8,
    /// Event and invite data.
    pub event: CalendarEvent,
}

impl SmsgCalendarSendEvent {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0437;

    /// Decodes the complete event and counted invite list.
    ///
    /// Native client destinations include 128-byte titles, 1024-byte
    /// descriptions, and 128-byte notes buffers. Notes over 127 payload bytes
    /// are rejected rather than reproducing the native oversized-copy hazard.
    ///
    /// # Errors
    /// Returns reader, primitive, count, allocation, string-bound, or trailing
    /// byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CalendarError> {
        let send_type = reader.read_u8()?;
        let creator = Guid::read_packed(reader)?;
        let event_id = CalendarEventId::new(reader.read_u64_le()?);
        let title =
            WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(reader, 128, 31)?;
        let description =
            WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(reader, 1024, 30)?;
        let event_type = reader.read_u8()?;
        let repeat_option = reader.read_u8()?;
        let maximum_invites = reader.read_u32_le()?;
        let dungeon_id = reader.read_u32_le()?;
        let flags = reader.read_u32_le()?;
        let event_time = PackedCalendarTime::from_bits(reader.read_u32_le()?);
        let time_zone_time = PackedCalendarTime::from_bits(reader.read_u32_le()?);
        let guild_id = reader.read_u32_le()?;
        let invite_count = read_count(reader, "calendar event invites", 18, 0)?;
        let mut invites = records_vec(invite_count, "calendar event invites")?;
        for index in 0..invite_count {
            let remaining = invite_count
                .checked_sub(index)
                .and_then(|count| count.checked_sub(1))
                .ok_or(CalendarError::LengthOverflow {
                    field: "calendar invite suffix count",
                })?;
            let suffix = remaining
                .checked_mul(18)
                .ok_or(CalendarError::LengthOverflow {
                    field: "calendar invite suffix",
                })?;
            let invited_guid = Guid::read_packed(reader)?;
            let level = reader.read_u8()?;
            let status = reader.read_u8()?;
            let rank = reader.read_u8()?;
            let invite_type = reader.read_u8()?;
            let invite_id = CalendarInviteId::new(reader.read_u64_le()?);
            let response_time = reader.read_u32_le()?;
            let notes = WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(
                reader, 128, suffix,
            )?;
            invites.push(CalendarInvite {
                invitee: invited_guid,
                level,
                status,
                rank,
                invite_type,
                invite_id,
                response_time,
                notes,
            });
        }
        Ok(Self {
            send_type,
            event: CalendarEvent {
                creator,
                event_id,
                title,
                description,
                event_type,
                repeat_option,
                maximum_invites,
                dungeon_id,
                flags,
                event_time,
                time_zone_time,
                guild_id,
                invites,
            },
        })
    }

    /// Returns checked complete-body length, deriving the invite count.
    ///
    /// # Errors
    /// Returns count-width, string-bound, allocation-independent size failure.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        count_u32(self.event.invites.len(), "calendar event invites")?;
        let mut length = add_len(
            39,
            self.event.creator.encoded_packed_len(),
            "calendar event body",
        )?;
        length = add_len(
            length,
            c_string_len(&self.event.title, "calendar event title", Some(127))?,
            "calendar event body",
        )?;
        length = add_len(
            length,
            c_string_len(
                &self.event.description,
                "calendar event description",
                Some(1023),
            )?,
            "calendar event body",
        )?;
        for invite in &self.event.invites {
            length = add_len(length, 16, "calendar invite fixed fields")?;
            length = add_len(
                length,
                invite.invitee.encoded_packed_len(),
                "calendar invitee GUID",
            )?;
            length = add_len(
                length,
                c_string_len(&invite.notes, "calendar invite notes", Some(127))?,
                "calendar invite",
            )?;
        }
        Ok(length)
    }

    /// Encodes the full event response and derived invitation count.
    ///
    /// # Errors
    /// Returns count-width, string-bound, primitive, allocation, or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.send_type)?;
        self.event.creator.write_packed(&mut writer)?;
        writer.write_u64_le(self.event.event_id.value())?;
        self.event.title.write_terminated(&mut writer)?;
        self.event.description.write_terminated(&mut writer)?;
        writer.write_u8(self.event.event_type)?;
        writer.write_u8(self.event.repeat_option)?;
        writer.write_u32_le(self.event.maximum_invites)?;
        writer.write_u32_le(self.event.dungeon_id)?;
        writer.write_u32_le(self.event.flags)?;
        writer.write_u32_le(self.event.event_time.bits())?;
        writer.write_u32_le(self.event.time_zone_time.bits())?;
        writer.write_u32_le(self.event.guild_id)?;
        writer.write_u32_le(count_u32(
            self.event.invites.len(),
            "calendar event invites",
        )?)?;
        for invite in &self.event.invites {
            invite.invitee.write_packed(&mut writer)?;
            writer.write_u8(invite.level)?;
            writer.write_u8(invite.status)?;
            writer.write_u8(invite.rank)?;
            writer.write_u8(invite.invite_type)?;
            writer.write_u64_le(invite.invite_id.value())?;
            writer.write_u32_le(invite.response_time)?;
            invite.notes.write_terminated(&mut writer)?;
        }
        Ok(writer.finish())
    }
}
