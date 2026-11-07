//! Partial SPEC-068 manifest witnesses for complete SPEC-052/SPEC-054 route slices.

#![expect(
    clippy::expect_used,
    reason = "manifest and referenced fixtures are checked-in test data"
)]
#![expect(
    clippy::panic,
    reason = "invalid manifest rows are test-definition failures"
)]

use std::collections::{BTreeMap, BTreeSet};

use wrath_protocol::compression::ZlibCompressionLevel;
use wrath_protocol::world::envelope::server_payload::ServerWorldPayload;
use wrath_protocol::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use wrath_protocol::world::framing::{
    ClientWorldMessage, ServerWorldMessage, decode_client_body, decode_server_body,
};
use wrath_protocol::world::opcode::{ClientOpcode, ServerOpcode};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const ARENA_FIXTURES: &str = include_str!("fixtures/spec_052/bodies.hex");
const MANIFEST_HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";

#[derive(Clone, Copy)]
struct Row<'a> {
    protocol_family: &'a str,
    opcode_wire_width: &'a str,
    opcode_value: &'a str,
    direction: &'a str,
    public_payload_type: &'a str,
    dispatch_variant: &'a str,
    owner_spec: &'a str,
    decode_context: &'a str,
    encode_options: &'a str,
    fixture_refs: &'a str,
}

fn rows() -> Vec<Row<'static>> {
    let mut lines = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    assert_eq!(lines.next(), Some(MANIFEST_HEADER));
    lines
        .map(|line| {
            let fields: [&str; 10] = line
                .split('\t')
                .collect::<Vec<_>>()
                .try_into()
                .expect("manifest row has ten columns");
            let [
                protocol_family,
                opcode_wire_width,
                opcode_value,
                direction,
                public_payload_type,
                dispatch_variant,
                owner_spec,
                decode_context,
                encode_options,
                fixture_refs,
            ] = fields;
            Row {
                protocol_family,
                opcode_wire_width,
                opcode_value,
                direction,
                public_payload_type,
                dispatch_variant,
                owner_spec,
                decode_context,
                encode_options,
                fixture_refs,
            }
        })
        .collect()
}

fn opcode(row: Row<'_>) -> u16 {
    let value = row
        .opcode_value
        .strip_prefix("0x")
        .expect("manifest opcode uses `0x` prefix");
    u16::from_str_radix(value, 16).expect("manifest opcode is hexadecimal u16")
}

fn client_descriptor(opcode: u16) -> (&'static str, &'static str) {
    match opcode {
        0x034B => (
            "wrath_protocol::world::messages::arena::CmsgArenaTeamQuery",
            "wrath_protocol::world::framing::ClientWorldMessage::ArenaTeamQuery",
        ),
        0x034D => (
            "wrath_protocol::world::messages::arena::CmsgArenaTeamRoster",
            "wrath_protocol::world::framing::ClientWorldMessage::ArenaTeamRoster",
        ),
        0x034F => (
            "wrath_protocol::world::messages::arena::CmsgArenaTeamInvite",
            "wrath_protocol::world::framing::ClientWorldMessage::ArenaTeamInvite",
        ),
        0x0351 => (
            "wrath_protocol::world::messages::arena::CmsgArenaTeamAccept",
            "wrath_protocol::world::framing::ClientWorldMessage::ArenaTeamAccept",
        ),
        0x0352 => (
            "wrath_protocol::world::messages::arena::CmsgArenaTeamDecline",
            "wrath_protocol::world::framing::ClientWorldMessage::ArenaTeamDecline",
        ),
        0x0353 => (
            "wrath_protocol::world::messages::arena::CmsgArenaTeamLeave",
            "wrath_protocol::world::framing::ClientWorldMessage::ArenaTeamLeave",
        ),
        0x0354 => (
            "wrath_protocol::world::messages::arena::CmsgArenaTeamRemove",
            "wrath_protocol::world::framing::ClientWorldMessage::ArenaTeamRemove",
        ),
        0x0355 => (
            "wrath_protocol::world::messages::arena::CmsgArenaTeamDisband",
            "wrath_protocol::world::framing::ClientWorldMessage::ArenaTeamDisband",
        ),
        0x0356 => (
            "wrath_protocol::world::messages::arena::CmsgArenaTeamLeader",
            "wrath_protocol::world::framing::ClientWorldMessage::ArenaTeamLeader",
        ),
        0x0377 => (
            "wrath_protocol::world::messages::arena::CmsgInspectArenaTeamsClient",
            "wrath_protocol::world::framing::ClientWorldMessage::InspectArenaTeamsClient",
        ),
        0x03B5 => (
            "wrath_protocol::world::messages::arena::CmsgCommentatorEnable",
            "wrath_protocol::world::framing::ClientWorldMessage::CommentatorEnable",
        ),
        0x03B7 => (
            "wrath_protocol::world::messages::arena::CmsgCommentatorGetMapInfo",
            "wrath_protocol::world::framing::ClientWorldMessage::CommentatorGetMapInfo",
        ),
        0x03B9 => (
            "wrath_protocol::world::messages::arena::CmsgCommentatorGetPlayerInfo",
            "wrath_protocol::world::framing::ClientWorldMessage::CommentatorGetPlayerInfo",
        ),
        0x03BC => (
            "wrath_protocol::world::messages::arena::CmsgCommentatorEnterInstance",
            "wrath_protocol::world::framing::ClientWorldMessage::CommentatorEnterInstance",
        ),
        0x03BD => (
            "wrath_protocol::world::messages::arena::CmsgCommentatorExitInstance",
            "wrath_protocol::world::framing::ClientWorldMessage::CommentatorExitInstance",
        ),
        0x03BE => (
            "wrath_protocol::world::messages::arena::CmsgCommentatorInstanceCommand",
            "wrath_protocol::world::framing::ClientWorldMessage::CommentatorInstanceCommand",
        ),
        0x051B => (
            "wrath_protocol::world::messages::arena::CmsgCommentatorSkirmishQueueCommand",
            "wrath_protocol::world::framing::ClientWorldMessage::CommentatorSkirmishQueueCommand",
        ),
        0x046B => (
            "wrath_protocol::world::messages::achievement::CmsgQueryInspectAchievements",
            "wrath_protocol::world::framing::ClientWorldMessage::QueryInspectAchievements",
        ),
        _ => panic!("opcode is not in partial client manifest slices: {opcode:#06X}"),
    }
}

fn client_variant_matches(message: &ClientWorldMessage, opcode: u16) -> bool {
    match opcode {
        0x034B => matches!(message, ClientWorldMessage::ArenaTeamQuery(_)),
        0x034D => matches!(message, ClientWorldMessage::ArenaTeamRoster(_)),
        0x034F => matches!(message, ClientWorldMessage::ArenaTeamInvite(_)),
        0x0351 => matches!(message, ClientWorldMessage::ArenaTeamAccept(_)),
        0x0352 => matches!(message, ClientWorldMessage::ArenaTeamDecline(_)),
        0x0353 => matches!(message, ClientWorldMessage::ArenaTeamLeave(_)),
        0x0354 => matches!(message, ClientWorldMessage::ArenaTeamRemove(_)),
        0x0355 => matches!(message, ClientWorldMessage::ArenaTeamDisband(_)),
        0x0356 => matches!(message, ClientWorldMessage::ArenaTeamLeader(_)),
        0x0377 => matches!(message, ClientWorldMessage::InspectArenaTeamsClient(_)),
        0x03B5 => matches!(message, ClientWorldMessage::CommentatorEnable(_)),
        0x03B7 => matches!(message, ClientWorldMessage::CommentatorGetMapInfo(_)),
        0x03B9 => matches!(message, ClientWorldMessage::CommentatorGetPlayerInfo(_)),
        0x03BC => matches!(message, ClientWorldMessage::CommentatorEnterInstance(_)),
        0x03BD => matches!(message, ClientWorldMessage::CommentatorExitInstance(_)),
        0x03BE => matches!(message, ClientWorldMessage::CommentatorInstanceCommand(_)),
        0x051B => matches!(
            message,
            ClientWorldMessage::CommentatorSkirmishQueueCommand(_)
        ),
        0x046B => matches!(message, ClientWorldMessage::QueryInspectAchievements(_)),
        _ => false,
    }
}

fn server_descriptor(opcode: u16) -> (&'static str, &'static str) {
    match opcode {
        0x0349 => (
            "wrath_protocol::world::messages::arena::SmsgArenaTeamCommandResult",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgArenaTeamCommandResult",
        ),
        0x034C => (
            "wrath_protocol::world::messages::arena::SmsgArenaTeamQueryResponse",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgArenaTeamQueryResponse",
        ),
        0x034E => (
            "wrath_protocol::world::messages::arena::SmsgArenaTeamRoster",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgArenaTeamRoster",
        ),
        0x0350 => (
            "wrath_protocol::world::messages::arena::SmsgArenaTeamInvite",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgArenaTeamInvite",
        ),
        0x0357 => (
            "wrath_protocol::world::messages::arena::SmsgArenaTeamEvent",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgArenaTeamEvent",
        ),
        0x035B => (
            "wrath_protocol::world::messages::arena::SmsgArenaTeamStats",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgArenaTeamStats",
        ),
        0x0376 => (
            "wrath_protocol::world::messages::arena::SmsgArenaError",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgArenaError",
        ),
        0x0377 => (
            "wrath_protocol::world::messages::arena::SmsgInspectArenaTeamsServer",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgInspectArenaTeamsServer",
        ),
        0x03B6 => (
            "wrath_protocol::world::messages::arena::SmsgCommentatorStateChanged",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgCommentatorStateChanged",
        ),
        0x03B8 => (
            "wrath_protocol::world::messages::arena::SmsgCommentatorMapInfo",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgCommentatorMapInfo",
        ),
        0x03BB => (
            "wrath_protocol::world::messages::arena::SmsgCommentatorPlayerInfo",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgCommentatorPlayerInfo",
        ),
        0x04C7 => (
            "wrath_protocol::world::messages::arena::SmsgArenaUnitDestroyed",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgArenaUnitDestroyed",
        ),
        0x04C8 => (
            "wrath_protocol::world::messages::arena::SmsgArenaTeamChangeFailedQueued",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgArenaTeamChangeFailedQueued",
        ),
        0x051C => (
            "wrath_protocol::world::messages::arena::SmsgCommentatorSkirmishQueueResult1",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgCommentatorSkirmishQueueResult1",
        ),
        0x051D => (
            "wrath_protocol::world::messages::arena::SmsgCommentatorSkirmishQueueResult2",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgCommentatorSkirmishQueueResult2",
        ),
        0x0468 => (
            "wrath_protocol::world::messages::achievement::SmsgAchievementEarned",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgAchievementEarned",
        ),
        0x046A => (
            "wrath_protocol::world::messages::achievement::SmsgCriteriaUpdate",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgCriteriaUpdate",
        ),
        0x046C => (
            "wrath_protocol::world::messages::achievement::SmsgRespondInspectAchievements",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgRespondInspectAchievements",
        ),
        0x047D => (
            "wrath_protocol::world::messages::achievement::SmsgAllAchievementData",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgAllAchievementData",
        ),
        0x0498 => (
            "wrath_protocol::world::messages::achievement::SmsgServerFirstAchievement",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgServerFirstAchievement",
        ),
        0x049E => (
            "wrath_protocol::world::messages::achievement::SmsgCriteriaDeleted",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgCriteriaDeleted",
        ),
        0x049F => (
            "wrath_protocol::world::messages::achievement::SmsgAchievementDeleted",
            "wrath_protocol::world::envelope::server_payload::ServerWorldPayload::SmsgAchievementDeleted",
        ),
        _ => panic!("opcode is not in partial server manifest slices: {opcode:#06X}"),
    }
}

fn server_variant_matches(payload: &ServerWorldPayload, opcode: u16) -> bool {
    match opcode {
        0x0349 => matches!(payload, ServerWorldPayload::SmsgArenaTeamCommandResult(_)),
        0x034C => matches!(payload, ServerWorldPayload::SmsgArenaTeamQueryResponse(_)),
        0x034E => matches!(payload, ServerWorldPayload::SmsgArenaTeamRoster(_)),
        0x0350 => matches!(payload, ServerWorldPayload::SmsgArenaTeamInvite(_)),
        0x0357 => matches!(payload, ServerWorldPayload::SmsgArenaTeamEvent(_)),
        0x035B => matches!(payload, ServerWorldPayload::SmsgArenaTeamStats(_)),
        0x0376 => matches!(payload, ServerWorldPayload::SmsgArenaError(_)),
        0x0377 => matches!(payload, ServerWorldPayload::SmsgInspectArenaTeamsServer(_)),
        0x03B6 => matches!(payload, ServerWorldPayload::SmsgCommentatorStateChanged(_)),
        0x03B8 => matches!(payload, ServerWorldPayload::SmsgCommentatorMapInfo(_)),
        0x03BB => matches!(payload, ServerWorldPayload::SmsgCommentatorPlayerInfo(_)),
        0x04C7 => matches!(payload, ServerWorldPayload::SmsgArenaUnitDestroyed(_)),
        0x04C8 => matches!(
            payload,
            ServerWorldPayload::SmsgArenaTeamChangeFailedQueued(_)
        ),
        0x051C => matches!(
            payload,
            ServerWorldPayload::SmsgCommentatorSkirmishQueueResult1(_)
        ),
        0x051D => matches!(
            payload,
            ServerWorldPayload::SmsgCommentatorSkirmishQueueResult2(_)
        ),
        0x0468 => matches!(payload, ServerWorldPayload::SmsgAchievementEarned(_)),
        0x046A => matches!(payload, ServerWorldPayload::SmsgCriteriaUpdate(_)),
        0x046C => matches!(
            payload,
            ServerWorldPayload::SmsgRespondInspectAchievements(_)
        ),
        0x047D => matches!(payload, ServerWorldPayload::SmsgAllAchievementData(_)),
        0x0498 => matches!(payload, ServerWorldPayload::SmsgServerFirstAchievement(_)),
        0x049E => matches!(payload, ServerWorldPayload::SmsgCriteriaDeleted(_)),
        0x049F => matches!(payload, ServerWorldPayload::SmsgAchievementDeleted(_)),
        _ => false,
    }
}

fn fixture_bytes(fixture_id: &str, path: &str) -> Vec<u8> {
    if path == "tests/fixtures/spec_052/bodies.hex" {
        let base_id = fixture_id
            .strip_suffix("-READ")
            .or_else(|| fixture_id.strip_suffix("-WRITE"))
            .expect("SPEC-052 operation fixture ID ends in READ or WRITE");
        let stored_id = format!("{base_id}-READ");
        let line = ARENA_FIXTURES
            .lines()
            .find(|line| line.split_once('|').is_some_and(|(id, _)| id == stored_id))
            .expect("manifest fixture ID resolves to stored body row");
        let (_, text) = line
            .split_once(':')
            .expect("stored fixture row separates alias from hex bytes");
        let text = text.trim();
        assert_eq!(text.len() % 2, 0, "fixture hex has complete octets");
        let (octets, remainder) = text.as_bytes().as_chunks::<2>();
        assert!(remainder.is_empty(), "fixture hex has complete octets");
        return octets
            .iter()
            .map(|octet| {
                let text = std::str::from_utf8(octet).expect("fixture hex is ASCII");
                u8::from_str_radix(text, 16).expect("fixture has hexadecimal octets")
            })
            .collect();
    }

    let (expected_path, text) = match fixture_id {
        "S054-0468-SC-EARNED-RAW" => (
            "tests/fixtures/spec_054/S054-0468-SC-EARNED-RAW.hex",
            include_str!("fixtures/spec_054/S054-0468-SC-EARNED-RAW.hex"),
        ),
        "S054-046A-SC-CRITERIA-RAW" => (
            "tests/fixtures/spec_054/S054-046A-SC-CRITERIA-RAW.hex",
            include_str!("fixtures/spec_054/S054-046A-SC-CRITERIA-RAW.hex"),
        ),
        "S054-046B-CS-QUERY-INSPECT" => (
            "tests/fixtures/spec_054/S054-046B-CS-QUERY-INSPECT.hex",
            include_str!("fixtures/spec_054/S054-046B-CS-QUERY-INSPECT.hex"),
        ),
        "S054-046C-SC-INSPECT-ONE-RAW" => (
            "tests/fixtures/spec_054/S054-046C-SC-INSPECT-ONE-RAW.hex",
            include_str!("fixtures/spec_054/S054-046C-SC-INSPECT-ONE-RAW.hex"),
        ),
        "S054-047D-SC-ALL-EMPTY" => (
            "tests/fixtures/spec_054/S054-047D-SC-ALL-EMPTY.hex",
            include_str!("fixtures/spec_054/S054-047D-SC-ALL-EMPTY.hex"),
        ),
        "S054-047D-SC-ALL-ONE-ZERO-COUNTER" => (
            "tests/fixtures/spec_054/S054-047D-SC-ALL-ONE-ZERO-COUNTER.hex",
            include_str!("fixtures/spec_054/S054-047D-SC-ALL-ONE-ZERO-COUNTER.hex"),
        ),
        "S054-047D-SC-ALL-MULTIPLE-RAW" => (
            "tests/fixtures/spec_054/S054-047D-SC-ALL-MULTIPLE-RAW.hex",
            include_str!("fixtures/spec_054/S054-047D-SC-ALL-MULTIPLE-RAW.hex"),
        ),
        "S054-0498-SC-SERVER-FIRST-LINK-ZERO" => (
            "tests/fixtures/spec_054/S054-0498-SC-SERVER-FIRST-LINK-ZERO.hex",
            include_str!("fixtures/spec_054/S054-0498-SC-SERVER-FIRST-LINK-ZERO.hex"),
        ),
        "S054-0498-SC-SERVER-FIRST-LINK-ONE" => (
            "tests/fixtures/spec_054/S054-0498-SC-SERVER-FIRST-LINK-ONE.hex",
            include_str!("fixtures/spec_054/S054-0498-SC-SERVER-FIRST-LINK-ONE.hex"),
        ),
        "S054-0498-SC-SERVER-FIRST-U32-LINK" => (
            "tests/fixtures/spec_054/S054-0498-SC-SERVER-FIRST-U32-LINK.hex",
            include_str!("fixtures/spec_054/S054-0498-SC-SERVER-FIRST-U32-LINK.hex"),
        ),
        "S054-0498-SC-SERVER-FIRST-MAXIMUM-NAME" => (
            "tests/fixtures/spec_054/S054-0498-SC-SERVER-FIRST-MAXIMUM-NAME.hex",
            include_str!("fixtures/spec_054/S054-0498-SC-SERVER-FIRST-MAXIMUM-NAME.hex"),
        ),
        "S054-049E-SC-CRITERIA-DELETED-RAW" => (
            "tests/fixtures/spec_054/S054-049E-SC-CRITERIA-DELETED-RAW.hex",
            include_str!("fixtures/spec_054/S054-049E-SC-CRITERIA-DELETED-RAW.hex"),
        ),
        "S054-049F-SC-ACHIEVEMENT-DELETED-RAW" => (
            "tests/fixtures/spec_054/S054-049F-SC-ACHIEVEMENT-DELETED-RAW.hex",
            include_str!("fixtures/spec_054/S054-049F-SC-ACHIEVEMENT-DELETED-RAW.hex"),
        ),
        _ => panic!("unsupported fixture reference in partial manifest: {fixture_id}"),
    };
    assert_eq!(path, expected_path, "fixture ID/path pair is canonical");
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture has hexadecimal octets"))
        .collect()
}

fn fixture_pairs(row: Row<'_>) -> BTreeMap<&str, (&str, &str)> {
    let mut reads = BTreeMap::new();
    let mut writes = BTreeMap::new();
    let mut single_bodies = BTreeMap::new();
    for item in row.fixture_refs.split(';') {
        let (fixture_id, path) = item
            .split_once('@')
            .expect("fixture reference separates ID and path");
        if let Some(base) = fixture_id.strip_suffix("-READ") {
            assert!(
                reads.insert(base, path).is_none(),
                "duplicate read fixture ID"
            );
        } else if let Some(base) = fixture_id.strip_suffix("-WRITE") {
            assert!(
                writes.insert(base, path).is_none(),
                "duplicate write fixture ID"
            );
        } else {
            assert!(
                single_bodies.insert(fixture_id, path).is_none(),
                "duplicate body fixture ID"
            );
        }
    }
    assert!(
        reads.is_empty() || single_bodies.is_empty(),
        "mixed fixture conventions"
    );
    if !single_bodies.is_empty() {
        assert!(
            writes.is_empty(),
            "single body fixtures do not mix with writes"
        );
        return single_bodies
            .into_iter()
            .map(|(fixture_id, path)| (fixture_id, (path, path)))
            .collect();
    }

    assert_eq!(
        reads.len(),
        writes.len(),
        "each read fixture has write peer"
    );
    reads
        .into_iter()
        .map(|(base, read_path)| {
            let write_path = writes
                .remove(base)
                .expect("read fixture has exact write-fixture peer");
            (base, (read_path, write_path))
        })
        .collect()
}

fn operation_fixture_ids(base: &str, path: &str) -> (String, String) {
    if path == "tests/fixtures/spec_052/bodies.hex" {
        (format!("{base}-READ"), format!("{base}-WRITE"))
    } else {
        (base.to_owned(), base.to_owned())
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one table-driven assertion keeps both complete world owner slices auditable"
)]
fn partial_manifest_spec_052_and_054_directions_decode_encode_and_match_owner_witnesses() {
    let limits = WorldDecodeLimits::new(1_048_576);
    let context = ServerDecodeContext {
        expected_addon_counts: &[],
        kick_reason_contexts: &[],
    };
    let mut direction_keys = BTreeSet::new();
    let all_rows = rows();
    assert_eq!(
        all_rows
            .iter()
            .filter(|row| row.protocol_family == "login")
            .count(),
        16
    );
    let rows: Vec<Row<'static>> = all_rows
        .into_iter()
        .filter(|row| {
            row.protocol_family == "world" && matches!(row.owner_spec, "SPEC-052" | "SPEC-054")
        })
        .collect();
    assert_eq!(
        rows.len(),
        40,
        "partial manifest contains 32 SPEC-052 and eight SPEC-054 directions"
    );
    assert_eq!(
        rows.iter()
            .filter(|row| row.owner_spec == "SPEC-052")
            .count(),
        32
    );
    assert_eq!(
        rows.iter()
            .filter(|row| row.owner_spec == "SPEC-054")
            .count(),
        8
    );
    assert_eq!(rows.iter().filter(|row| row.direction == "C2S").count(), 18);
    assert_eq!(rows.iter().filter(|row| row.direction == "S2C").count(), 22);

    for row in rows {
        assert_eq!(row.protocol_family, "world");
        assert!(matches!(row.owner_spec, "SPEC-052" | "SPEC-054"));
        assert_eq!(row.encode_options, "ZlibCompressionLevel::None");
        let opcode = opcode(row);
        assert!(direction_keys.insert((row.opcode_wire_width, opcode, row.direction)));

        match row.direction {
            "C2S" => {
                assert_eq!(row.opcode_wire_width, "32");
                assert_eq!(row.decode_context, "none");
                let descriptor = client_descriptor(opcode);
                assert_eq!(row.public_payload_type, descriptor.0);
                assert_eq!(row.dispatch_variant, descriptor.1);
                let fixtures = fixture_pairs(row);
                assert!(!fixtures.is_empty(), "each row names body witnesses");
                for (base, (read_path, write_path)) in fixtures {
                    let (read_id, write_id) = operation_fixture_ids(base, read_path);
                    let read_body = fixture_bytes(&read_id, read_path);
                    let write_body = fixture_bytes(&write_id, write_path);
                    let decoded = decode_client_body(
                        ClientOpcode::new(u32::from(opcode)),
                        &read_body,
                        &limits,
                    )
                    .expect("manifest C2S read fixture decodes through public dispatch");
                    assert!(client_variant_matches(&decoded, opcode));
                    assert_eq!(decoded.opcode().value(), u32::from(opcode));
                    let encoded = decoded
                        .encode_body(ZlibCompressionLevel::None)
                        .expect("manifest C2S value encodes through public dispatch");
                    assert_eq!(encoded, write_body, "C2S fixture {base}");
                    assert_eq!(encoded.len(), read_body.len(), "C2S length {base}");
                }
            }
            "S2C" => {
                assert_eq!(row.opcode_wire_width, "16");
                assert_eq!(row.decode_context, "empty");
                let descriptor = server_descriptor(opcode);
                assert_eq!(row.public_payload_type, descriptor.0);
                assert_eq!(row.dispatch_variant, descriptor.1);
                let fixtures = fixture_pairs(row);
                assert!(!fixtures.is_empty(), "each row names body witnesses");
                for (base, (read_path, write_path)) in fixtures {
                    let (read_id, write_id) = operation_fixture_ids(base, read_path);
                    let read_body = fixture_bytes(&read_id, read_path);
                    let write_body = fixture_bytes(&write_id, write_path);
                    let decoded = decode_server_body(
                        ServerOpcode::new(opcode),
                        &read_body,
                        &limits,
                        &context,
                    )
                    .expect("manifest S2C read fixture decodes through public dispatch");
                    let ServerWorldMessage::Payload(payload) = &decoded else {
                        panic!("ordinary manifest S2C row became compound payload");
                    };
                    assert!(server_variant_matches(payload, opcode));
                    assert_eq!(decoded.opcode().value(), opcode);
                    let prepared = decoded
                        .prepare_body(ZlibCompressionLevel::None)
                        .expect("manifest S2C value prepares through public dispatch");
                    assert_eq!(prepared.body(), write_body, "S2C fixture {base}");
                    assert_eq!(prepared.body_len(), read_body.len(), "S2C length {base}");
                }
            }
            direction => panic!("invalid direction in partial manifest: {direction}"),
        }
    }

    assert_eq!(direction_keys.len(), 40);
}
