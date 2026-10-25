//! Calendar records shared by distinct message bodies.

use super::error::CalendarError;
use crate::types::{
    CalendarEventId, CalendarInstanceId, CalendarInviteId, CalendarMapId, Guid, PackedCalendarTime,
    WireCString,
};

/// One character and raw selectors in a calendar add-event request.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarAddInvitee {
    /// Character GUID encoded with the native packed-GUID representation.
    pub character: Guid,
    /// Raw invitation status byte.
    pub status: u8,
    /// Raw moderator-rank byte.
    pub rank: u8,
}

/// Validated flag-selected invite-list branch in `CMSG_CALENDAR_ADD_EVENT`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarAddEventInviteList {
    flags: u32,
    invitees: Option<Vec<CalendarAddInvitee>>,
}

impl CalendarAddEventInviteList {
    /// Constructs present invite-list state; bit `0x40` must be clear.
    ///
    /// # Errors
    /// Returns [`CalendarError::ConditionalFieldMismatch`] when bit `0x40` is set.
    pub fn with_invitees(
        flags: u32,
        invitees: Vec<CalendarAddInvitee>,
    ) -> Result<Self, CalendarError> {
        if flags & 0x40 != 0 {
            return Err(CalendarError::ConditionalFieldMismatch {
                field: "CMSG_CALENDAR_ADD_EVENT invitees",
            });
        }
        Ok(Self {
            flags,
            invitees: Some(invitees),
        })
    }

    /// Constructs omitted invite-list state; bit `0x40` must be set.
    ///
    /// # Errors
    /// Returns [`CalendarError::ConditionalFieldMismatch`] when bit `0x40` is clear.
    pub fn without_invitees(flags: u32) -> Result<Self, CalendarError> {
        if flags & 0x40 == 0 {
            return Err(CalendarError::ConditionalFieldMismatch {
                field: "CMSG_CALENDAR_ADD_EVENT invitees",
            });
        }
        Ok(Self {
            flags,
            invitees: None,
        })
    }

    /// Returns the complete raw flags word, including unknown bits.
    #[must_use]
    pub const fn flags(&self) -> u32 {
        self.flags
    }

    /// Returns invitees when native flag bit `0x40` selects the list.
    #[must_use]
    pub fn invitees(&self) -> Option<&[CalendarAddInvitee]> {
        self.invitees.as_deref()
    }
}

/// Validated selector/time pair in `SMSG_CALENDAR_EVENT_INVITE`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarInviteResponseTime {
    invite_type: u8,
    response_time: Option<u32>,
}

impl CalendarInviteResponseTime {
    /// Constructs a non-time invite branch with its raw selector.
    ///
    /// # Errors
    /// Returns [`CalendarError::ConditionalFieldMismatch`] for selector `1`,
    /// which requires a response-time word.
    pub fn without_time(invite_type: u8) -> Result<Self, CalendarError> {
        if invite_type == 1 {
            return Err(CalendarError::ConditionalFieldMismatch {
                field: "SMSG_CALENDAR_EVENT_INVITE response time",
            });
        }
        Ok(Self {
            invite_type,
            response_time: None,
        })
    }

    /// Constructs selector `1` with its required response-time word.
    pub const fn with_time(response_time: u32) -> Self {
        Self {
            invite_type: 1,
            response_time: Some(response_time),
        }
    }

    /// Returns the raw invite-type selector.
    #[must_use]
    pub const fn invite_type(self) -> u8 {
        self.invite_type
    }

    /// Returns the selected response-time word, if present.
    #[must_use]
    pub const fn response_time(self) -> Option<u32> {
        self.response_time
    }
}

/// Validated signed-map branch in `SMSG_CALENDAR_RAID_LOCKOUT_REMOVED`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarRemovedLockout {
    map_id: CalendarMapId,
    details: Option<CalendarLockoutDetails>,
}

impl CalendarRemovedLockout {
    /// Constructs the negative-map branch, which has no lockout suffix.
    ///
    /// # Errors
    /// Returns [`CalendarError::ConditionalFieldMismatch`] for nonnegative maps.
    pub fn without_details(map_id: CalendarMapId) -> Result<Self, CalendarError> {
        if map_id.value() >= 0 {
            return Err(CalendarError::ConditionalFieldMismatch {
                field: "removed lockout suffix",
            });
        }
        Ok(Self {
            map_id,
            details: None,
        })
    }

    /// Constructs the nonnegative-map branch with its required lockout suffix.
    ///
    /// # Errors
    /// Returns [`CalendarError::ConditionalFieldMismatch`] for negative maps.
    pub fn with_details(
        map_id: CalendarMapId,
        details: CalendarLockoutDetails,
    ) -> Result<Self, CalendarError> {
        if map_id.value() < 0 {
            return Err(CalendarError::ConditionalFieldMismatch {
                field: "removed lockout suffix",
            });
        }
        Ok(Self {
            map_id,
            details: Some(details),
        })
    }

    /// Returns the signed map identifier that selects the native layout.
    pub const fn map_id(self) -> CalendarMapId {
        self.map_id
    }

    /// Returns lockout fields for the nonnegative-map branch.
    #[must_use]
    pub const fn details(self) -> Option<CalendarLockoutDetails> {
        self.details
    }
}

/// Compact event record included in a full calendar response.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarDayEvent {
    /// Calendar event identifier, encoded as a full u64.
    pub event_id: CalendarEventId,
    /// NUL-terminated title bytes; native destination capacity is 128 bytes.
    pub title: WireCString,
    /// Raw unsigned event-type word from the native calendar response.
    pub event_type: u32,
    /// Raw packed calendar start-time word.
    pub event_time: PackedCalendarTime,
    /// Raw event flags, including unknown bits.
    pub flags: u32,
    /// Raw unsigned dungeon identifier from the native calendar response.
    pub dungeon_id: u32,
    /// Creator character GUID encoded packed.
    pub creator: Guid,
}

/// Pending invitation record included in a full calendar response.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarPendingInvite {
    /// Event identifier.
    pub event_id: CalendarEventId,
    /// Invitation identifier.
    pub invite_id: CalendarInviteId,
    /// Raw invitation status byte.
    pub status: u8,
    /// Raw moderator-rank byte.
    pub rank: u8,
    /// Raw invitation-type byte.
    pub invite_type: u8,
    /// Inviting character GUID encoded packed.
    pub inviter: Guid,
}

/// Calendar lockout data shared by calendar list records.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarLockout {
    /// Raw unsigned map identifier from the full-calendar record.
    pub map_id: u32,
    /// Raw unsigned difficulty word.
    pub difficulty: u32,
    /// Raw unsigned remaining/reset-duration word.
    pub reset_duration: u32,
    /// Full instance identifier.
    pub instance_id: CalendarInstanceId,
}

/// Lockout suffix used when the native removed-lockout map ID is nonnegative.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarLockoutDetails {
    /// Raw difficulty word.
    pub difficulty: u32,
    /// Raw reset-duration word.
    pub reset_duration: u32,
    /// Full instance identifier.
    pub instance_id: CalendarInstanceId,
}

/// One raid-reset schedule entry.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarReset {
    /// Raw unsigned map identifier from the full-calendar reset record.
    pub map_id: u32,
    /// Raw reset period.
    pub period: u32,
    /// Raw reset offset.
    pub offset: u32,
}

/// Full holiday record in `SMSG_CALENDAR_SEND_CALENDAR`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarHoliday {
    /// Raw holiday identifier.
    pub id: u32,
    /// Raw unsigned region word.
    pub region: u32,
    /// Raw unsigned looping word.
    pub looping: u32,
    /// Raw unsigned priority word.
    pub priority: u32,
    /// Raw unsigned calendar-filter type word.
    pub filter_type: u32,
    /// Fixed native array of 26 packed calendar words.
    pub dates: [PackedCalendarTime; 26],
    /// Fixed native array of 10 raw unsigned duration words.
    pub durations: [u32; 10],
    /// Fixed native array of 10 raw flags.
    pub flags: [u32; 10],
    /// NUL-terminated texture filename; native destination capacity is 64 bytes.
    pub texture_filename: WireCString,
}

/// Full event record in `SMSG_CALENDAR_SEND_EVENT`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarEvent {
    /// Creator character GUID encoded packed.
    pub creator: Guid,
    /// Event identifier, encoded as a full u64.
    pub event_id: CalendarEventId,
    /// NUL-terminated title; native destination capacity is 128 bytes.
    pub title: WireCString,
    /// NUL-terminated description; native destination capacity is 1024 bytes.
    pub description: WireCString,
    /// Raw event-type byte.
    pub event_type: u8,
    /// Raw repeat-option byte.
    pub repeat_option: u8,
    /// Native maximum-invite count value; not a codec cap.
    pub maximum_invites: u32,
    /// Unsigned dungeon/texture identifier, preserving all wire bits.
    pub dungeon_id: u32,
    /// Raw event flags, including unknown bits.
    pub flags: u32,
    /// Raw packed event-time word.
    pub event_time: PackedCalendarTime,
    /// Raw packed timezone-time word.
    pub time_zone_time: PackedCalendarTime,
    /// Raw guild identifier.
    pub guild_id: u32,
    /// Invite records, with count derived from this vector.
    pub invites: Vec<CalendarInvite>,
}

/// Invitation record in `SMSG_CALENDAR_SEND_EVENT`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarInvite {
    /// Invitee character GUID encoded packed.
    pub invitee: Guid,
    /// Raw character level byte.
    pub level: u8,
    /// Raw invitation status byte.
    pub status: u8,
    /// Raw moderator-rank byte.
    pub rank: u8,
    /// Raw invitation-type byte.
    pub invite_type: u8,
    /// Invitation identifier.
    pub invite_id: CalendarInviteId,
    /// Raw response-time word.
    pub response_time: u32,
    /// NUL-terminated notes; safe native-input maximum is 127 payload bytes.
    pub notes: WireCString,
}

/// Calendar member record shared by guild and arena-team responses.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CalendarMember {
    /// Member character GUID encoded packed.
    pub character: Guid,
    /// Raw character level byte.
    pub level: u8,
}
