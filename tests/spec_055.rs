//! SPEC-055 public calendar codec fixtures and boundary regressions.

use std::fmt::Debug;

use proptest::collection;
use proptest::prelude::any;
use proptest::proptest;
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{
    CalendarEventId, CalendarInstanceId, CalendarInviteId, CalendarMapId, Guid, PackedCalendarTime,
    PrimitiveError, WireCString,
};
use wrath_protocol::world::messages::calendar::{
    CalendarAddEventInviteList, CalendarAddInvitee, CalendarDayEvent, CalendarError, CalendarEvent,
    CalendarHoliday, CalendarInvite, CalendarInviteResponseTime, CalendarLockout,
    CalendarLockoutDetails, CalendarMember, CalendarPendingInvite, CalendarRemovedLockout,
    CalendarReset, CmsgCalendarAddEvent, CmsgCalendarArenaTeam, CmsgCalendarCopyEvent,
    CmsgCalendarEventInvite, CmsgCalendarEventModeratorStatus, CmsgCalendarEventRemoveInvite,
    CmsgCalendarEventRsvp, CmsgCalendarEventSignup, CmsgCalendarEventStatus,
    CmsgCalendarGetCalendar, CmsgCalendarGetEvent, CmsgCalendarGetNumPending,
    CmsgCalendarGuildFilter, CmsgCalendarRemoveEvent, CmsgCalendarUpdateEvent,
    SmsgCalendarArenaTeam, SmsgCalendarClearPendingAction, SmsgCalendarCommandResult,
    SmsgCalendarEventInvite, SmsgCalendarEventInviteAlert, SmsgCalendarEventInviteNotes,
    SmsgCalendarEventInviteNotesAlert, SmsgCalendarEventInviteRemoved,
    SmsgCalendarEventInviteRemovedAlert, SmsgCalendarEventInviteStatusAlert,
    SmsgCalendarEventModeratorStatusAlert, SmsgCalendarEventRemovedAlert, SmsgCalendarEventStatus,
    SmsgCalendarEventUpdatedAlert, SmsgCalendarFilterGuild, SmsgCalendarRaidLockoutAdded,
    SmsgCalendarRaidLockoutRemoved, SmsgCalendarRaidLockoutUpdated, SmsgCalendarSendCalendar,
    SmsgCalendarSendEvent, SmsgCalendarSendNumPending,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, DirectionClaim, ServerOpcode, opcode_info, resolve_client_opcode,
    resolve_server_opcode,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture files contain valid hexadecimal octets"
)]
#[expect(
    clippy::panic,
    reason = "unknown fixture ID is a test-definition failure"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one explicit match maps each fixture ID to its tracked literal bytes"
)]
fn fixture(name: &str) -> Vec<u8> {
    let hex = match name {
        "S055-0429-CS-EMPTY" => include_str!("fixtures/spec_055/S055-0429-CS-EMPTY.hex"),
        "S055-042A-CS-EVENT-ID" => include_str!("fixtures/spec_055/S055-042A-CS-EVENT-ID.hex"),
        "S055-042B-CS-GUILD-FILTER" => {
            include_str!("fixtures/spec_055/S055-042B-CS-GUILD-FILTER.hex")
        }
        "S055-042C-CS-ARENA-TEAM" => include_str!("fixtures/spec_055/S055-042C-CS-ARENA-TEAM.hex"),
        "S055-042D-CS-ADD-EVENT-INVITES" => {
            include_str!("fixtures/spec_055/S055-042D-CS-ADD-EVENT-INVITES.hex")
        }
        "S055-042D-CS-ADD-EVENT-OMITTED-INVITES" => {
            include_str!("fixtures/spec_055/S055-042D-CS-ADD-EVENT-OMITTED-INVITES.hex")
        }
        "S055-042E-CS-UPDATE-EVENT" => {
            include_str!("fixtures/spec_055/S055-042E-CS-UPDATE-EVENT.hex")
        }
        "S055-042F-CS-REMOVE-EVENT" => {
            include_str!("fixtures/spec_055/S055-042F-CS-REMOVE-EVENT.hex")
        }
        "S055-0430-CS-COPY-EVENT" => include_str!("fixtures/spec_055/S055-0430-CS-COPY-EVENT.hex"),
        "S055-0431-CS-EVENT-INVITE" => {
            include_str!("fixtures/spec_055/S055-0431-CS-EVENT-INVITE.hex")
        }
        "S055-0432-CS-EVENT-RSVP" => include_str!("fixtures/spec_055/S055-0432-CS-EVENT-RSVP.hex"),
        "S055-0433-CS-REMOVE-INVITE" => {
            include_str!("fixtures/spec_055/S055-0433-CS-REMOVE-INVITE.hex")
        }
        "S055-0433-CS-REMOVE-INVITE-SELECTED-ZERO" => {
            include_str!("fixtures/spec_055/S055-0433-CS-REMOVE-INVITE-SELECTED-ZERO.hex")
        }
        "S055-0433-CS-REMOVE-INVITE-CANONICAL" => {
            include_str!("fixtures/spec_055/S055-0433-CS-REMOVE-INVITE-CANONICAL.hex")
        }
        "S055-0434-CS-EVENT-STATUS" => {
            include_str!("fixtures/spec_055/S055-0434-CS-EVENT-STATUS.hex")
        }
        "S055-0435-CS-MODERATOR-STATUS" => {
            include_str!("fixtures/spec_055/S055-0435-CS-MODERATOR-STATUS.hex")
        }
        "S055-0436-SC-CALENDAR-MULTI" => {
            include_str!("fixtures/spec_055/S055-0436-SC-CALENDAR-MULTI.hex")
        }
        "S055-0436-SC-CALENDAR-EMPTY" => {
            include_str!("fixtures/spec_055/S055-0436-SC-CALENDAR-EMPTY.hex")
        }
        "S055-0437-SC-EVENT-ONE-INVITE" => {
            include_str!("fixtures/spec_055/S055-0437-SC-EVENT-ONE-INVITE.hex")
        }
        "S055-0438-SC-FILTER-GUILD-TWO" => {
            include_str!("fixtures/spec_055/S055-0438-SC-FILTER-GUILD-TWO.hex")
        }
        "S055-0438-SC-FILTER-GUILD-EMPTY" => {
            include_str!("fixtures/spec_055/S055-0438-SC-FILTER-GUILD-EMPTY.hex")
        }
        "S055-0439-SC-ARENA-TEAM-TWO" => {
            include_str!("fixtures/spec_055/S055-0439-SC-ARENA-TEAM-TWO.hex")
        }
        "S055-043A-SC-INVITE-NO-TIME" => {
            include_str!("fixtures/spec_055/S055-043A-SC-INVITE-NO-TIME.hex")
        }
        "S055-043A-SC-INVITE-WITH-TIME" => {
            include_str!("fixtures/spec_055/S055-043A-SC-INVITE-WITH-TIME.hex")
        }
        "S055-043B-SC-INVITE-REMOVED" => {
            include_str!("fixtures/spec_055/S055-043B-SC-INVITE-REMOVED.hex")
        }
        "S055-043C-SC-INVITE-STATUS" => {
            include_str!("fixtures/spec_055/S055-043C-SC-INVITE-STATUS.hex")
        }
        "S055-043D-SC-COMMAND-RESULT" => {
            include_str!("fixtures/spec_055/S055-043D-SC-COMMAND-RESULT.hex")
        }
        "S055-043E-SC-LOCKOUT-ADDED" => {
            include_str!("fixtures/spec_055/S055-043E-SC-LOCKOUT-ADDED.hex")
        }
        "S055-043F-SC-LOCKOUT-REMOVED-NEGATIVE-MAP" => {
            include_str!("fixtures/spec_055/S055-043F-SC-LOCKOUT-REMOVED-NEGATIVE-MAP.hex")
        }
        "S055-043F-SC-LOCKOUT-REMOVED-LOCKOUT" => {
            include_str!("fixtures/spec_055/S055-043F-SC-LOCKOUT-REMOVED-LOCKOUT.hex")
        }
        "S055-043F-SC-LOCKOUT-REMOVED-ZERO-MAP" => {
            include_str!("fixtures/spec_055/S055-043F-SC-LOCKOUT-REMOVED-ZERO-MAP.hex")
        }
        "S055-0440-SC-INVITE-ALERT" => {
            include_str!("fixtures/spec_055/S055-0440-SC-INVITE-ALERT.hex")
        }
        "S055-0440-SC-INVITE-ALERT-HIGH-EVENT-TYPE" => {
            include_str!("fixtures/spec_055/S055-0440-SC-INVITE-ALERT-HIGH-EVENT-TYPE.hex")
        }
        "S055-0441-SC-INVITE-REMOVED-ALERT" => {
            include_str!("fixtures/spec_055/S055-0441-SC-INVITE-REMOVED-ALERT.hex")
        }
        "CAL-INVITE-STATUS-ALERT-RAW" => {
            include_str!("fixtures/spec_055/calendar-event-invite-status-alert.hex")
        }
        "S055-0443-SC-EVENT-REMOVED-ALERT" => {
            include_str!("fixtures/spec_055/S055-0443-SC-EVENT-REMOVED-ALERT.hex")
        }
        "S055-0444-SC-EVENT-UPDATED-ALERT" => {
            include_str!("fixtures/spec_055/S055-0444-SC-EVENT-UPDATED-ALERT.hex")
        }
        "S055-0445-SC-MODERATOR-STATUS-ALERT" => {
            include_str!("fixtures/spec_055/S055-0445-SC-MODERATOR-STATUS-ALERT.hex")
        }
        "CAL-GET-NUM-PENDING-EMPTY" => {
            include_str!("fixtures/spec_055/calendar-get-num-pending-empty.hex")
        }
        "S055-0448-SC-PENDING-COUNT" => {
            include_str!("fixtures/spec_055/S055-0448-SC-PENDING-COUNT.hex")
        }
        "S055-0460-SC-INVITE-NOTES" => {
            include_str!("fixtures/spec_055/S055-0460-SC-INVITE-NOTES.hex")
        }
        "S055-0461-SC-INVITE-NOTES-ALERT" => {
            include_str!("fixtures/spec_055/S055-0461-SC-INVITE-NOTES-ALERT.hex")
        }
        "S055-0471-SC-LOCKOUT-UPDATED" => {
            include_str!("fixtures/spec_055/S055-0471-SC-LOCKOUT-UPDATED.hex")
        }
        "S055-04BA-CS-SIGNUP" => include_str!("fixtures/spec_055/S055-04BA-CS-SIGNUP.hex"),
        "S055-04BB-SC-EMPTY" => include_str!("fixtures/spec_055/S055-04BB-SC-EMPTY.hex"),
        _ => panic!("unknown fixture {name}"),
    };
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::expect_used,
    reason = "accepted fixture literals are independent reviewed body layouts"
)]
fn verify<T, D, E, L>(fixture_id: &str, decode: D, encode: E, encoded_len: L)
where
    T: Debug + PartialEq,
    D: Fn(&[u8]) -> Result<T, CalendarError>,
    E: Fn(&T) -> Result<Vec<u8>, CalendarError>,
    L: Fn(&T) -> Result<usize, CalendarError>,
{
    let body = fixture(fixture_id);
    let decoded = decode(&body).expect("independent fixture matches reviewed native body");
    assert_eq!(
        encoded_len(&decoded).expect("fixture body size is representable"),
        body.len(),
        "encoded length for {fixture_id}"
    );
    let encoded = encode(&decoded).expect("decoded body re-encodes");
    assert_eq!(
        encoded, body,
        "encoded bytes match independent fixture {fixture_id}"
    );
    assert_eq!(
        decode(&encoded).expect("canonical fixture encoding decodes again"),
        decoded,
        "fixture semantic value survives decode/encode/decode for {fixture_id}"
    );
    for end in 0..body.len() {
        let prefix = body.get(..end).expect("prefix boundary is within fixture");
        assert!(
            decode(prefix).is_err(),
            "truncated {fixture_id} prefix {end} unexpectedly decoded"
        );
    }
    let mut trailing = body;
    trailing.push(0xEE);
    assert!(
        decode(&trailing).is_err(),
        "{fixture_id} accepted trailing byte"
    );
}

#[expect(
    clippy::expect_used,
    reason = "successful arbitrary decodes must remain encodable and decodable"
)]
fn check_arbitrary_decode<T: Debug + PartialEq>(
    decoded: Result<T, CalendarError>,
    encode: impl Fn(&T) -> Result<Vec<u8>, CalendarError>,
    encoded_body_len: impl Fn(&T) -> Result<usize, CalendarError>,
    decode: impl Fn(&[u8]) -> Result<T, CalendarError>,
) {
    let Ok(message) = decoded else {
        return;
    };
    let encoded = encode(&message).expect("successfully decoded calendar message encodes");
    let expected_len = encoded_body_len(&message)
        .expect("successfully decoded calendar message has representable length");
    assert_eq!(
        encoded.len(),
        expected_len,
        "encoded body length matches public observation"
    );
    assert_eq!(
        decode(&encoded).expect("successfully encoded calendar message decodes again"),
        message,
        "decoded calendar value survives canonical encode/decode"
    );
}

#[expect(
    clippy::expect_used,
    reason = "test constructs valid replacement strings and fixture offsets"
)]
fn replace_c_string(body: &[u8], start: usize, payload: &[u8]) -> Vec<u8> {
    let relative_end = body
        .get(start..)
        .expect("string start lies within body")
        .iter()
        .position(|byte| *byte == 0)
        .expect("fixture field has a NUL terminator");
    let end = start
        .checked_add(relative_end)
        .expect("fixture string terminator offset fits usize");
    let after = end
        .checked_add(1)
        .expect("fixture string suffix offset fits usize");
    let mut replaced = Vec::new();
    replaced.extend_from_slice(body.get(..start).expect("prefix ends at string start"));
    replaced.extend_from_slice(payload);
    replaced.push(0);
    replaced.extend_from_slice(body.get(after..).expect("suffix starts after NUL"));
    replaced
}

#[expect(
    clippy::expect_used,
    reason = "test asserts accepted bounded-field fixtures"
)]
fn check_bounded_string<T, D, E>(
    fixture_id: &str,
    string_start: usize,
    maximum: usize,
    decode: D,
    encode: E,
) where
    T: Debug,
    D: Fn(&[u8]) -> Result<T, CalendarError>,
    E: Fn(&T) -> Result<Vec<u8>, CalendarError>,
{
    let original = fixture(fixture_id);
    let accepted_payload = vec![b'x'; maximum];
    let accepted = replace_c_string(&original, string_start, &accepted_payload);
    let decoded = decode(&accepted).expect("native-capacity string payload decodes");
    assert_eq!(
        encode(&decoded).expect("native-capacity payload encodes"),
        accepted
    );

    let over_limit = maximum
        .checked_add(1)
        .expect("field limit increment fits usize");
    let rejected_payload = vec![b'x'; over_limit];
    let rejected = replace_c_string(&original, string_start, &rejected_payload);
    assert!(
        decode(&rejected).is_err(),
        "{fixture_id} accepted over-capacity string"
    );
}

#[expect(
    clippy::expect_used,
    reason = "test builds over-capacity strings for checked encoder errors"
)]
fn wire_string(length: usize) -> WireCString {
    WireCString::try_from_bytes(&vec![b'x'; length]).expect("test bytes contain no NUL")
}

#[expect(
    clippy::expect_used,
    reason = "test builds malformed native count fields at known fixture offsets"
)]
fn overwrite_u32(body: &mut [u8], start: usize, value: u32) {
    let end = start.checked_add(4).expect("u32 fixture span fits usize");
    body.get_mut(start..end)
        .expect("u32 fixture span lies within body")
        .copy_from_slice(&value.to_le_bytes());
}

#[expect(
    clippy::expect_used,
    reason = "test verifies field-specific encoder bounds from valid fixtures"
)]
fn check_encoder_limit<T, D, M, L>(
    fixture_id: &str,
    maximum: usize,
    decode: D,
    mutate: M,
    encoded_len: L,
) where
    D: Fn(&[u8]) -> Result<T, CalendarError>,
    M: Fn(&mut T, WireCString),
    L: Fn(&T) -> Result<usize, CalendarError>,
{
    let mut message = decode(&fixture(fixture_id)).expect("source fixture decodes");
    let over_limit = maximum
        .checked_add(1)
        .expect("field limit increment fits usize");
    mutate(&mut message, wire_string(over_limit));
    assert!(matches!(
        encoded_len(&message),
        Err(CalendarError::StringTooLong { maximum: actual, .. }) if actual == maximum
    ));
}

#[expect(
    clippy::too_many_lines,
    reason = "one explicit fixture call per admitted direction keeps coverage auditable"
)]
#[test]
fn every_admitted_direction_and_conditional_branch_matches_independent_bytes() {
    verify(
        "S055-0429-CS-EMPTY",
        CmsgCalendarGetCalendar::decode_body,
        CmsgCalendarGetCalendar::encode_body,
        CmsgCalendarGetCalendar::encoded_body_len,
    );
    verify(
        "S055-042A-CS-EVENT-ID",
        CmsgCalendarGetEvent::decode_body,
        CmsgCalendarGetEvent::encode_body,
        CmsgCalendarGetEvent::encoded_body_len,
    );
    verify(
        "S055-042B-CS-GUILD-FILTER",
        CmsgCalendarGuildFilter::decode_body,
        CmsgCalendarGuildFilter::encode_body,
        CmsgCalendarGuildFilter::encoded_body_len,
    );
    verify(
        "S055-042C-CS-ARENA-TEAM",
        CmsgCalendarArenaTeam::decode_body,
        CmsgCalendarArenaTeam::encode_body,
        CmsgCalendarArenaTeam::encoded_body_len,
    );
    verify(
        "S055-042D-CS-ADD-EVENT-INVITES",
        CmsgCalendarAddEvent::decode_body,
        CmsgCalendarAddEvent::encode_body,
        CmsgCalendarAddEvent::encoded_body_len,
    );
    verify(
        "S055-042D-CS-ADD-EVENT-OMITTED-INVITES",
        CmsgCalendarAddEvent::decode_body,
        CmsgCalendarAddEvent::encode_body,
        CmsgCalendarAddEvent::encoded_body_len,
    );
    verify(
        "S055-042E-CS-UPDATE-EVENT",
        CmsgCalendarUpdateEvent::decode_body,
        CmsgCalendarUpdateEvent::encode_body,
        CmsgCalendarUpdateEvent::encoded_body_len,
    );
    verify(
        "S055-042F-CS-REMOVE-EVENT",
        CmsgCalendarRemoveEvent::decode_body,
        CmsgCalendarRemoveEvent::encode_body,
        CmsgCalendarRemoveEvent::encoded_body_len,
    );
    verify(
        "S055-0430-CS-COPY-EVENT",
        CmsgCalendarCopyEvent::decode_body,
        CmsgCalendarCopyEvent::encode_body,
        CmsgCalendarCopyEvent::encoded_body_len,
    );
    verify(
        "S055-0431-CS-EVENT-INVITE",
        CmsgCalendarEventInvite::decode_body,
        CmsgCalendarEventInvite::encode_body,
        CmsgCalendarEventInvite::encoded_body_len,
    );
    verify(
        "S055-0432-CS-EVENT-RSVP",
        CmsgCalendarEventRsvp::decode_body,
        CmsgCalendarEventRsvp::encode_body,
        CmsgCalendarEventRsvp::encoded_body_len,
    );
    verify(
        "S055-0433-CS-REMOVE-INVITE",
        CmsgCalendarEventRemoveInvite::decode_body,
        CmsgCalendarEventRemoveInvite::encode_body,
        CmsgCalendarEventRemoveInvite::encoded_body_len,
    );
    verify(
        "S055-0434-CS-EVENT-STATUS",
        CmsgCalendarEventStatus::decode_body,
        CmsgCalendarEventStatus::encode_body,
        CmsgCalendarEventStatus::encoded_body_len,
    );
    verify(
        "S055-0435-CS-MODERATOR-STATUS",
        CmsgCalendarEventModeratorStatus::decode_body,
        CmsgCalendarEventModeratorStatus::encode_body,
        CmsgCalendarEventModeratorStatus::encoded_body_len,
    );
    verify(
        "S055-0436-SC-CALENDAR-MULTI",
        SmsgCalendarSendCalendar::decode_body,
        SmsgCalendarSendCalendar::encode_body,
        SmsgCalendarSendCalendar::encoded_body_len,
    );
    verify(
        "S055-0437-SC-EVENT-ONE-INVITE",
        SmsgCalendarSendEvent::decode_body,
        SmsgCalendarSendEvent::encode_body,
        SmsgCalendarSendEvent::encoded_body_len,
    );
    verify(
        "S055-0438-SC-FILTER-GUILD-TWO",
        SmsgCalendarFilterGuild::decode_body,
        SmsgCalendarFilterGuild::encode_body,
        SmsgCalendarFilterGuild::encoded_body_len,
    );
    verify(
        "S055-0439-SC-ARENA-TEAM-TWO",
        SmsgCalendarArenaTeam::decode_body,
        SmsgCalendarArenaTeam::encode_body,
        SmsgCalendarArenaTeam::encoded_body_len,
    );
    verify(
        "S055-043A-SC-INVITE-NO-TIME",
        SmsgCalendarEventInvite::decode_body,
        SmsgCalendarEventInvite::encode_body,
        SmsgCalendarEventInvite::encoded_body_len,
    );
    verify(
        "S055-043A-SC-INVITE-WITH-TIME",
        SmsgCalendarEventInvite::decode_body,
        SmsgCalendarEventInvite::encode_body,
        SmsgCalendarEventInvite::encoded_body_len,
    );
    verify(
        "S055-043B-SC-INVITE-REMOVED",
        SmsgCalendarEventInviteRemoved::decode_body,
        SmsgCalendarEventInviteRemoved::encode_body,
        SmsgCalendarEventInviteRemoved::encoded_body_len,
    );
    verify(
        "S055-043C-SC-INVITE-STATUS",
        SmsgCalendarEventStatus::decode_body,
        SmsgCalendarEventStatus::encode_body,
        SmsgCalendarEventStatus::encoded_body_len,
    );
    verify(
        "S055-043D-SC-COMMAND-RESULT",
        SmsgCalendarCommandResult::decode_body,
        SmsgCalendarCommandResult::encode_body,
        SmsgCalendarCommandResult::encoded_body_len,
    );
    verify(
        "S055-043E-SC-LOCKOUT-ADDED",
        SmsgCalendarRaidLockoutAdded::decode_body,
        SmsgCalendarRaidLockoutAdded::encode_body,
        SmsgCalendarRaidLockoutAdded::encoded_body_len,
    );
    verify(
        "S055-043F-SC-LOCKOUT-REMOVED-NEGATIVE-MAP",
        SmsgCalendarRaidLockoutRemoved::decode_body,
        SmsgCalendarRaidLockoutRemoved::encode_body,
        SmsgCalendarRaidLockoutRemoved::encoded_body_len,
    );
    verify(
        "S055-043F-SC-LOCKOUT-REMOVED-LOCKOUT",
        SmsgCalendarRaidLockoutRemoved::decode_body,
        SmsgCalendarRaidLockoutRemoved::encode_body,
        SmsgCalendarRaidLockoutRemoved::encoded_body_len,
    );
    verify(
        "S055-0440-SC-INVITE-ALERT",
        SmsgCalendarEventInviteAlert::decode_body,
        SmsgCalendarEventInviteAlert::encode_body,
        SmsgCalendarEventInviteAlert::encoded_body_len,
    );
    verify(
        "S055-0440-SC-INVITE-ALERT-HIGH-EVENT-TYPE",
        SmsgCalendarEventInviteAlert::decode_body,
        SmsgCalendarEventInviteAlert::encode_body,
        SmsgCalendarEventInviteAlert::encoded_body_len,
    );
    verify(
        "S055-0441-SC-INVITE-REMOVED-ALERT",
        SmsgCalendarEventInviteRemovedAlert::decode_body,
        SmsgCalendarEventInviteRemovedAlert::encode_body,
        SmsgCalendarEventInviteRemovedAlert::encoded_body_len,
    );
    verify(
        "CAL-INVITE-STATUS-ALERT-RAW",
        SmsgCalendarEventInviteStatusAlert::decode_body,
        SmsgCalendarEventInviteStatusAlert::encode_body,
        SmsgCalendarEventInviteStatusAlert::encoded_body_len,
    );
    verify(
        "S055-0443-SC-EVENT-REMOVED-ALERT",
        SmsgCalendarEventRemovedAlert::decode_body,
        SmsgCalendarEventRemovedAlert::encode_body,
        SmsgCalendarEventRemovedAlert::encoded_body_len,
    );
    verify(
        "S055-0444-SC-EVENT-UPDATED-ALERT",
        SmsgCalendarEventUpdatedAlert::decode_body,
        SmsgCalendarEventUpdatedAlert::encode_body,
        SmsgCalendarEventUpdatedAlert::encoded_body_len,
    );
    verify(
        "S055-0445-SC-MODERATOR-STATUS-ALERT",
        SmsgCalendarEventModeratorStatusAlert::decode_body,
        SmsgCalendarEventModeratorStatusAlert::encode_body,
        SmsgCalendarEventModeratorStatusAlert::encoded_body_len,
    );
    verify(
        "CAL-GET-NUM-PENDING-EMPTY",
        CmsgCalendarGetNumPending::decode_body,
        CmsgCalendarGetNumPending::encode_body,
        CmsgCalendarGetNumPending::encoded_body_len,
    );
    verify(
        "S055-0448-SC-PENDING-COUNT",
        SmsgCalendarSendNumPending::decode_body,
        SmsgCalendarSendNumPending::encode_body,
        SmsgCalendarSendNumPending::encoded_body_len,
    );
    verify(
        "S055-0460-SC-INVITE-NOTES",
        SmsgCalendarEventInviteNotes::decode_body,
        SmsgCalendarEventInviteNotes::encode_body,
        SmsgCalendarEventInviteNotes::encoded_body_len,
    );
    verify(
        "S055-0461-SC-INVITE-NOTES-ALERT",
        SmsgCalendarEventInviteNotesAlert::decode_body,
        SmsgCalendarEventInviteNotesAlert::encode_body,
        SmsgCalendarEventInviteNotesAlert::encoded_body_len,
    );
    verify(
        "S055-0471-SC-LOCKOUT-UPDATED",
        SmsgCalendarRaidLockoutUpdated::decode_body,
        SmsgCalendarRaidLockoutUpdated::encode_body,
        SmsgCalendarRaidLockoutUpdated::encoded_body_len,
    );
    verify(
        "S055-04BA-CS-SIGNUP",
        CmsgCalendarEventSignup::decode_body,
        CmsgCalendarEventSignup::encode_body,
        CmsgCalendarEventSignup::encoded_body_len,
    );
    verify(
        "S055-04BB-SC-EMPTY",
        SmsgCalendarClearPendingAction::decode_body,
        SmsgCalendarClearPendingAction::encode_body,
        SmsgCalendarClearPendingAction::encoded_body_len,
    );
}

#[test]
fn raid_lockout_added_preserves_unsigned_map_and_lockout_words() {
    let lockout = SmsgCalendarRaidLockoutAdded::decode_body(&fixture("S055-043E-SC-LOCKOUT-ADDED"))
        .expect("native lockout-added u32 words decode without signed narrowing");
    assert_eq!(lockout.map_id, u32::MAX);
    assert_eq!(lockout.difficulty, 4);
    assert_eq!(lockout.reset_duration, 60);
}

#[test]
fn send_calendar_preserves_unsigned_lockout_and_reset_words() {
    let calendar = SmsgCalendarSendCalendar::decode_body(&fixture("S055-0436-SC-CALENDAR-MULTI"))
        .expect("full-calendar lockout and reset words decode as raw u32 values");
    let lockout = calendar.lockouts.first().expect("fixture contains lockout");
    assert_eq!(lockout.map_id, u32::MAX);
    assert_eq!(lockout.difficulty, 0xFFFF_FFFE);
    assert_eq!(lockout.reset_duration, 0xFFFF_FFFD);
    let reset = calendar.resets.first().expect("fixture contains reset");
    assert_eq!(reset.map_id, u32::MAX);
}

#[test]
fn raid_lockout_updated_preserves_unsigned_raw_words() {
    let updated =
        SmsgCalendarRaidLockoutUpdated::decode_body(&fixture("S055-0471-SC-LOCKOUT-UPDATED"))
            .expect("native lockout-update words decode without signed interpretation");
    assert_eq!(updated.map_id, 0x89AB_CDEF);
    assert_eq!(updated.difficulty, 0xFEDC_BA98);
    assert_eq!(updated.old_reset_duration, 0x8765_4321);
    assert_eq!(updated.new_reset_duration, 0x8000_0001);
}

#[test]
fn native_conditionals_and_raw_values_are_preserved() {
    let mut omitted_invites = fixture("S055-042D-CS-ADD-EVENT-OMITTED-INVITES");
    overwrite_u32(&mut omitted_invites, 22, 0xC0);
    let added = CmsgCalendarAddEvent::decode_body(&omitted_invites)
        .expect("bit 0x40 selects omitted invite list");
    assert_eq!(
        added.invite_list.flags(),
        0xC0,
        "unrelated flag bit remains intact"
    );
    assert_eq!(added.invite_list.invitees(), None);
    assert!(matches!(added.encode_body(), Ok(bytes) if bytes.len() == 26));

    let invite_without_time =
        SmsgCalendarEventInvite::decode_body(&fixture("S055-043A-SC-INVITE-NO-TIME"))
            .expect("non-one invite type has no response-time field");
    assert_eq!(invite_without_time.invite_time.invite_type(), 0);
    assert_eq!(invite_without_time.invite_time.response_time(), None);
    let invite_with_time =
        SmsgCalendarEventInvite::decode_body(&fixture("S055-043A-SC-INVITE-WITH-TIME"))
            .expect("invite type one carries response-time field");
    assert_eq!(
        invite_with_time.invite_time.response_time(),
        Some(0x1122_3344)
    );

    let no_lockout = SmsgCalendarRaidLockoutRemoved::decode_body(&fixture(
        "S055-043F-SC-LOCKOUT-REMOVED-NEGATIVE-MAP",
    ))
    .expect("negative native map branch contains only map ID");
    assert_eq!(no_lockout.lockout.map_id(), CalendarMapId::new(-1));
    assert_eq!(no_lockout.lockout.details(), None);
    let lockout = SmsgCalendarRaidLockoutRemoved::decode_body(&fixture(
        "S055-043F-SC-LOCKOUT-REMOVED-LOCKOUT",
    ))
    .expect("nonnegative native map branch carries complete suffix");
    assert!(lockout.lockout.details().is_some());

    let zero_map_bytes = fixture("S055-043F-SC-LOCKOUT-REMOVED-ZERO-MAP");
    let zero_map = SmsgCalendarRaidLockoutRemoved::decode_body(&zero_map_bytes)
        .expect("zero map follows nonnegative native branch");
    assert_eq!(zero_map.lockout.map_id(), CalendarMapId::new(0));
    assert_eq!(
        zero_map.lockout.details(),
        Some(CalendarLockoutDetails {
            difficulty: 3,
            reset_duration: 60,
            instance_id: CalendarInstanceId::new(0x0102_0304_0506_0708),
        })
    );
    assert_eq!(
        zero_map
            .encode_body()
            .expect("zero map branch re-encodes exactly")
            .as_slice(),
        zero_map_bytes.as_slice()
    );
    let independently_constructed = SmsgCalendarRaidLockoutRemoved {
        lockout: CalendarRemovedLockout::with_details(
            CalendarMapId::new(0),
            CalendarLockoutDetails {
                difficulty: 3,
                reset_duration: 60,
                instance_id: CalendarInstanceId::new(0x0102_0304_0506_0708),
            },
        )
        .expect("zero map selects the lockout-details branch"),
    };
    assert_eq!(
        independently_constructed
            .encode_body()
            .expect("independent zero-map value encodes"),
        zero_map_bytes
    );

    let status =
        SmsgCalendarEventInviteStatusAlert::decode_body(&fixture("CAL-INVITE-STATUS-ALERT-RAW"))
            .expect("native 17-byte status-alert layout decodes");
    assert_eq!(status.flags, 0xA1B2_0440, "unknown flag bits remain intact");
    assert_eq!(status.pending_marker, 2, "non-boolean marker is retained");
}

#[test]
fn send_calendar_empty_arrays_decode_and_encode() {
    let empty_calendar_body = fixture("S055-0436-SC-CALENDAR-EMPTY");
    let empty_calendar = SmsgCalendarSendCalendar::decode_body(&empty_calendar_body)
        .expect("zero counts produce a valid header-only calendar body");
    assert_eq!(empty_calendar.pending_invites.len(), 0);
    assert_eq!(empty_calendar.events.len(), 0);
    assert_eq!(empty_calendar.lockouts.len(), 0);
    assert_eq!(empty_calendar.resets.len(), 0);
    assert_eq!(empty_calendar.holidays.len(), 0);
    assert_eq!(
        empty_calendar
            .encode_body()
            .expect("empty list body encodes"),
        empty_calendar_body
    );
    let independently_constructed_calendar = SmsgCalendarSendCalendar {
        pending_invites: Vec::new(),
        events: Vec::new(),
        server_time: 0,
        server_calendar_time: PackedCalendarTime::from_bits(0),
        lockouts: Vec::new(),
        raid_reset_base_time: 0,
        resets: Vec::new(),
        holidays: Vec::new(),
    };
    assert_eq!(
        independently_constructed_calendar
            .encode_body()
            .expect("independent empty calendar encodes"),
        empty_calendar_body
    );

    let empty_members_body = fixture("S055-0438-SC-FILTER-GUILD-EMPTY");
    let empty_members = SmsgCalendarFilterGuild::decode_body(&empty_members_body)
        .expect("zero member count is valid");
    assert_eq!(empty_members.members.len(), 0);
    assert_eq!(
        empty_members
            .encode_body()
            .expect("empty member list encodes"),
        empty_members_body
    );
    let independently_constructed_members = SmsgCalendarFilterGuild {
        members: Vec::new(),
    };
    assert_eq!(
        independently_constructed_members
            .encode_body()
            .expect("independent empty member list encodes"),
        empty_members_body
    );
}

#[test]
fn send_calendar_preserves_unsigned_words_and_nested_arrays() {
    let calendar_body = fixture("S055-0436-SC-CALENDAR-MULTI");
    let calendar = SmsgCalendarSendCalendar::decode_body(&calendar_body)
        .expect("multi-record calendar matches direct native reader sequence");
    assert_eq!(calendar.pending_invites.len(), 2);
    assert_eq!(calendar.events.len(), 2);
    assert_eq!(calendar.lockouts.len(), 2);
    assert_eq!(calendar.resets.len(), 2);
    assert_eq!(calendar.holidays.len(), 1);
    let first_event = calendar
        .events
        .first()
        .expect("fixture contains first event");
    assert_eq!(first_event.event_type, 0xA122_3344);
    assert_eq!(
        first_event.dungeon_id,
        u32::MAX,
        "high-bit dungeon ID stays an unsigned raw word"
    );
    let holiday = calendar.holidays.first().expect("fixture contains holiday");
    assert_eq!(holiday.region, u32::MAX);
    assert_eq!(holiday.looping, 0x8000_0002);
    assert_eq!(holiday.priority, 0x8000_0003);
    assert_eq!(holiday.filter_type, 0x8000_0004);
    assert_eq!(holiday.dates.len(), 26);
    assert_eq!(
        holiday.durations,
        [
            u32::MAX,
            0xFFFF_FFFE,
            0xFFFF_FFFD,
            0xFFFF_FFFC,
            0xFFFF_FFFB,
            0xFFFF_FFFA,
            0xFFFF_FFF9,
            0xFFFF_FFF8,
            0xFFFF_FFF7,
            0xFFFF_FFF6,
        ]
    );
    assert_eq!(holiday.flags.len(), 10);
    assert_eq!(
        calendar
            .encode_body()
            .expect("0x0436 unsigned values re-encode")
            .as_slice(),
        calendar_body.as_slice()
    );
}

#[test]
fn calendar_event_invite_counts_accept_zero_and_one() {
    let mut zero_invites = fixture("S055-0437-SC-EVENT-ONE-INVITE");
    zero_invites.truncate(55);
    overwrite_u32(&mut zero_invites, 51, 0);
    let no_invites = SmsgCalendarSendEvent::decode_body(&zero_invites)
        .expect("zero event-invite count is valid");
    assert_eq!(no_invites.event.invites.len(), 0);

    let full_event = SmsgCalendarSendEvent::decode_body(&fixture("S055-0437-SC-EVENT-ONE-INVITE"))
        .expect("event body includes one complete invite record");
    assert_eq!(full_event.event.invites.len(), 1);
    assert_eq!(
        full_event
            .event
            .invites
            .first()
            .map(|invite| invite.notes.as_bytes()),
        Some(&b"N"[..])
    );
}

#[test]
fn nested_counts_are_rejected_before_collection_growth() {
    let huge_count = u32::MAX.to_le_bytes();
    assert!(SmsgCalendarSendCalendar::decode_body(&huge_count).is_err());
    assert!(SmsgCalendarFilterGuild::decode_body(&huge_count).is_err());

    let mut calendar_event_count = vec![0; 4];
    calendar_event_count.extend_from_slice(&huge_count);
    assert!(SmsgCalendarSendCalendar::decode_body(&calendar_event_count).is_err());

    let mut calendar_lockout_count = vec![0; 20];
    overwrite_u32(&mut calendar_lockout_count, 16, u32::MAX);
    assert!(SmsgCalendarSendCalendar::decode_body(&calendar_lockout_count).is_err());

    let mut calendar_reset_count = vec![0; 28];
    overwrite_u32(&mut calendar_reset_count, 24, u32::MAX);
    assert!(SmsgCalendarSendCalendar::decode_body(&calendar_reset_count).is_err());

    let mut calendar_holiday_count = vec![0; 32];
    overwrite_u32(&mut calendar_holiday_count, 28, u32::MAX);
    assert!(SmsgCalendarSendCalendar::decode_body(&calendar_holiday_count).is_err());

    let mut add_event = fixture("S055-042D-CS-ADD-EVENT-INVITES");
    overwrite_u32(&mut add_event, 26, u32::MAX);
    assert!(CmsgCalendarAddEvent::decode_body(&add_event).is_err());

    let mut full_event = fixture("S055-0437-SC-EVENT-ONE-INVITE");
    overwrite_u32(&mut full_event, 51, u32::MAX);
    assert!(SmsgCalendarSendEvent::decode_body(&full_event).is_err());
}

#[test]
fn calendar_pending_invites_reject_truncated_mandatory_suffix_before_allocation() {
    let mut input = vec![0; 4];
    input.extend_from_slice(&[0; 27]);

    assert!(matches!(
        SmsgCalendarSendCalendar::decode_body(&input),
        Err(CalendarError::Read(ReadError::Truncated {
            offset: 4,
            needed: 28,
            remaining: 27,
        }))
    ));
}

#[test]
fn calendar_events_reject_truncated_following_fields_before_allocation() {
    let mut input = vec![0; 4];
    input.extend_from_slice(&1_u32.to_le_bytes());
    input.extend_from_slice(&[0; 49]);

    assert!(matches!(
        SmsgCalendarSendCalendar::decode_body(&input),
        Err(CalendarError::Read(ReadError::Truncated {
            offset: 8,
            needed: 50,
            remaining: 49,
        }))
    ));
}

#[test]
fn calendar_event_title_rejects_truncated_following_fields() {
    let mut input = vec![0; 4];
    input.extend_from_slice(&1_u32.to_le_bytes());
    input.extend_from_slice(&0x0102_0304_0506_0708_u64.to_le_bytes());
    input.extend_from_slice(b"AB\0");
    input.extend_from_slice(&[0; 39]);

    assert!(matches!(
        SmsgCalendarSendCalendar::decode_body(&input),
        Err(CalendarError::Primitive(PrimitiveError::Read(
            ReadError::MissingTerminator { offset: 16 }
        )))
    ));
}

#[test]
fn conditional_calendar_states_are_validated_by_construction() {
    assert!(matches!(
        CalendarAddEventInviteList::with_invitees(0x40, Vec::new()),
        Err(CalendarError::ConditionalFieldMismatch { .. })
    ));
    assert!(matches!(
        CalendarAddEventInviteList::without_invitees(0),
        Err(CalendarError::ConditionalFieldMismatch { .. })
    ));
    assert!(matches!(
        CalendarInviteResponseTime::without_time(1),
        Err(CalendarError::ConditionalFieldMismatch { .. })
    ));
    assert!(matches!(
        CalendarRemovedLockout::without_details(CalendarMapId::new(0)),
        Err(CalendarError::ConditionalFieldMismatch { .. })
    ));
    assert!(matches!(
        CalendarRemovedLockout::with_details(
            CalendarMapId::new(-1),
            CalendarLockoutDetails {
                difficulty: 3,
                reset_duration: 60,
                instance_id: CalendarInstanceId::new(0x0102_0304_0506_0708),
            }
        ),
        Err(CalendarError::ConditionalFieldMismatch { .. })
    ));
}

#[test]
fn send_event_dungeon_id_preserves_high_bit_as_unsigned_u32() {
    let event = SmsgCalendarSendEvent::decode_body(&fixture("S055-0437-SC-EVENT-ONE-INVITE"))
        .expect("native dungeon ID word decodes without signed interpretation");
    assert_eq!(event.event.dungeon_id, u32::MAX);
    assert_eq!(
        event
            .encode_body()
            .expect("unsigned high-bit dungeon ID re-encodes")
            .as_slice(),
        fixture("S055-0437-SC-EVENT-ONE-INVITE").as_slice()
    );
}

#[test]
fn invite_alert_event_type_preserves_high_bit_as_unsigned_u32() {
    let fixture_id = "S055-0440-SC-INVITE-ALERT-HIGH-EVENT-TYPE";
    let alert = SmsgCalendarEventInviteAlert::decode_body(&fixture(fixture_id))
        .expect("native event-type word decodes without signed interpretation");
    assert_eq!(alert.event_type, 0x8000_0004);
    assert_eq!(
        alert
            .encode_body()
            .expect("unsigned event-type word re-encodes"),
        fixture(fixture_id)
    );
}

#[test]
fn packed_guid_accepts_selected_zero_octet_and_encodes_canonically() {
    let noncanonical = fixture("S055-0433-CS-REMOVE-INVITE-SELECTED-ZERO");
    let decoded = CmsgCalendarEventRemoveInvite::decode_body(&noncanonical)
        .expect("selected zero packed-GUID octet is valid input");
    assert_eq!(decoded.invitee.value(), 1);

    let encoded = decoded
        .encode_body()
        .expect("GUID encoder emits canonical mask");
    let expected = fixture("S055-0433-CS-REMOVE-INVITE-CANONICAL");
    assert_eq!(encoded, expected);
    let independently_constructed = CmsgCalendarEventRemoveInvite {
        invitee: Guid::new(1),
        invite_id: CalendarInviteId::new(1),
        moderator_invite_id: CalendarInviteId::new(2),
        event_id: CalendarEventId::new(3),
    };
    assert_eq!(
        independently_constructed
            .encode_body()
            .expect("independent selected-zero case encodes canonically"),
        expected
    );
}

#[test]
fn bounded_native_strings_accept_capacity_and_reject_capacity_plus_one() {
    check_bounded_string(
        "S055-0436-SC-CALENDAR-MULTI",
        57,
        127,
        SmsgCalendarSendCalendar::decode_body,
        SmsgCalendarSendCalendar::encode_body,
    );
    let calendar_body = fixture("S055-0436-SC-CALENDAR-MULTI");
    let holiday_filename_start = calendar_body
        .len()
        .checked_sub(2)
        .expect("holiday fixture ends with one-byte name and NUL");
    check_bounded_string(
        "S055-0436-SC-CALENDAR-MULTI",
        holiday_filename_start,
        63,
        SmsgCalendarSendCalendar::decode_body,
        SmsgCalendarSendCalendar::encode_body,
    );
    check_bounded_string(
        "S055-0437-SC-EVENT-ONE-INVITE",
        18,
        127,
        SmsgCalendarSendEvent::decode_body,
        SmsgCalendarSendEvent::encode_body,
    );
    check_bounded_string(
        "S055-0437-SC-EVENT-ONE-INVITE",
        20,
        1023,
        SmsgCalendarSendEvent::decode_body,
        SmsgCalendarSendEvent::encode_body,
    );
    check_bounded_string(
        "S055-0437-SC-EVENT-ONE-INVITE",
        80,
        127,
        SmsgCalendarSendEvent::decode_body,
        SmsgCalendarSendEvent::encode_body,
    );
    check_bounded_string(
        "S055-043D-SC-COMMAND-RESULT",
        4,
        127,
        SmsgCalendarCommandResult::decode_body,
        SmsgCalendarCommandResult::encode_body,
    );
    check_bounded_string(
        "S055-043D-SC-COMMAND-RESULT",
        5,
        47,
        SmsgCalendarCommandResult::decode_body,
        SmsgCalendarCommandResult::encode_body,
    );
    check_bounded_string(
        "S055-0440-SC-INVITE-ALERT",
        8,
        127,
        SmsgCalendarEventInviteAlert::decode_body,
        SmsgCalendarEventInviteAlert::encode_body,
    );
    check_bounded_string(
        "S055-0444-SC-EVENT-UPDATED-ALERT",
        26,
        127,
        SmsgCalendarEventUpdatedAlert::decode_body,
        SmsgCalendarEventUpdatedAlert::encode_body,
    );
    check_bounded_string(
        "S055-0444-SC-EVENT-UPDATED-ALERT",
        32,
        1023,
        SmsgCalendarEventUpdatedAlert::decode_body,
        SmsgCalendarEventUpdatedAlert::encode_body,
    );
    check_bounded_string(
        "S055-0460-SC-INVITE-NOTES",
        17,
        127,
        SmsgCalendarEventInviteNotes::decode_body,
        SmsgCalendarEventInviteNotes::encode_body,
    );
    check_bounded_string(
        "S055-0461-SC-INVITE-NOTES-ALERT",
        8,
        127,
        SmsgCalendarEventInviteNotesAlert::decode_body,
        SmsgCalendarEventInviteNotesAlert::encode_body,
    );
}

#[test]
fn over_capacity_strings_fail_encoder_validation() {
    check_encoder_limit(
        "S055-0436-SC-CALENDAR-MULTI",
        127,
        SmsgCalendarSendCalendar::decode_body,
        |message, value| message.events.first_mut().expect("fixture has event").title = value,
        SmsgCalendarSendCalendar::encoded_body_len,
    );
    check_encoder_limit(
        "S055-0436-SC-CALENDAR-MULTI",
        63,
        SmsgCalendarSendCalendar::decode_body,
        |message, value| {
            message
                .holidays
                .first_mut()
                .expect("fixture has holiday")
                .texture_filename = value;
        },
        SmsgCalendarSendCalendar::encoded_body_len,
    );
    check_encoder_limit(
        "S055-0437-SC-EVENT-ONE-INVITE",
        127,
        SmsgCalendarSendEvent::decode_body,
        |message, value| message.event.title = value,
        SmsgCalendarSendEvent::encoded_body_len,
    );
    check_encoder_limit(
        "S055-0437-SC-EVENT-ONE-INVITE",
        1023,
        SmsgCalendarSendEvent::decode_body,
        |message, value| message.event.description = value,
        SmsgCalendarSendEvent::encoded_body_len,
    );
    check_encoder_limit(
        "S055-0437-SC-EVENT-ONE-INVITE",
        127,
        SmsgCalendarSendEvent::decode_body,
        |message, value| {
            message
                .event
                .invites
                .first_mut()
                .expect("fixture has invite")
                .notes = value;
        },
        SmsgCalendarSendEvent::encoded_body_len,
    );
    check_encoder_limit(
        "S055-043D-SC-COMMAND-RESULT",
        127,
        SmsgCalendarCommandResult::decode_body,
        |message, value| message.parameter = value,
        SmsgCalendarCommandResult::encoded_body_len,
    );
    check_encoder_limit(
        "S055-043D-SC-COMMAND-RESULT",
        47,
        SmsgCalendarCommandResult::decode_body,
        |message, value| message.secondary_text = value,
        SmsgCalendarCommandResult::encoded_body_len,
    );
    check_encoder_limit(
        "S055-0440-SC-INVITE-ALERT",
        127,
        SmsgCalendarEventInviteAlert::decode_body,
        |message, value| message.title = value,
        SmsgCalendarEventInviteAlert::encoded_body_len,
    );
    check_encoder_limit(
        "S055-0444-SC-EVENT-UPDATED-ALERT",
        127,
        SmsgCalendarEventUpdatedAlert::decode_body,
        |message, value| message.title = value,
        SmsgCalendarEventUpdatedAlert::encoded_body_len,
    );
    check_encoder_limit(
        "S055-0444-SC-EVENT-UPDATED-ALERT",
        1023,
        SmsgCalendarEventUpdatedAlert::decode_body,
        |message, value| message.description = value,
        SmsgCalendarEventUpdatedAlert::encoded_body_len,
    );
    check_encoder_limit(
        "S055-0460-SC-INVITE-NOTES",
        127,
        SmsgCalendarEventInviteNotes::decode_body,
        |message, value| message.notes = value,
        SmsgCalendarEventInviteNotes::encoded_body_len,
    );
    check_encoder_limit(
        "S055-0461-SC-INVITE-NOTES-ALERT",
        127,
        SmsgCalendarEventInviteNotesAlert::decode_body,
        |message, value| message.notes = value,
        SmsgCalendarEventInviteNotesAlert::encoded_body_len,
    );
}

#[test]
fn catalog_direction_and_codec_status_match_admitted_scope() {
    let client_opcodes = [
        0x0429, 0x042A, 0x042B, 0x042C, 0x042D, 0x042E, 0x042F, 0x0430, 0x0431, 0x0432, 0x0433,
        0x0434, 0x0435, 0x0447, 0x04BA,
    ];
    let server_opcodes = [
        0x0436, 0x0437, 0x0438, 0x0439, 0x043A, 0x043B, 0x043C, 0x043D, 0x043E, 0x043F, 0x0440,
        0x0441, 0x0442, 0x0443, 0x0444, 0x0445, 0x0448, 0x0460, 0x0461, 0x0471, 0x04BB,
    ];
    let client_constants: [u32; 15] = [
        CmsgCalendarGetCalendar::OPCODE,
        CmsgCalendarGetEvent::OPCODE,
        CmsgCalendarGuildFilter::OPCODE,
        CmsgCalendarArenaTeam::OPCODE,
        CmsgCalendarAddEvent::OPCODE,
        CmsgCalendarUpdateEvent::OPCODE,
        CmsgCalendarRemoveEvent::OPCODE,
        CmsgCalendarCopyEvent::OPCODE,
        CmsgCalendarEventInvite::OPCODE,
        CmsgCalendarEventRsvp::OPCODE,
        CmsgCalendarEventRemoveInvite::OPCODE,
        CmsgCalendarEventStatus::OPCODE,
        CmsgCalendarEventModeratorStatus::OPCODE,
        CmsgCalendarGetNumPending::OPCODE,
        CmsgCalendarEventSignup::OPCODE,
    ];
    assert_eq!(client_constants, client_opcodes);
    let server_constants: [u16; 21] = [
        SmsgCalendarSendCalendar::OPCODE,
        SmsgCalendarSendEvent::OPCODE,
        SmsgCalendarFilterGuild::OPCODE,
        SmsgCalendarArenaTeam::OPCODE,
        SmsgCalendarEventInvite::OPCODE,
        SmsgCalendarEventInviteRemoved::OPCODE,
        SmsgCalendarEventStatus::OPCODE,
        SmsgCalendarCommandResult::OPCODE,
        SmsgCalendarRaidLockoutAdded::OPCODE,
        SmsgCalendarRaidLockoutRemoved::OPCODE,
        SmsgCalendarEventInviteAlert::OPCODE,
        SmsgCalendarEventInviteRemovedAlert::OPCODE,
        SmsgCalendarEventInviteStatusAlert::OPCODE,
        SmsgCalendarEventRemovedAlert::OPCODE,
        SmsgCalendarEventUpdatedAlert::OPCODE,
        SmsgCalendarEventModeratorStatusAlert::OPCODE,
        SmsgCalendarSendNumPending::OPCODE,
        SmsgCalendarEventInviteNotes::OPCODE,
        SmsgCalendarEventInviteNotesAlert::OPCODE,
        SmsgCalendarRaidLockoutUpdated::OPCODE,
        SmsgCalendarClearPendingAction::OPCODE,
    ];
    assert_eq!(server_constants, server_opcodes);
    for opcode in client_opcodes {
        let info = resolve_client_opcode(ClientOpcode::new(opcode))
            .expect("admitted client opcode resolves with a codec");
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
        assert_eq!(
            info.direction().client_to_server(),
            DirectionClaim::Catalogued
        );
    }
    for opcode in server_opcodes {
        let info = resolve_server_opcode(ServerOpcode::new(opcode))
            .expect("admitted server opcode resolves with a codec");
        assert_eq!(info.codec_status(), CodecStatus::Implemented);
        assert_eq!(
            info.direction().server_to_client(),
            DirectionClaim::Catalogued
        );
    }
    let notes_request = opcode_info(0x045F).expect("catalog-only slot remains visible");
    assert_eq!(notes_request.codec_status(), CodecStatus::Unimplemented);
    assert_eq!(
        notes_request.direction().client_to_server(),
        DirectionClaim::Unresolved
    );
    assert_eq!(
        notes_request.direction().server_to_client(),
        DirectionClaim::Unresolved
    );
    assert!(resolve_client_opcode(ClientOpcode::new(0x045F)).is_err());
    assert_eq!(CmsgCalendarGetNumPending::OPCODE, 0x0447);
    assert_eq!(SmsgCalendarSendNumPending::OPCODE, 0x0448);
}

macro_rules! check_calendar_decoder {
    ($message:ty, $input:expr) => {
        check_arbitrary_decode(
            <$message>::decode_body($input),
            <$message>::encode_body,
            <$message>::encoded_body_len,
            <$message>::decode_body,
        )
    };
}

proptest! {
    #[test]
    fn arbitrary_inputs_do_not_panic_in_calendar_decoders(input in collection::vec(any::<u8>(), 0..2048)) {
        check_calendar_decoder!(CmsgCalendarGetCalendar, &input);
        check_calendar_decoder!(CmsgCalendarGetEvent, &input);
        check_calendar_decoder!(CmsgCalendarGuildFilter, &input);
        check_calendar_decoder!(CmsgCalendarArenaTeam, &input);
        check_calendar_decoder!(CmsgCalendarAddEvent, &input);
        check_calendar_decoder!(CmsgCalendarUpdateEvent, &input);
        check_calendar_decoder!(CmsgCalendarRemoveEvent, &input);
        check_calendar_decoder!(CmsgCalendarCopyEvent, &input);
        check_calendar_decoder!(CmsgCalendarEventInvite, &input);
        check_calendar_decoder!(CmsgCalendarEventRsvp, &input);
        check_calendar_decoder!(CmsgCalendarEventRemoveInvite, &input);
        check_calendar_decoder!(CmsgCalendarEventStatus, &input);
        check_calendar_decoder!(CmsgCalendarEventModeratorStatus, &input);
        check_calendar_decoder!(CmsgCalendarGetNumPending, &input);
        check_calendar_decoder!(CmsgCalendarEventSignup, &input);
        check_calendar_decoder!(SmsgCalendarSendCalendar, &input);
        check_calendar_decoder!(SmsgCalendarSendEvent, &input);
        check_calendar_decoder!(SmsgCalendarFilterGuild, &input);
        check_calendar_decoder!(SmsgCalendarArenaTeam, &input);
        check_calendar_decoder!(SmsgCalendarEventInvite, &input);
        check_calendar_decoder!(SmsgCalendarEventInviteRemoved, &input);
        check_calendar_decoder!(SmsgCalendarEventStatus, &input);
        check_calendar_decoder!(SmsgCalendarCommandResult, &input);
        check_calendar_decoder!(SmsgCalendarRaidLockoutAdded, &input);
        check_calendar_decoder!(SmsgCalendarRaidLockoutRemoved, &input);
        check_calendar_decoder!(SmsgCalendarEventInviteAlert, &input);
        check_calendar_decoder!(SmsgCalendarEventInviteRemovedAlert, &input);
        check_calendar_decoder!(SmsgCalendarEventInviteStatusAlert, &input);
        check_calendar_decoder!(SmsgCalendarEventRemovedAlert, &input);
        check_calendar_decoder!(SmsgCalendarEventUpdatedAlert, &input);
        check_calendar_decoder!(SmsgCalendarEventModeratorStatusAlert, &input);
        check_calendar_decoder!(SmsgCalendarSendNumPending, &input);
        check_calendar_decoder!(SmsgCalendarEventInviteNotes, &input);
        check_calendar_decoder!(SmsgCalendarEventInviteNotesAlert, &input);
        check_calendar_decoder!(SmsgCalendarRaidLockoutUpdated, &input);
        check_calendar_decoder!(SmsgCalendarClearPendingAction, &input);
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one independently constructed value per admitted fixture keeps write coverage auditable"
)]
#[test]
fn separately_constructed_messages_encode_each_independent_fixture() {
    fn check<T, E, L>(fixture_id: &str, expected: &T, encode: E, encoded_len: L)
    where
        E: Fn(&T) -> Result<Vec<u8>, CalendarError>,
        L: Fn(&T) -> Result<usize, CalendarError>,
    {
        let expected_bytes = fixture(fixture_id);
        assert_eq!(
            encoded_len(expected).expect("independent expected message has valid size"),
            expected_bytes.len(),
            "encoded length for {fixture_id}"
        );
        assert_eq!(
            encode(expected).expect("independently constructed message encodes"),
            expected_bytes,
            "writer output matches independent fixture {fixture_id}"
        );
    }

    fn text(bytes: &[u8]) -> WireCString {
        WireCString::try_from_bytes(bytes).expect("test string has no interior NUL")
    }

    check(
        "S055-0429-CS-EMPTY",
        &CmsgCalendarGetCalendar,
        CmsgCalendarGetCalendar::encode_body,
        CmsgCalendarGetCalendar::encoded_body_len,
    );
    check(
        "S055-042A-CS-EVENT-ID",
        &CmsgCalendarGetEvent {
            event_id: CalendarEventId::new(0x0102_0304_0506_0708),
        },
        CmsgCalendarGetEvent::encode_body,
        CmsgCalendarGetEvent::encoded_body_len,
    );
    check(
        "S055-042B-CS-GUILD-FILTER",
        &CmsgCalendarGuildFilter {
            minimum_level: 10,
            maximum_level: 80,
            minimum_rank: 3,
        },
        CmsgCalendarGuildFilter::encode_body,
        CmsgCalendarGuildFilter::encoded_body_len,
    );
    check(
        "S055-042C-CS-ARENA-TEAM",
        &CmsgCalendarArenaTeam {
            arena_team_id: 0xA1B2_C3D4,
        },
        CmsgCalendarArenaTeam::encode_body,
        CmsgCalendarArenaTeam::encoded_body_len,
    );
    check(
        "S055-042D-CS-ADD-EVENT-INVITES",
        &CmsgCalendarAddEvent {
            title: text(b"A"),
            description: text(b"D"),
            event_type: 2,
            repeat_option: 1,
            maximum_invites: 4,
            dungeon_id: -1,
            event_time: PackedCalendarTime::from_bits(0x1122_3344),
            time_zone_time: PackedCalendarTime::from_bits(0x5566_7788),
            invite_list: CalendarAddEventInviteList::with_invitees(
                0,
                vec![CalendarAddInvitee {
                    character: Guid::new(0x0102_0304_0506_0708),
                    status: 2,
                    rank: 3,
                }],
            )
            .expect("clear invite-list selector stores invite records"),
        },
        CmsgCalendarAddEvent::encode_body,
        CmsgCalendarAddEvent::encoded_body_len,
    );
    check(
        "S055-042D-CS-ADD-EVENT-OMITTED-INVITES",
        &CmsgCalendarAddEvent {
            title: text(b"G"),
            description: text(b"N"),
            event_type: 3,
            repeat_option: 0,
            maximum_invites: 0,
            dungeon_id: -1,
            event_time: PackedCalendarTime::from_bits(0x0102_0304),
            time_zone_time: PackedCalendarTime::from_bits(0x0506_0708),
            invite_list: CalendarAddEventInviteList::without_invitees(0x40)
                .expect("set invite-list selector omits invite records"),
        },
        CmsgCalendarAddEvent::encode_body,
        CmsgCalendarAddEvent::encoded_body_len,
    );
    check(
        "S055-042E-CS-UPDATE-EVENT",
        &CmsgCalendarUpdateEvent {
            event_id: CalendarEventId::new(0x0102_0304_0506_0708),
            moderator_invite_id: CalendarInviteId::new(0x1112_1314_1516_1718),
            title: text(b"U"),
            description: text(b"D"),
            event_type: 4,
            repeat_option: 2,
            maximum_invites: 5,
            dungeon_id: -1,
            event_time: PackedCalendarTime::from_bits(0x1122_3344),
            time_zone_time: PackedCalendarTime::from_bits(0x5566_7788),
            flags: 0x100,
        },
        CmsgCalendarUpdateEvent::encode_body,
        CmsgCalendarUpdateEvent::encoded_body_len,
    );
    check(
        "S055-042F-CS-REMOVE-EVENT",
        &CmsgCalendarRemoveEvent {
            event_id: CalendarEventId::new(0x0102_0304_0506_0708),
            moderator_invite_id: CalendarInviteId::new(0x1112_1314_1516_1718),
            guild_event_marker: 1,
        },
        CmsgCalendarRemoveEvent::encode_body,
        CmsgCalendarRemoveEvent::encoded_body_len,
    );
    check(
        "S055-0430-CS-COPY-EVENT",
        &CmsgCalendarCopyEvent {
            event_id: CalendarEventId::new(0x0102_0304_0506_0708),
            invite_id: CalendarInviteId::new(0x1112_1314_1516_1718),
            time: PackedCalendarTime::from_bits(0x1122_3344),
        },
        CmsgCalendarCopyEvent::encode_body,
        CmsgCalendarCopyEvent::encoded_body_len,
    );
    check(
        "S055-0431-CS-EVENT-INVITE",
        &CmsgCalendarEventInvite {
            event_id: CalendarEventId::new(0x0102_0304_0506_0708),
            moderator_invite_id: CalendarInviteId::new(0x1112_1314_1516_1718),
            character_name: text(b"N"),
            new_event_marker: 1,
            guild_event_marker: 0,
        },
        CmsgCalendarEventInvite::encode_body,
        CmsgCalendarEventInvite::encoded_body_len,
    );
    check(
        "S055-0432-CS-EVENT-RSVP",
        &CmsgCalendarEventRsvp {
            event_id: CalendarEventId::new(0x0102_0304_0506_0708),
            invite_id: CalendarInviteId::new(0x1112_1314_1516_1718),
            status: 0x1122_3344,
        },
        CmsgCalendarEventRsvp::encode_body,
        CmsgCalendarEventRsvp::encoded_body_len,
    );
    check(
        "S055-0433-CS-REMOVE-INVITE",
        &CmsgCalendarEventRemoveInvite {
            invitee: Guid::new(0x0102_0304_0506_0708),
            invite_id: CalendarInviteId::new(0x1112_1314_1516_1718),
            moderator_invite_id: CalendarInviteId::new(0x2122_2324_2526_2728),
            event_id: CalendarEventId::new(0x3132_3334_3536_3738),
        },
        CmsgCalendarEventRemoveInvite::encode_body,
        CmsgCalendarEventRemoveInvite::encoded_body_len,
    );
    check(
        "S055-0434-CS-EVENT-STATUS",
        &CmsgCalendarEventStatus {
            invitee: Guid::new(0x0102_0304_0506_0708),
            event_id: CalendarEventId::new(0x1112_1314_1516_1718),
            invite_id: CalendarInviteId::new(0x2122_2324_2526_2728),
            moderator_invite_id: CalendarInviteId::new(0x3132_3334_3536_3738),
            status: 0x0102_0304,
        },
        CmsgCalendarEventStatus::encode_body,
        CmsgCalendarEventStatus::encoded_body_len,
    );
    check(
        "S055-0435-CS-MODERATOR-STATUS",
        &CmsgCalendarEventModeratorStatus {
            invitee: Guid::new(0x0102_0304_0506_0708),
            event_id: CalendarEventId::new(0x1112_1314_1516_1718),
            invite_id: CalendarInviteId::new(0x2122_2324_2526_2728),
            moderator_invite_id: CalendarInviteId::new(0x3132_3334_3536_3738),
            rank: 0x0506_0708,
        },
        CmsgCalendarEventModeratorStatus::encode_body,
        CmsgCalendarEventModeratorStatus::encoded_body_len,
    );

    let calendar = SmsgCalendarSendCalendar {
        pending_invites: vec![
            CalendarPendingInvite {
                event_id: CalendarEventId::new(0x0102_0304_0506_0708),
                invite_id: CalendarInviteId::new(0x1112_1314_1516_1718),
                status: 0xFF,
                rank: 2,
                invite_type: 1,
                inviter: Guid::new(0),
            },
            CalendarPendingInvite {
                event_id: CalendarEventId::new(0x2122_2324_2526_2728),
                invite_id: CalendarInviteId::new(0x3132_3334_3536_3738),
                status: 3,
                rank: 4,
                invite_type: 5,
                inviter: Guid::new(0x11),
            },
        ],
        events: vec![
            CalendarDayEvent {
                event_id: CalendarEventId::new(0x0102_0304_0506_0708),
                title: text(b"E1"),
                event_type: 0xA122_3344,
                event_time: PackedCalendarTime::from_bits(0x5566_7788),
                flags: 0xAABB_CCDD,
                dungeon_id: u32::MAX,
                creator: Guid::new(0x11),
            },
            CalendarDayEvent {
                event_id: CalendarEventId::new(0x1112_1314_1516_1718),
                title: text(b"E2"),
                event_type: 0x0102_0304,
                event_time: PackedCalendarTime::from_bits(0x0506_0708),
                flags: u32::MAX,
                dungeon_id: 0x212,
                creator: Guid::new(0x22),
            },
        ],
        server_time: 0x1111_1111,
        server_calendar_time: PackedCalendarTime::from_bits(0x2222_2222),
        lockouts: vec![
            CalendarLockout {
                map_id: u32::MAX,
                difficulty: 0xFFFF_FFFE,
                reset_duration: 0xFFFF_FFFD,
                instance_id: CalendarInstanceId::new(0x0102_0304_0506_0708),
            },
            CalendarLockout {
                map_id: 0x212,
                difficulty: 3,
                reset_duration: 120,
                instance_id: CalendarInstanceId::new(0x1112_1314_1516_1718),
            },
        ],
        raid_reset_base_time: 0x3333_3333,
        resets: vec![
            CalendarReset {
                map_id: u32::MAX,
                period: 604_800,
                offset: 10,
            },
            CalendarReset {
                map_id: 0x212,
                period: 1_209_600,
                offset: 20,
            },
        ],
        holidays: vec![CalendarHoliday {
            id: 7,
            region: u32::MAX,
            looping: 0x8000_0002,
            priority: 0x8000_0003,
            filter_type: 0x8000_0004,
            dates: [
                PackedCalendarTime::from_bits(0x1000_0000),
                PackedCalendarTime::from_bits(0x1000_0001),
                PackedCalendarTime::from_bits(0x1000_0002),
                PackedCalendarTime::from_bits(0x1000_0003),
                PackedCalendarTime::from_bits(0x1000_0004),
                PackedCalendarTime::from_bits(0x1000_0005),
                PackedCalendarTime::from_bits(0x1000_0006),
                PackedCalendarTime::from_bits(0x1000_0007),
                PackedCalendarTime::from_bits(0x1000_0008),
                PackedCalendarTime::from_bits(0x1000_0009),
                PackedCalendarTime::from_bits(0x1000_000A),
                PackedCalendarTime::from_bits(0x1000_000B),
                PackedCalendarTime::from_bits(0x1000_000C),
                PackedCalendarTime::from_bits(0x1000_000D),
                PackedCalendarTime::from_bits(0x1000_000E),
                PackedCalendarTime::from_bits(0x1000_000F),
                PackedCalendarTime::from_bits(0x1000_0010),
                PackedCalendarTime::from_bits(0x1000_0011),
                PackedCalendarTime::from_bits(0x1000_0012),
                PackedCalendarTime::from_bits(0x1000_0013),
                PackedCalendarTime::from_bits(0x1000_0014),
                PackedCalendarTime::from_bits(0x1000_0015),
                PackedCalendarTime::from_bits(0x1000_0016),
                PackedCalendarTime::from_bits(0x1000_0017),
                PackedCalendarTime::from_bits(0x1000_0018),
                PackedCalendarTime::from_bits(0x1000_0019),
            ],
            durations: [
                u32::MAX,
                0xFFFF_FFFE,
                0xFFFF_FFFD,
                0xFFFF_FFFC,
                0xFFFF_FFFB,
                0xFFFF_FFFA,
                0xFFFF_FFF9,
                0xFFFF_FFF8,
                0xFFFF_FFF7,
                0xFFFF_FFF6,
            ],
            flags: [
                0x2000_0000,
                0x2000_0001,
                0x2000_0002,
                0x2000_0003,
                0x2000_0004,
                0x2000_0005,
                0x2000_0006,
                0x2000_0007,
                0x2000_0008,
                0x2000_0009,
            ],
            texture_filename: text(b"H"),
        }],
    };
    check(
        "S055-0436-SC-CALENDAR-MULTI",
        &calendar,
        SmsgCalendarSendCalendar::encode_body,
        SmsgCalendarSendCalendar::encoded_body_len,
    );
    check(
        "S055-0437-SC-EVENT-ONE-INVITE",
        &SmsgCalendarSendEvent {
            send_type: 2,
            event: CalendarEvent {
                creator: Guid::new(0x0102_0304_0506_0708),
                event_id: CalendarEventId::new(0x1112_1314_1516_1718),
                title: text(b"T"),
                description: text(b"Desc"),
                event_type: 3,
                repeat_option: 1,
                maximum_invites: 5,
                dungeon_id: u32::MAX,
                flags: 0x440,
                event_time: PackedCalendarTime::from_bits(0x1122_3344),
                time_zone_time: PackedCalendarTime::from_bits(0x5566_7788),
                guild_id: 0xAABB_CCDD,
                invites: vec![CalendarInvite {
                    invitee: Guid::new(0x2122_2324_2526_2728),
                    level: 70,
                    status: 2,
                    rank: 1,
                    invite_type: 0,
                    invite_id: CalendarInviteId::new(0x3132_3334_3536_3738),
                    response_time: 0x1234_5678,
                    notes: text(b"N"),
                }],
            },
        },
        SmsgCalendarSendEvent::encode_body,
        SmsgCalendarSendEvent::encoded_body_len,
    );
    check(
        "S055-0438-SC-FILTER-GUILD-TWO",
        &SmsgCalendarFilterGuild {
            members: vec![
                CalendarMember {
                    character: Guid::new(0x11),
                    level: 70,
                },
                CalendarMember {
                    character: Guid::new(0x22),
                    level: 71,
                },
            ],
        },
        SmsgCalendarFilterGuild::encode_body,
        SmsgCalendarFilterGuild::encoded_body_len,
    );
    check(
        "S055-0439-SC-ARENA-TEAM-TWO",
        &SmsgCalendarArenaTeam {
            members: vec![
                CalendarMember {
                    character: Guid::new(0x33),
                    level: 70,
                },
                CalendarMember {
                    character: Guid::new(0x44),
                    level: 71,
                },
            ],
        },
        SmsgCalendarArenaTeam::encode_body,
        SmsgCalendarArenaTeam::encoded_body_len,
    );
    check(
        "S055-043A-SC-INVITE-NO-TIME",
        &SmsgCalendarEventInvite {
            invitee: Guid::new(0x0102_0304_0506_0708),
            event_id: CalendarEventId::new(0x1112_1314_1516_1718),
            invite_id: CalendarInviteId::new(0x2122_2324_2526_2728),
            level: 70,
            status: 2,
            invite_time: CalendarInviteResponseTime::without_time(0)
                .expect("non-one invite selector omits response time"),
            clear_pending_marker: 2,
        },
        SmsgCalendarEventInvite::encode_body,
        SmsgCalendarEventInvite::encoded_body_len,
    );
    check(
        "S055-043A-SC-INVITE-WITH-TIME",
        &SmsgCalendarEventInvite {
            invitee: Guid::new(0x0102_0304_0506_0708),
            event_id: CalendarEventId::new(0x1112_1314_1516_1718),
            invite_id: CalendarInviteId::new(0x2122_2324_2526_2728),
            level: 70,
            status: 2,
            invite_time: CalendarInviteResponseTime::with_time(0x1122_3344),
            clear_pending_marker: 0,
        },
        SmsgCalendarEventInvite::encode_body,
        SmsgCalendarEventInvite::encoded_body_len,
    );
    check(
        "S055-043B-SC-INVITE-REMOVED",
        &SmsgCalendarEventInviteRemoved {
            invitee: Guid::new(0x0102_0304_0506_0708),
            event_id: CalendarEventId::new(0x1112_1314_1516_1718),
            flags: u32::MAX,
            clear_pending_marker: 2,
        },
        SmsgCalendarEventInviteRemoved::encode_body,
        SmsgCalendarEventInviteRemoved::encoded_body_len,
    );
    check(
        "S055-043C-SC-INVITE-STATUS",
        &SmsgCalendarEventStatus {
            invitee: Guid::new(0x0102_0304_0506_0708),
            event_id: CalendarEventId::new(0x1112_1314_1516_1718),
            event_time: PackedCalendarTime::from_bits(0x1122_3344),
            flags: u32::MAX,
            status: 0xFE,
            rank_marker: 2,
            response_time: 0x5566_7788,
        },
        SmsgCalendarEventStatus::encode_body,
        SmsgCalendarEventStatus::encoded_body_len,
    );
    check(
        "S055-043D-SC-COMMAND-RESULT",
        &SmsgCalendarCommandResult {
            result_context: 0x1122_3344,
            parameter: text(b""),
            secondary_text: text(b"P"),
            result: 0xAABB_CCDD,
        },
        SmsgCalendarCommandResult::encode_body,
        SmsgCalendarCommandResult::encoded_body_len,
    );
    check(
        "S055-043E-SC-LOCKOUT-ADDED",
        &SmsgCalendarRaidLockoutAdded {
            event_time: PackedCalendarTime::from_bits(0x1122_3344),
            map_id: u32::MAX,
            difficulty: 4,
            reset_duration: 60,
            instance_id: CalendarInstanceId::new(0x0102_0304_0506_0708),
        },
        SmsgCalendarRaidLockoutAdded::encode_body,
        SmsgCalendarRaidLockoutAdded::encoded_body_len,
    );
    check(
        "S055-043F-SC-LOCKOUT-REMOVED-NEGATIVE-MAP",
        &SmsgCalendarRaidLockoutRemoved {
            lockout: CalendarRemovedLockout::without_details(CalendarMapId::new(-1))
                .expect("negative map selects suffix-free removal"),
        },
        SmsgCalendarRaidLockoutRemoved::encode_body,
        SmsgCalendarRaidLockoutRemoved::encoded_body_len,
    );
    check(
        "S055-043F-SC-LOCKOUT-REMOVED-LOCKOUT",
        &SmsgCalendarRaidLockoutRemoved {
            lockout: CalendarRemovedLockout::with_details(
                CalendarMapId::new(0x212),
                CalendarLockoutDetails {
                    difficulty: 3,
                    reset_duration: 60,
                    instance_id: CalendarInstanceId::new(0x0102_0304_0506_0708),
                },
            )
            .expect("nonnegative map carries complete lockout suffix"),
        },
        SmsgCalendarRaidLockoutRemoved::encode_body,
        SmsgCalendarRaidLockoutRemoved::encoded_body_len,
    );
    check(
        "S055-0440-SC-INVITE-ALERT",
        &SmsgCalendarEventInviteAlert {
            event_id: CalendarEventId::new(0x0102_0304_0506_0708),
            title: text(b"Alert"),
            event_time: PackedCalendarTime::from_bits(0x1122_3344),
            flags: u32::MAX,
            event_type: 4,
            dungeon_id: -1,
            invite_id: CalendarInviteId::new(0x1112_1314_1516_1718),
            status: 0xFE,
            rank: 0xFF,
            creator: Guid::new(0x2122_2324_2526_2728),
            inviter: Guid::new(0x3132_3334_3536_3738),
        },
        SmsgCalendarEventInviteAlert::encode_body,
        SmsgCalendarEventInviteAlert::encoded_body_len,
    );
    check(
        "S055-0441-SC-INVITE-REMOVED-ALERT",
        &SmsgCalendarEventInviteRemovedAlert {
            event_id: CalendarEventId::new(0x0102_0304_0506_0708),
            event_time: PackedCalendarTime::from_bits(0x1122_3344),
            flags: u32::MAX,
            status: 2,
        },
        SmsgCalendarEventInviteRemovedAlert::encode_body,
        SmsgCalendarEventInviteRemovedAlert::encoded_body_len,
    );
    check(
        "CAL-INVITE-STATUS-ALERT-RAW",
        &SmsgCalendarEventInviteStatusAlert {
            event_id: CalendarEventId::new(0x8877_6655_4433_2211),
            event_time: PackedCalendarTime::from_bits(0x1122_3344),
            flags: 0xA1B2_0440,
            pending_marker: 2,
        },
        SmsgCalendarEventInviteStatusAlert::encode_body,
        SmsgCalendarEventInviteStatusAlert::encoded_body_len,
    );
    check(
        "S055-0443-SC-EVENT-REMOVED-ALERT",
        &SmsgCalendarEventRemovedAlert {
            clear_pending_marker: 2,
            event_id: CalendarEventId::new(0x0102_0304_0506_0708),
            event_time: PackedCalendarTime::from_bits(0x1122_3344),
        },
        SmsgCalendarEventRemovedAlert::encode_body,
        SmsgCalendarEventRemovedAlert::encoded_body_len,
    );
    check(
        "S055-0444-SC-EVENT-UPDATED-ALERT",
        &SmsgCalendarEventUpdatedAlert {
            show_alert_marker: 1,
            event_id: CalendarEventId::new(0x0102_0304_0506_0708),
            old_event_time: PackedCalendarTime::from_bits(0x0102_0304),
            flags: u32::MAX,
            new_event_time: PackedCalendarTime::from_bits(0x0506_0708),
            event_type: 2,
            dungeon_id: -1,
            title: text(b"Title"),
            description: text(b"Description"),
            repeat_option: 3,
            maximum_invites: 4,
            time_zone_time: PackedCalendarTime::from_bits(0x1122_3344),
        },
        SmsgCalendarEventUpdatedAlert::encode_body,
        SmsgCalendarEventUpdatedAlert::encoded_body_len,
    );
    check(
        "S055-0445-SC-MODERATOR-STATUS-ALERT",
        &SmsgCalendarEventModeratorStatusAlert {
            invitee: Guid::new(0x0102_0304_0506_0708),
            event_id: CalendarEventId::new(0x1112_1314_1516_1718),
            rank: 0xFE,
            clear_pending_marker: 2,
        },
        SmsgCalendarEventModeratorStatusAlert::encode_body,
        SmsgCalendarEventModeratorStatusAlert::encoded_body_len,
    );
    check(
        "CAL-GET-NUM-PENDING-EMPTY",
        &CmsgCalendarGetNumPending,
        CmsgCalendarGetNumPending::encode_body,
        CmsgCalendarGetNumPending::encoded_body_len,
    );
    check(
        "S055-0448-SC-PENDING-COUNT",
        &SmsgCalendarSendNumPending {
            pending_events: 0x1122_3344,
        },
        SmsgCalendarSendNumPending::encode_body,
        SmsgCalendarSendNumPending::encoded_body_len,
    );
    check(
        "S055-0460-SC-INVITE-NOTES",
        &SmsgCalendarEventInviteNotes {
            invitee: Guid::new(0x0102_0304_0506_0708),
            event_id: CalendarEventId::new(0x1112_1314_1516_1718),
            notes: text(b"Notes"),
            clear_pending_marker: 2,
        },
        SmsgCalendarEventInviteNotes::encode_body,
        SmsgCalendarEventInviteNotes::encoded_body_len,
    );
    check(
        "S055-0461-SC-INVITE-NOTES-ALERT",
        &SmsgCalendarEventInviteNotesAlert {
            event_id: CalendarEventId::new(0x0102_0304_0506_0708),
            notes: text(b"Alert notes"),
        },
        SmsgCalendarEventInviteNotesAlert::encode_body,
        SmsgCalendarEventInviteNotesAlert::encoded_body_len,
    );
    check(
        "S055-0471-SC-LOCKOUT-UPDATED",
        &SmsgCalendarRaidLockoutUpdated {
            event_time: PackedCalendarTime::from_bits(0x1122_3344),
            map_id: 0x89AB_CDEF,
            difficulty: 0xFEDC_BA98,
            old_reset_duration: 0x8765_4321,
            new_reset_duration: 0x8000_0001,
        },
        SmsgCalendarRaidLockoutUpdated::encode_body,
        SmsgCalendarRaidLockoutUpdated::encoded_body_len,
    );
    check(
        "S055-04BA-CS-SIGNUP",
        &CmsgCalendarEventSignup {
            event_id: CalendarEventId::new(0x0102_0304_0506_0708),
            tentative_marker: 2,
        },
        CmsgCalendarEventSignup::encode_body,
        CmsgCalendarEventSignup::encoded_body_len,
    );
    check(
        "S055-04BB-SC-EMPTY",
        &SmsgCalendarClearPendingAction,
        SmsgCalendarClearPendingAction::encode_body,
        SmsgCalendarClearPendingAction::encoded_body_len,
    );
}
