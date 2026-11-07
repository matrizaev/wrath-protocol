//! SPEC-068 manifest witnesses for all admitted SPEC-055 calendar directions.

#![expect(
    clippy::expect_used,
    reason = "manifest, fixture index, and body files are checked-in test data"
)]
#![expect(
    clippy::panic,
    reason = "invalid manifest rows are test-definition failures"
)]

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const FIXTURE_INDEX: &str = include_str!("fixtures/spec_055/README.md");
const HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";

#[derive(Clone, Copy)]
struct Row<'a> {
    width: &'a str,
    opcode: &'a str,
    direction: &'a str,
    payload_type: &'a str,
    variant: &'a str,
    context: &'a str,
    encode_options: &'a str,
    fixture_refs: &'a str,
}

fn rows() -> Vec<Row<'static>> {
    let mut lines = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    assert_eq!(lines.next(), Some(HEADER));
    lines
        .filter_map(|line| {
            let fields: [&str; 10] = line
                .split('\t')
                .collect::<Vec<_>>()
                .try_into()
                .expect("manifest row has ten columns");
            let [
                family,
                width,
                opcode,
                direction,
                payload_type,
                variant,
                owner,
                context,
                encode_options,
                fixture_refs,
            ] = fields;
            (owner == "SPEC-055").then(|| {
                assert_eq!(family, "world");
                Row {
                    width,
                    opcode,
                    direction,
                    payload_type,
                    variant,
                    context,
                    encode_options,
                    fixture_refs,
                }
            })
        })
        .collect()
}

fn opcode(row: Row<'_>) -> u16 {
    u16::from_str_radix(
        row.opcode
            .strip_prefix("0x")
            .expect("opcode has hex prefix"),
        16,
    )
    .expect("opcode fits u16")
}

fn descriptor(opcode: u16, direction: &str) -> (&'static str, &'static str) {
    match (opcode, direction) {
        (0x0429, "C2S") => ("CmsgCalendarGetCalendar", "CalendarGetCalendar"),
        (0x042A, "C2S") => ("CmsgCalendarGetEvent", "CalendarGetEvent"),
        (0x042B, "C2S") => ("CmsgCalendarGuildFilter", "CalendarGuildFilter"),
        (0x042C, "C2S") => ("CmsgCalendarArenaTeam", "CalendarArenaTeam"),
        (0x042D, "C2S") => ("CmsgCalendarAddEvent", "CalendarAddEvent"),
        (0x042E, "C2S") => ("CmsgCalendarUpdateEvent", "CalendarUpdateEvent"),
        (0x042F, "C2S") => ("CmsgCalendarRemoveEvent", "CalendarRemoveEvent"),
        (0x0430, "C2S") => ("CmsgCalendarCopyEvent", "CalendarCopyEvent"),
        (0x0431, "C2S") => ("CmsgCalendarEventInvite", "CalendarEventInvite"),
        (0x0432, "C2S") => ("CmsgCalendarEventRsvp", "CalendarEventRsvp"),
        (0x0433, "C2S") => ("CmsgCalendarEventRemoveInvite", "CalendarEventRemoveInvite"),
        (0x0434, "C2S") => ("CmsgCalendarEventStatus", "CalendarEventStatus"),
        (0x0435, "C2S") => (
            "CmsgCalendarEventModeratorStatus",
            "CalendarEventModeratorStatus",
        ),
        (0x0447, "C2S") => ("CmsgCalendarGetNumPending", "CalendarGetNumPending"),
        (0x04BA, "C2S") => ("CmsgCalendarEventSignup", "CalendarEventSignup"),
        (0x0436, "S2C") => ("SmsgCalendarSendCalendar", "SmsgCalendarSendCalendar"),
        (0x0437, "S2C") => ("SmsgCalendarSendEvent", "SmsgCalendarSendEvent"),
        (0x0438, "S2C") => ("SmsgCalendarFilterGuild", "SmsgCalendarFilterGuild"),
        (0x0439, "S2C") => ("SmsgCalendarArenaTeam", "SmsgCalendarArenaTeam"),
        (0x043A, "S2C") => ("SmsgCalendarEventInvite", "SmsgCalendarEventInvite"),
        (0x043B, "S2C") => (
            "SmsgCalendarEventInviteRemoved",
            "SmsgCalendarEventInviteRemoved",
        ),
        (0x043C, "S2C") => ("SmsgCalendarEventStatus", "SmsgCalendarEventStatus"),
        (0x043D, "S2C") => ("SmsgCalendarCommandResult", "SmsgCalendarCommandResult"),
        (0x043E, "S2C") => (
            "SmsgCalendarRaidLockoutAdded",
            "SmsgCalendarRaidLockoutAdded",
        ),
        (0x043F, "S2C") => (
            "SmsgCalendarRaidLockoutRemoved",
            "SmsgCalendarRaidLockoutRemoved",
        ),
        (0x0440, "S2C") => (
            "SmsgCalendarEventInviteAlert",
            "SmsgCalendarEventInviteAlert",
        ),
        (0x0441, "S2C") => (
            "SmsgCalendarEventInviteRemovedAlert",
            "SmsgCalendarEventInviteRemovedAlert",
        ),
        (0x0442, "S2C") => (
            "SmsgCalendarEventInviteStatusAlert",
            "SmsgCalendarEventInviteStatusAlert",
        ),
        (0x0443, "S2C") => (
            "SmsgCalendarEventRemovedAlert",
            "SmsgCalendarEventRemovedAlert",
        ),
        (0x0444, "S2C") => (
            "SmsgCalendarEventUpdatedAlert",
            "SmsgCalendarEventUpdatedAlert",
        ),
        (0x0445, "S2C") => (
            "SmsgCalendarEventModeratorStatusAlert",
            "SmsgCalendarEventModeratorStatusAlert",
        ),
        (0x0448, "S2C") => ("SmsgCalendarSendNumPending", "SmsgCalendarSendNumPending"),
        (0x0460, "S2C") => (
            "SmsgCalendarEventInviteNotes",
            "SmsgCalendarEventInviteNotes",
        ),
        (0x0461, "S2C") => (
            "SmsgCalendarEventInviteNotesAlert",
            "SmsgCalendarEventInviteNotesAlert",
        ),
        (0x0471, "S2C") => (
            "SmsgCalendarRaidLockoutUpdated",
            "SmsgCalendarRaidLockoutUpdated",
        ),
        (0x04BB, "S2C") => (
            "SmsgCalendarClearPendingAction",
            "SmsgCalendarClearPendingAction",
        ),
        _ => panic!("unknown SPEC-055 opcode/direction {opcode:#06x}/{direction}"),
    }
}

fn client_variant_matches(message: &ClientWorldMessage, opcode: u16) -> bool {
    match opcode {
        0x0429 => matches!(message, ClientWorldMessage::CalendarGetCalendar(_)),
        0x042A => matches!(message, ClientWorldMessage::CalendarGetEvent(_)),
        0x042B => matches!(message, ClientWorldMessage::CalendarGuildFilter(_)),
        0x042C => matches!(message, ClientWorldMessage::CalendarArenaTeam(_)),
        0x042D => matches!(message, ClientWorldMessage::CalendarAddEvent(_)),
        0x042E => matches!(message, ClientWorldMessage::CalendarUpdateEvent(_)),
        0x042F => matches!(message, ClientWorldMessage::CalendarRemoveEvent(_)),
        0x0430 => matches!(message, ClientWorldMessage::CalendarCopyEvent(_)),
        0x0431 => matches!(message, ClientWorldMessage::CalendarEventInvite(_)),
        0x0432 => matches!(message, ClientWorldMessage::CalendarEventRsvp(_)),
        0x0433 => matches!(message, ClientWorldMessage::CalendarEventRemoveInvite(_)),
        0x0434 => matches!(message, ClientWorldMessage::CalendarEventStatus(_)),
        0x0435 => matches!(message, ClientWorldMessage::CalendarEventModeratorStatus(_)),
        0x0447 => matches!(message, ClientWorldMessage::CalendarGetNumPending(_)),
        0x04BA => matches!(message, ClientWorldMessage::CalendarEventSignup(_)),
        _ => false,
    }
}

fn server_variant_matches(payload: &ServerWorldPayload, opcode: u16) -> bool {
    match opcode {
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
    }
}

fn fixture_bytes(id: &str, relative_path: &str) -> Vec<u8> {
    let file_name = Path::new(relative_path)
        .file_name()
        .and_then(|name| name.to_str())
        .expect("fixture path has UTF-8 file name");
    let stable_id = FIXTURE_INDEX
        .lines()
        .filter_map(|line| {
            let first = line.split('|').map(str::trim).nth(1)?;
            let (stable_id, indexed_file) = first.strip_prefix('[')?.split_once("](")?;
            let indexed_file = indexed_file.strip_suffix(')')?;
            (indexed_file == file_name).then_some(stable_id)
        })
        .find(|stable_id| *stable_id == id)
        .expect("manifest ID/path matches calendar dossier");
    assert_eq!(stable_id, id);

    let absolute_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative_path);
    fs::read_to_string(&absolute_path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", absolute_path.display()))
        .split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_spec_055_manifest_direction_routes_a_canonical_owner_fixture() {
    let rows = rows();
    assert_eq!(rows.len(), 36);
    assert_eq!(rows.iter().filter(|row| row.direction == "C2S").count(), 15);
    assert_eq!(rows.iter().filter(|row| row.direction == "S2C").count(), 21);

    let limits = WorldDecodeLimits::new(usize::MAX);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let mut keys = BTreeSet::new();
    let mut fixture_ids = BTreeSet::new();

    for row in rows {
        let opcode = opcode(row);
        assert!(keys.insert((opcode, row.direction)));
        assert_eq!(row.encode_options, "ZlibCompressionLevel::None");
        let (type_name, variant_name) = descriptor(opcode, row.direction);
        assert_eq!(
            row.payload_type,
            format!("wrath_protocol::world::messages::calendar::{type_name}")
        );
        let expected_variant = if row.direction == "C2S" {
            format!("wrath_protocol::world::framing::ClientWorldMessage::{variant_name}")
        } else {
            format!(
                "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::{variant_name}"
            )
        };
        assert_eq!(row.variant, expected_variant);
        let references: Vec<&str> = row.fixture_refs.split(';').collect();
        let [reference] = references.as_slice() else {
            panic!("calendar manifest has one canonical fixture per direction");
        };
        let (fixture_id, path) = reference
            .split_once('@')
            .expect("fixture reference has ID and path");
        assert!(fixture_ids.insert(fixture_id));
        let body = fixture_bytes(fixture_id, path);

        match row.direction {
            "C2S" => {
                assert_eq!(row.width, "32");
                assert_eq!(row.context, "none");
                let decoded =
                    decode_client_body(ClientOpcode::new(u32::from(opcode)), &body, &limits)
                        .expect("manifest C2S calendar body decodes");
                assert_eq!(decoded.opcode().value(), u32::from(opcode));
                assert!(client_variant_matches(&decoded, opcode));
                assert_eq!(
                    decoded
                        .encode_body(ZlibCompressionLevel::None)
                        .expect("manifest C2S calendar body encodes"),
                    body
                );
            }
            "S2C" => {
                assert_eq!(row.width, "16");
                assert_eq!(row.context, "empty");
                let decoded =
                    decode_server_body(ServerOpcode::new(opcode), &body, &limits, &context)
                        .expect("manifest S2C calendar body decodes");
                let ServerWorldMessage::Payload(payload) = &decoded else {
                    panic!("ordinary calendar route became compound payload");
                };
                assert_eq!(decoded.opcode().value(), opcode);
                assert!(server_variant_matches(payload, opcode));
                assert_eq!(
                    decoded
                        .encode_body(ZlibCompressionLevel::None)
                        .expect("manifest S2C calendar body encodes"),
                    body
                );
            }
            direction => panic!("invalid SPEC-055 direction {direction}"),
        }
    }

    assert_eq!(keys.len(), 36);
    assert_eq!(fixture_ids.len(), 36);
}
