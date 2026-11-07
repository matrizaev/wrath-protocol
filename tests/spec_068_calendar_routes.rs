//! SPEC-068 typed dispatch coverage for admitted SPEC-055 calendar bodies.

use proptest::prelude::*;
use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::{
    ServerDecodeContext, ServerWorldPayload, SmsgMultiplePackets, WorldDecodeLimits,
};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::messages::liveness::SmsgLogoutComplete;
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

#[expect(
    clippy::expect_used,
    reason = "checked-in owner fixture text contains valid hexadecimal octets"
)]
fn parse_fixture(hex: &str) -> Vec<u8> {
    hex.split_ascii_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "single table-driven test covers every client direction and conditional fixture"
)]
fn admitted_client_calendar_directions_route_owner_fixtures() {
    let cases = [
        (
            0x0429,
            include_str!("fixtures/spec_055/S055-0429-CS-EMPTY.hex"),
            include_str!("fixtures/spec_055/S055-0429-CS-EMPTY.hex"),
        ),
        (
            0x042A,
            include_str!("fixtures/spec_055/S055-042A-CS-EVENT-ID.hex"),
            include_str!("fixtures/spec_055/S055-042A-CS-EVENT-ID.hex"),
        ),
        (
            0x042B,
            include_str!("fixtures/spec_055/S055-042B-CS-GUILD-FILTER.hex"),
            include_str!("fixtures/spec_055/S055-042B-CS-GUILD-FILTER.hex"),
        ),
        (
            0x042C,
            include_str!("fixtures/spec_055/S055-042C-CS-ARENA-TEAM.hex"),
            include_str!("fixtures/spec_055/S055-042C-CS-ARENA-TEAM.hex"),
        ),
        (
            0x042D,
            include_str!("fixtures/spec_055/S055-042D-CS-ADD-EVENT-INVITES.hex"),
            include_str!("fixtures/spec_055/S055-042D-CS-ADD-EVENT-INVITES.hex"),
        ),
        (
            0x042D,
            include_str!("fixtures/spec_055/S055-042D-CS-ADD-EVENT-OMITTED-INVITES.hex"),
            include_str!("fixtures/spec_055/S055-042D-CS-ADD-EVENT-OMITTED-INVITES.hex"),
        ),
        (
            0x042E,
            include_str!("fixtures/spec_055/S055-042E-CS-UPDATE-EVENT.hex"),
            include_str!("fixtures/spec_055/S055-042E-CS-UPDATE-EVENT.hex"),
        ),
        (
            0x042F,
            include_str!("fixtures/spec_055/S055-042F-CS-REMOVE-EVENT.hex"),
            include_str!("fixtures/spec_055/S055-042F-CS-REMOVE-EVENT.hex"),
        ),
        (
            0x0430,
            include_str!("fixtures/spec_055/S055-0430-CS-COPY-EVENT.hex"),
            include_str!("fixtures/spec_055/S055-0430-CS-COPY-EVENT.hex"),
        ),
        (
            0x0431,
            include_str!("fixtures/spec_055/S055-0431-CS-EVENT-INVITE.hex"),
            include_str!("fixtures/spec_055/S055-0431-CS-EVENT-INVITE.hex"),
        ),
        (
            0x0432,
            include_str!("fixtures/spec_055/S055-0432-CS-EVENT-RSVP.hex"),
            include_str!("fixtures/spec_055/S055-0432-CS-EVENT-RSVP.hex"),
        ),
        (
            0x0433,
            include_str!("fixtures/spec_055/S055-0433-CS-REMOVE-INVITE.hex"),
            include_str!("fixtures/spec_055/S055-0433-CS-REMOVE-INVITE.hex"),
        ),
        (
            0x0433,
            include_str!("fixtures/spec_055/S055-0433-CS-REMOVE-INVITE-SELECTED-ZERO.hex"),
            include_str!("fixtures/spec_055/S055-0433-CS-REMOVE-INVITE-CANONICAL.hex"),
        ),
        (
            0x0433,
            include_str!("fixtures/spec_055/S055-0433-CS-REMOVE-INVITE-CANONICAL.hex"),
            include_str!("fixtures/spec_055/S055-0433-CS-REMOVE-INVITE-CANONICAL.hex"),
        ),
        (
            0x0434,
            include_str!("fixtures/spec_055/S055-0434-CS-EVENT-STATUS.hex"),
            include_str!("fixtures/spec_055/S055-0434-CS-EVENT-STATUS.hex"),
        ),
        (
            0x0435,
            include_str!("fixtures/spec_055/S055-0435-CS-MODERATOR-STATUS.hex"),
            include_str!("fixtures/spec_055/S055-0435-CS-MODERATOR-STATUS.hex"),
        ),
        (
            0x0447,
            include_str!("fixtures/spec_055/calendar-get-num-pending-empty.hex"),
            include_str!("fixtures/spec_055/calendar-get-num-pending-empty.hex"),
        ),
        (
            0x04BA,
            include_str!("fixtures/spec_055/S055-04BA-CS-SIGNUP.hex"),
            include_str!("fixtures/spec_055/S055-04BA-CS-SIGNUP.hex"),
        ),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);

    for (raw_opcode, input_hex, expected_hex) in cases {
        let input = parse_fixture(input_hex);
        let expected = parse_fixture(expected_hex);
        let opcode = ClientOpcode::new(raw_opcode);
        let decoded = decode_client_body(opcode, &input, &limits)
            .expect("calendar client body routes through canonical owner codec");
        assert_eq!(decoded.opcode(), opcode, "client opcode {raw_opcode:#06x}");
        let has_expected_variant = match raw_opcode {
            0x0429 => matches!(&decoded, ClientWorldMessage::CalendarGetCalendar(_)),
            0x042A => matches!(&decoded, ClientWorldMessage::CalendarGetEvent(_)),
            0x042B => matches!(&decoded, ClientWorldMessage::CalendarGuildFilter(_)),
            0x042C => matches!(&decoded, ClientWorldMessage::CalendarArenaTeam(_)),
            0x042D => matches!(&decoded, ClientWorldMessage::CalendarAddEvent(_)),
            0x042E => matches!(&decoded, ClientWorldMessage::CalendarUpdateEvent(_)),
            0x042F => matches!(&decoded, ClientWorldMessage::CalendarRemoveEvent(_)),
            0x0430 => matches!(&decoded, ClientWorldMessage::CalendarCopyEvent(_)),
            0x0431 => matches!(&decoded, ClientWorldMessage::CalendarEventInvite(_)),
            0x0432 => matches!(&decoded, ClientWorldMessage::CalendarEventRsvp(_)),
            0x0433 => matches!(&decoded, ClientWorldMessage::CalendarEventRemoveInvite(_)),
            0x0434 => matches!(&decoded, ClientWorldMessage::CalendarEventStatus(_)),
            0x0435 => matches!(
                &decoded,
                ClientWorldMessage::CalendarEventModeratorStatus(_)
            ),
            0x0447 => matches!(&decoded, ClientWorldMessage::CalendarGetNumPending(_)),
            0x04BA => matches!(&decoded, ClientWorldMessage::CalendarEventSignup(_)),
            _ => false,
        };
        assert!(
            has_expected_variant,
            "wrong client variant for {raw_opcode:#06x}"
        );
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("calendar client body encodes"),
            expected,
            "calendar client opcode {raw_opcode:#06x} canonical bytes"
        );
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "single table-driven test covers every server direction, branch, and sibling boundary"
)]
fn admitted_server_calendar_directions_preserve_compound_siblings() {
    let cases = [
        (
            0x0436,
            include_str!("fixtures/spec_055/S055-0436-SC-CALENDAR-MULTI.hex"),
        ),
        (
            0x0436,
            include_str!("fixtures/spec_055/S055-0436-SC-CALENDAR-EMPTY.hex"),
        ),
        (
            0x0437,
            include_str!("fixtures/spec_055/S055-0437-SC-EVENT-ONE-INVITE.hex"),
        ),
        (
            0x0438,
            include_str!("fixtures/spec_055/S055-0438-SC-FILTER-GUILD-TWO.hex"),
        ),
        (
            0x0438,
            include_str!("fixtures/spec_055/S055-0438-SC-FILTER-GUILD-EMPTY.hex"),
        ),
        (
            0x0439,
            include_str!("fixtures/spec_055/S055-0439-SC-ARENA-TEAM-TWO.hex"),
        ),
        (
            0x043A,
            include_str!("fixtures/spec_055/S055-043A-SC-INVITE-NO-TIME.hex"),
        ),
        (
            0x043A,
            include_str!("fixtures/spec_055/S055-043A-SC-INVITE-WITH-TIME.hex"),
        ),
        (
            0x043B,
            include_str!("fixtures/spec_055/S055-043B-SC-INVITE-REMOVED.hex"),
        ),
        (
            0x043C,
            include_str!("fixtures/spec_055/S055-043C-SC-INVITE-STATUS.hex"),
        ),
        (
            0x043D,
            include_str!("fixtures/spec_055/S055-043D-SC-COMMAND-RESULT.hex"),
        ),
        (
            0x043E,
            include_str!("fixtures/spec_055/S055-043E-SC-LOCKOUT-ADDED.hex"),
        ),
        (
            0x043F,
            include_str!("fixtures/spec_055/S055-043F-SC-LOCKOUT-REMOVED-NEGATIVE-MAP.hex"),
        ),
        (
            0x043F,
            include_str!("fixtures/spec_055/S055-043F-SC-LOCKOUT-REMOVED-LOCKOUT.hex"),
        ),
        (
            0x043F,
            include_str!("fixtures/spec_055/S055-043F-SC-LOCKOUT-REMOVED-ZERO-MAP.hex"),
        ),
        (
            0x0440,
            include_str!("fixtures/spec_055/S055-0440-SC-INVITE-ALERT.hex"),
        ),
        (
            0x0440,
            include_str!("fixtures/spec_055/S055-0440-SC-INVITE-ALERT-HIGH-EVENT-TYPE.hex"),
        ),
        (
            0x0441,
            include_str!("fixtures/spec_055/S055-0441-SC-INVITE-REMOVED-ALERT.hex"),
        ),
        (
            0x0442,
            include_str!("fixtures/spec_055/calendar-event-invite-status-alert.hex"),
        ),
        (
            0x0443,
            include_str!("fixtures/spec_055/S055-0443-SC-EVENT-REMOVED-ALERT.hex"),
        ),
        (
            0x0444,
            include_str!("fixtures/spec_055/S055-0444-SC-EVENT-UPDATED-ALERT.hex"),
        ),
        (
            0x0445,
            include_str!("fixtures/spec_055/S055-0445-SC-MODERATOR-STATUS-ALERT.hex"),
        ),
        (
            0x0448,
            include_str!("fixtures/spec_055/S055-0448-SC-PENDING-COUNT.hex"),
        ),
        (
            0x0460,
            include_str!("fixtures/spec_055/S055-0460-SC-INVITE-NOTES.hex"),
        ),
        (
            0x0461,
            include_str!("fixtures/spec_055/S055-0461-SC-INVITE-NOTES-ALERT.hex"),
        ),
        (
            0x0471,
            include_str!("fixtures/spec_055/S055-0471-SC-LOCKOUT-UPDATED.hex"),
        ),
        (
            0x04BB,
            include_str!("fixtures/spec_055/S055-04BB-SC-EMPTY.hex"),
        ),
    ];
    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };

    for (raw_opcode, body_hex) in cases {
        let body = parse_fixture(body_hex);
        let opcode = ServerOpcode::new(raw_opcode);
        let decoded = decode_server_body(opcode, &body, &limits, &context)
            .expect("calendar server body routes through canonical owner codec");
        assert_eq!(decoded.opcode(), opcode, "server opcode {raw_opcode:#06x}");
        let ServerWorldMessage::Payload(payload) = &decoded else {
            panic!("calendar body decodes as typed server payload");
        };
        assert_eq!(payload.opcode(), opcode, "typed calendar payload opcode");
        let has_expected_variant = match raw_opcode {
            0x0436 => matches!(payload, ServerWorldPayload::SmsgCalendarSendCalendar(_)),
            0x0437 => matches!(payload, ServerWorldPayload::SmsgCalendarSendEvent(_)),
            0x0438 => matches!(payload, ServerWorldPayload::SmsgCalendarFilterGuild(_)),
            0x0439 => matches!(payload, ServerWorldPayload::SmsgCalendarArenaTeam(_)),
            0x043A => matches!(payload, ServerWorldPayload::SmsgCalendarEventInvite(_)),
            0x043B => matches!(
                payload,
                ServerWorldPayload::SmsgCalendarEventInviteRemoved(_)
            ),
            0x043C => matches!(payload, ServerWorldPayload::SmsgCalendarEventStatus(_)),
            0x043D => matches!(payload, ServerWorldPayload::SmsgCalendarCommandResult(_)),
            0x043E => matches!(payload, ServerWorldPayload::SmsgCalendarRaidLockoutAdded(_)),
            0x043F => matches!(
                payload,
                ServerWorldPayload::SmsgCalendarRaidLockoutRemoved(_)
            ),
            0x0440 => matches!(payload, ServerWorldPayload::SmsgCalendarEventInviteAlert(_)),
            0x0441 => matches!(
                payload,
                ServerWorldPayload::SmsgCalendarEventInviteRemovedAlert(_)
            ),
            0x0442 => matches!(
                payload,
                ServerWorldPayload::SmsgCalendarEventInviteStatusAlert(_)
            ),
            0x0443 => matches!(
                payload,
                ServerWorldPayload::SmsgCalendarEventRemovedAlert(_)
            ),
            0x0444 => matches!(
                payload,
                ServerWorldPayload::SmsgCalendarEventUpdatedAlert(_)
            ),
            0x0445 => matches!(
                payload,
                ServerWorldPayload::SmsgCalendarEventModeratorStatusAlert(_)
            ),
            0x0448 => matches!(payload, ServerWorldPayload::SmsgCalendarSendNumPending(_)),
            0x0460 => matches!(payload, ServerWorldPayload::SmsgCalendarEventInviteNotes(_)),
            0x0461 => matches!(
                payload,
                ServerWorldPayload::SmsgCalendarEventInviteNotesAlert(_)
            ),
            0x0471 => matches!(
                payload,
                ServerWorldPayload::SmsgCalendarRaidLockoutUpdated(_)
            ),
            0x04BB => matches!(
                payload,
                ServerWorldPayload::SmsgCalendarClearPendingAction(_)
            ),
            _ => false,
        };
        assert!(
            has_expected_variant,
            "wrong server variant for {raw_opcode:#06x}"
        );
        assert_eq!(
            decoded
                .encode_body(ZlibCompressionLevel::None)
                .expect("calendar server body encodes"),
            body,
            "calendar server opcode {raw_opcode:#06x} fixture bytes"
        );

        let mut compound_body = Vec::with_capacity(body.len().saturating_add(4));
        compound_body.extend_from_slice(&raw_opcode.to_le_bytes());
        compound_body.extend_from_slice(&body);
        compound_body.extend_from_slice(&SmsgLogoutComplete::OPCODE.to_le_bytes());
        let compound = SmsgMultiplePackets::decode_body(&compound_body)
            .expect("calendar body parser stops before logout sibling");
        let sequence = compound.sequence(0).expect("compound root sequence exists");
        assert_eq!(
            sequence.len(),
            2,
            "calendar sibling count for {raw_opcode:#06x}"
        );
        assert!(matches!(
            sequence.get(1),
            Some(ServerWorldPayload::SmsgLogoutComplete(_))
        ));
    }
}

proptest! {
    #[test]
    fn arbitrary_calendar_dispatch_bodies_never_panic(body in proptest::collection::vec(any::<u8>(), 0..512)) {
        let limits = WorldDecodeLimits::new(usize::MAX);
        for opcode in [0x0429, 0x042A, 0x042B, 0x042C, 0x042D, 0x042E, 0x042F, 0x0430, 0x0431, 0x0432, 0x0433, 0x0434, 0x0435, 0x0447, 0x04BA] {
            let _result = decode_client_body(ClientOpcode::new(opcode), &body, &limits);
        }
        let context = ServerDecodeContext {
            expected_addon_counts: &[],
            kick_reason_contexts: &[],
        };
        for opcode in [0x0436, 0x0437, 0x0438, 0x0439, 0x043A, 0x043B, 0x043C, 0x043D, 0x043E, 0x043F, 0x0440, 0x0441, 0x0442, 0x0443, 0x0444, 0x0445, 0x0448, 0x0460, 0x0461, 0x0471, 0x04BB] {
            let _result = decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context);
        }
    }
}
