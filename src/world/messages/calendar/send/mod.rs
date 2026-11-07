//! `SMSG_CALENDAR_SEND_CALENDAR` (S→C, opcode `0x0436`).

use super::common::{add_len, c_string_len, count_u32, read_count, records_vec};
use super::{
    CalendarDayEvent, CalendarError, CalendarHoliday, CalendarLockout, CalendarPendingInvite,
    CalendarReset,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{
    CalendarEventId, CalendarInstanceId, CalendarInviteId, Guid, PackedCalendarTime, WireCString,
};

/// Full calendar response with independent native count fields.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCalendarSendCalendar {
    /// Pending-invitation records.
    pub pending_invites: Vec<CalendarPendingInvite>,
    /// Compact calendar event records.
    pub events: Vec<CalendarDayEvent>,
    /// Raw server-time value.
    pub server_time: u32,
    /// Raw packed server calendar-time word.
    pub server_calendar_time: PackedCalendarTime,
    /// Current lockout records.
    pub lockouts: Vec<CalendarLockout>,
    /// Raw raid-reset base time.
    pub raid_reset_base_time: u32,
    /// Raid-reset schedules.
    pub resets: Vec<CalendarReset>,
    /// Holiday records with fixed native arrays.
    pub holidays: Vec<CalendarHoliday>,
}

fn decode_pending_invites(
    reader: &mut Reader<'_>,
) -> Result<Vec<CalendarPendingInvite>, CalendarError> {
    let count = read_count(reader, "calendar pending invites", 20, 28)?;
    let mut invites = records_vec(count, "calendar pending invites")?;
    for _ in 0..count {
        invites.push(CalendarPendingInvite {
            event_id: CalendarEventId::new(reader.read_u64_le()?),
            invite_id: CalendarInviteId::new(reader.read_u64_le()?),
            status: reader.read_u8()?,
            rank: reader.read_u8()?,
            invite_type: reader.read_u8()?,
            inviter: Guid::read_packed(reader)?,
        });
    }
    Ok(invites)
}

fn decode_events(reader: &mut Reader<'_>) -> Result<Vec<CalendarDayEvent>, CalendarError> {
    let count = read_count(reader, "calendar events", 26, 24)?;
    let mut events = records_vec(count, "calendar events")?;
    for index in 0..count {
        let remaining_events = count
            .checked_sub(index)
            .and_then(|remaining| remaining.checked_sub(1))
            .ok_or(CalendarError::LengthOverflow {
                field: "calendar event suffix count",
            })?;
        let future_events =
            remaining_events
                .checked_mul(26)
                .ok_or(CalendarError::LengthOverflow {
                    field: "calendar event suffix",
                })?;
        let suffix = add_len(
            add_len(17, future_events, "calendar event suffix")?,
            24,
            "calendar event suffix",
        )?;
        let event_id = CalendarEventId::new(reader.read_u64_le()?);
        let title = WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(
            reader, 128, suffix,
        )?;
        events.push(CalendarDayEvent {
            event_id,
            title,
            event_type: reader.read_u32_le()?,
            event_time: PackedCalendarTime::from_bits(reader.read_u32_le()?),
            flags: reader.read_u32_le()?,
            dungeon_id: reader.read_u32_le()?,
            creator: Guid::read_packed(reader)?,
        });
    }
    Ok(events)
}

fn decode_lockouts(reader: &mut Reader<'_>) -> Result<Vec<CalendarLockout>, CalendarError> {
    let count = read_count(reader, "calendar lockouts", 20, 12)?;
    let mut lockouts = records_vec(count, "calendar lockouts")?;
    for _ in 0..count {
        lockouts.push(CalendarLockout {
            map_id: reader.read_u32_le()?,
            difficulty: reader.read_u32_le()?,
            reset_duration: reader.read_u32_le()?,
            instance_id: CalendarInstanceId::new(reader.read_u64_le()?),
        });
    }
    Ok(lockouts)
}

fn decode_resets(reader: &mut Reader<'_>) -> Result<(u32, Vec<CalendarReset>), CalendarError> {
    let base_time = reader.read_u32_le()?;
    let count = read_count(reader, "calendar resets", 12, 4)?;
    let mut resets = records_vec(count, "calendar resets")?;
    for _ in 0..count {
        resets.push(CalendarReset {
            map_id: reader.read_u32_le()?,
            period: reader.read_u32_le()?,
            offset: reader.read_u32_le()?,
        });
    }
    Ok((base_time, resets))
}

fn decode_holidays(reader: &mut Reader<'_>) -> Result<Vec<CalendarHoliday>, CalendarError> {
    let count = read_count(reader, "calendar holidays", 205, 0)?;
    let mut holidays = records_vec(count, "calendar holidays")?;
    for index in 0..count {
        let remaining_holidays = count
            .checked_sub(index)
            .and_then(|remaining| remaining.checked_sub(1))
            .ok_or(CalendarError::LengthOverflow {
                field: "calendar holiday suffix count",
            })?;
        let suffix = remaining_holidays
            .checked_mul(205)
            .ok_or(CalendarError::LengthOverflow {
                field: "calendar holiday suffix",
            })?;
        let id = reader.read_u32_le()?;
        let region = reader.read_u32_le()?;
        let looping = reader.read_u32_le()?;
        let priority = reader.read_u32_le()?;
        let filter_type = reader.read_u32_le()?;
        let mut dates = [PackedCalendarTime::from_bits(0); 26];
        for date in &mut dates {
            *date = PackedCalendarTime::from_bits(reader.read_u32_le()?);
        }
        let mut durations = [0_u32; 10];
        for duration in &mut durations {
            *duration = reader.read_u32_le()?;
        }
        let mut flags = [0_u32; 10];
        for flag in &mut flags {
            *flag = reader.read_u32_le()?;
        }
        let texture_filename = WireCString::read_from_reader_with_wire_limit_and_minimum_remaining(
            reader, 64, suffix,
        )?;
        holidays.push(CalendarHoliday {
            id,
            region,
            looping,
            priority,
            filter_type,
            dates,
            durations,
            flags,
            texture_filename,
        });
    }
    Ok(holidays)
}

impl SmsgCalendarSendCalendar {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0436;

    /// Decodes the complete nested calendar body.
    ///
    /// Every u32 count is checked against minimum record widths and the required
    /// following fields before collection allocation. Native fixed holiday
    /// arrays contain 26 dates, 10 durations, and 10 flag words.
    ///
    /// # Errors
    /// Returns truncation, count/length, allocation, string-bound, primitive,
    /// or trailing-byte failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, CalendarError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, CalendarError> {
        let pending_invites = decode_pending_invites(reader)?;
        let events = decode_events(reader)?;
        let server_time = reader.read_u32_le()?;
        let server_calendar_time = PackedCalendarTime::from_bits(reader.read_u32_le()?);
        let lockouts = decode_lockouts(reader)?;
        let (raid_reset_base_time, resets) = decode_resets(reader)?;
        let holidays = decode_holidays(reader)?;
        Ok(Self {
            pending_invites,
            events,
            server_time,
            server_calendar_time,
            lockouts,
            raid_reset_base_time,
            resets,
            holidays,
        })
    }

    /// Returns checked complete-body length, deriving all count fields.
    ///
    /// # Errors
    /// Returns count-width, string-bound, or checked-size failure.
    pub fn encoded_body_len(&self) -> Result<usize, CalendarError> {
        count_u32(self.pending_invites.len(), "calendar pending invites")?;
        count_u32(self.events.len(), "calendar events")?;
        count_u32(self.lockouts.len(), "calendar lockouts")?;
        count_u32(self.resets.len(), "calendar resets")?;
        count_u32(self.holidays.len(), "calendar holidays")?;
        let mut length = 32;
        for invite in &self.pending_invites {
            length = add_len(length, 19, "calendar pending invite")?;
            length = add_len(
                length,
                invite.inviter.encoded_packed_len(),
                "calendar pending inviter",
            )?;
        }
        for event in &self.events {
            length = add_len(length, 24, "calendar day event")?;
            length = add_len(
                length,
                c_string_len(&event.title, "calendar event title", Some(127))?,
                "calendar day event",
            )?;
            length = add_len(
                length,
                event.creator.encoded_packed_len(),
                "calendar event creator",
            )?;
        }
        for _ in &self.lockouts {
            length = add_len(length, 20, "calendar lockout")?;
        }
        for _ in &self.resets {
            length = add_len(length, 12, "calendar reset")?;
        }
        for holiday in &self.holidays {
            length = add_len(length, 204, "calendar holiday fixed fields")?;
            length = add_len(
                length,
                c_string_len(
                    &holiday.texture_filename,
                    "holiday texture filename",
                    Some(63),
                )?,
                "calendar holiday",
            )?;
        }
        Ok(length)
    }

    /// Encodes the complete calendar body using derived u32 collection counts.
    ///
    /// # Errors
    /// Returns count-width, string-bound, allocation, primitive, or writer failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, CalendarError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(count_u32(
            self.pending_invites.len(),
            "calendar pending invites",
        )?)?;
        for invite in &self.pending_invites {
            writer.write_u64_le(invite.event_id.value())?;
            writer.write_u64_le(invite.invite_id.value())?;
            writer.write_u8(invite.status)?;
            writer.write_u8(invite.rank)?;
            writer.write_u8(invite.invite_type)?;
            invite.inviter.write_packed(&mut writer)?;
        }
        writer.write_u32_le(count_u32(self.events.len(), "calendar events")?)?;
        for event in &self.events {
            writer.write_u64_le(event.event_id.value())?;
            event.title.write_terminated(&mut writer)?;
            writer.write_u32_le(event.event_type)?;
            writer.write_u32_le(event.event_time.bits())?;
            writer.write_u32_le(event.flags)?;
            writer.write_u32_le(event.dungeon_id)?;
            event.creator.write_packed(&mut writer)?;
        }
        writer.write_u32_le(self.server_time)?;
        writer.write_u32_le(self.server_calendar_time.bits())?;
        writer.write_u32_le(count_u32(self.lockouts.len(), "calendar lockouts")?)?;
        for lockout in &self.lockouts {
            writer.write_u32_le(lockout.map_id)?;
            writer.write_u32_le(lockout.difficulty)?;
            writer.write_u32_le(lockout.reset_duration)?;
            writer.write_u64_le(lockout.instance_id.value())?;
        }
        writer.write_u32_le(self.raid_reset_base_time)?;
        writer.write_u32_le(count_u32(self.resets.len(), "calendar resets")?)?;
        for reset in &self.resets {
            writer.write_u32_le(reset.map_id)?;
            writer.write_u32_le(reset.period)?;
            writer.write_u32_le(reset.offset)?;
        }
        writer.write_u32_le(count_u32(self.holidays.len(), "calendar holidays")?)?;
        for holiday in &self.holidays {
            writer.write_u32_le(holiday.id)?;
            writer.write_u32_le(holiday.region)?;
            writer.write_u32_le(holiday.looping)?;
            writer.write_u32_le(holiday.priority)?;
            writer.write_u32_le(holiday.filter_type)?;
            for date in &holiday.dates {
                writer.write_u32_le(date.bits())?;
            }
            for duration in &holiday.durations {
                writer.write_u32_le(*duration)?;
            }
            for flag in &holiday.flags {
                writer.write_u32_le(*flag)?;
            }
            holiday.texture_filename.write_terminated(&mut writer)?;
        }
        Ok(writer.finish())
    }
}
