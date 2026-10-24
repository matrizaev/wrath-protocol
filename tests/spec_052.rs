//! SPEC-052 independent exact-byte fixtures and malformed-input checks.

use proptest::prelude::{any, prop_assert, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, WireCString};
use wrath_protocol::world::messages::arena::{
    ArenaError, ArenaMember, CmsgArenaTeamAccept, CmsgArenaTeamDecline, CmsgArenaTeamDisband,
    CmsgArenaTeamInvite, CmsgArenaTeamLeader, CmsgArenaTeamLeave, CmsgArenaTeamQuery,
    CmsgArenaTeamRemove, CmsgArenaTeamRoster, CmsgCommentatorEnable, CmsgCommentatorEnterInstance,
    CmsgCommentatorExitInstance, CmsgCommentatorGetMapInfo, CmsgCommentatorGetPlayerInfo,
    CmsgCommentatorInstanceCommand, CmsgCommentatorSkirmishQueueCommand,
    CmsgInspectArenaTeamsClient, CommentatorInstance, CommentatorInstanceKey, CommentatorMap,
    CommentatorPlayer, SkirmishQueueEntry, SmsgArenaError, SmsgArenaTeamChangeFailedQueued,
    SmsgArenaTeamCommandResult, SmsgArenaTeamEvent, SmsgArenaTeamInvite,
    SmsgArenaTeamQueryResponse, SmsgArenaTeamRoster, SmsgArenaTeamStats, SmsgArenaUnitDestroyed,
    SmsgCommentatorMapInfo, SmsgCommentatorPlayerInfo, SmsgCommentatorSkirmishQueueResult1,
    SmsgCommentatorSkirmishQueueResult2, SmsgCommentatorStateChanged, SmsgInspectArenaTeamsServer,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, ServerOpcode, resolve_client_opcode, resolve_server_opcode,
};

const FIXTURES: &str = include_str!("fixtures/spec_052/bodies.hex");
type Decoder = fn(&[u8]) -> Result<bool, ArenaError>;

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture rows contain valid hexadecimal octets"
)]
#[expect(
    clippy::panic,
    reason = "A missing fixture is a test-definition failure"
)]
fn fixture(name: &str) -> Vec<u8> {
    FIXTURES
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(fixture_id, _)| {
            fixture_id
                .split_once('|')
                .is_some_and(|(canonical_id, alias)| canonical_id == name || alias == name)
        })
        .map_or_else(
            || panic!("missing fixture {name}"),
            |(_, hex)| {
                let (octets, remainder) = hex.trim().as_bytes().as_chunks::<2>();
                assert!(remainder.is_empty(), "fixture hex must use complete octets");
                octets
                    .iter()
                    .map(|octet| {
                        let text = std::str::from_utf8(octet).unwrap();
                        u8::from_str_radix(text, 16).unwrap()
                    })
                    .collect()
            },
        )
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture boundaries are within checked-in byte slice"
)]
fn assert_boundaries<T, F>(bytes: &[u8], decode: F)
where
    F: Fn(&[u8]) -> Result<T, ArenaError>,
{
    for end in 0..bytes.len() {
        assert!(
            decode(bytes.get(..end).unwrap()).is_err(),
            "strict prefix {end} unexpectedly decoded"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(decode(&trailing).is_err(), "decoder accepted trailing byte");
}

#[expect(
    clippy::unwrap_used,
    reason = "test wire names are known NUL-free byte strings"
)]
fn name(value: &str) -> WireCString {
    WireCString::try_from_bytes(value.as_bytes()).unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "generated test names contain only non-NUL bytes"
)]
fn filled_name(byte: u8, length: usize) -> WireCString {
    WireCString::try_from_bytes(&vec![byte; length]).unwrap()
}

fn push_c_string(body: &mut Vec<u8>, byte: u8, length: usize) {
    body.extend(std::iter::repeat_n(byte, length));
    body.push(0);
}

fn check_arbitrary_decode<T: PartialEq>(
    input: &[u8],
    decode: fn(&[u8]) -> Result<T, ArenaError>,
    encode: fn(&T) -> Result<Vec<u8>, ArenaError>,
    encoded_len: fn(&T) -> Result<usize, ArenaError>,
) -> Result<bool, ArenaError> {
    let decoded = decode(input)?;
    let Ok(encoded) = encode(&decoded) else {
        return Ok(false);
    };
    let Ok(measured_len) = encoded_len(&decoded) else {
        return Ok(false);
    };
    if measured_len != encoded.len() {
        return Ok(false);
    }
    let Ok(round_trip) = decode(&encoded) else {
        return Ok(false);
    };
    Ok(round_trip == decoded)
}

macro_rules! decoder {
    ($message:ty) => {
        |input| {
            check_arbitrary_decode(
                input,
                <$message>::decode_body,
                <$message>::encode_body,
                <$message>::encoded_body_len,
            )
        }
    };
}

#[expect(
    clippy::too_many_lines,
    reason = "One exhaustive fixture table keeps decoder boundary coverage auditable"
)]
fn decoders() -> &'static [(&'static str, Decoder)] {
    &[
        ("team-command-result", decoder!(SmsgArenaTeamCommandResult)),
        ("team-query", decoder!(CmsgArenaTeamQuery)),
        ("team-query-response", decoder!(SmsgArenaTeamQueryResponse)),
        ("team-roster-request", decoder!(CmsgArenaTeamRoster)),
        ("team-roster-no-ratings", decoder!(SmsgArenaTeamRoster)),
        ("team-roster-zero-members", decoder!(SmsgArenaTeamRoster)),
        ("team-roster-two-members", decoder!(SmsgArenaTeamRoster)),
        ("team-roster-ratings", decoder!(SmsgArenaTeamRoster)),
        ("team-invite-request", decoder!(CmsgArenaTeamInvite)),
        ("team-invite-notice", decoder!(SmsgArenaTeamInvite)),
        ("team-accept", decoder!(CmsgArenaTeamAccept)),
        ("team-decline", decoder!(CmsgArenaTeamDecline)),
        ("team-leave", decoder!(CmsgArenaTeamLeave)),
        ("team-remove", decoder!(CmsgArenaTeamRemove)),
        ("team-disband", decoder!(CmsgArenaTeamDisband)),
        ("team-leader", decoder!(CmsgArenaTeamLeader)),
        ("team-event-3", decoder!(SmsgArenaTeamEvent)),
        ("team-event-4", decoder!(SmsgArenaTeamEvent)),
        ("team-event-5", decoder!(SmsgArenaTeamEvent)),
        ("team-event-6", decoder!(SmsgArenaTeamEvent)),
        ("team-event-7", decoder!(SmsgArenaTeamEvent)),
        ("team-event-8", decoder!(SmsgArenaTeamEvent)),
        ("team-event-zero-strings", decoder!(SmsgArenaTeamEvent)),
        (
            "team-event-three-empty-strings",
            decoder!(SmsgArenaTeamEvent),
        ),
        ("team-event-unknown-selector", decoder!(SmsgArenaTeamEvent)),
        ("team-stats", decoder!(SmsgArenaTeamStats)),
        ("arena-error-zero", decoder!(SmsgArenaError)),
        ("arena-error-one", decoder!(SmsgArenaError)),
        ("arena-error-unknown", decoder!(SmsgArenaError)),
        ("inspect-request", decoder!(CmsgInspectArenaTeamsClient)),
        ("inspect-response", decoder!(SmsgInspectArenaTeamsServer)),
        ("commentator-enable", decoder!(CmsgCommentatorEnable)),
        ("commentator-state", decoder!(SmsgCommentatorStateChanged)),
        (
            "commentator-map-request",
            decoder!(CmsgCommentatorGetMapInfo),
        ),
        ("commentator-map-info", decoder!(SmsgCommentatorMapInfo)),
        (
            "commentator-map-info-zero-maps",
            decoder!(SmsgCommentatorMapInfo),
        ),
        (
            "commentator-map-info-zero-instances",
            decoder!(SmsgCommentatorMapInfo),
        ),
        (
            "commentator-map-info-two-maps-two-instances",
            decoder!(SmsgCommentatorMapInfo),
        ),
        (
            "commentator-player-request",
            decoder!(CmsgCommentatorGetPlayerInfo),
        ),
        (
            "commentator-player-info-one",
            decoder!(SmsgCommentatorPlayerInfo),
        ),
        (
            "commentator-player-info-two",
            decoder!(SmsgCommentatorPlayerInfo),
        ),
        (
            "commentator-player-info-negative",
            decoder!(SmsgCommentatorPlayerInfo),
        ),
        (
            "commentator-player-info-zero",
            decoder!(SmsgCommentatorPlayerInfo),
        ),
        ("commentator-enter", decoder!(CmsgCommentatorEnterInstance)),
        ("commentator-exit", decoder!(CmsgCommentatorExitInstance)),
        (
            "commentator-instance-command-0",
            decoder!(CmsgCommentatorInstanceCommand),
        ),
        (
            "commentator-instance-command-1",
            decoder!(CmsgCommentatorInstanceCommand),
        ),
        (
            "commentator-instance-command-2",
            decoder!(CmsgCommentatorInstanceCommand),
        ),
        (
            "commentator-skirmish-command-0",
            decoder!(CmsgCommentatorSkirmishQueueCommand),
        ),
        (
            "commentator-skirmish-command-1",
            decoder!(CmsgCommentatorSkirmishQueueCommand),
        ),
        (
            "commentator-skirmish-command-2",
            decoder!(CmsgCommentatorSkirmishQueueCommand),
        ),
        (
            "commentator-skirmish-command-3",
            decoder!(CmsgCommentatorSkirmishQueueCommand),
        ),
        (
            "commentator-queue-result1",
            decoder!(SmsgCommentatorSkirmishQueueResult1),
        ),
        (
            "commentator-queue-result1-zero",
            decoder!(SmsgCommentatorSkirmishQueueResult1),
        ),
        (
            "commentator-queue-result2",
            decoder!(SmsgCommentatorSkirmishQueueResult2),
        ),
        ("arena-unit-destroyed", decoder!(SmsgArenaUnitDestroyed)),
        (
            "arena-team-change-failed-queued",
            decoder!(SmsgArenaTeamChangeFailedQueued),
        ),
    ]
}

#[expect(
    clippy::unwrap_used,
    reason = "A fixture codec failure must fail the test at its exact assertion"
)]
fn assert_exact<T>(
    fixture_name: &str,
    expected: &T,
    decode: fn(&[u8]) -> Result<T, ArenaError>,
    encode: fn(&T) -> Result<Vec<u8>, ArenaError>,
    encoded_len: fn(&T) -> Result<usize, ArenaError>,
) where
    T: Clone + std::fmt::Debug + PartialEq,
{
    let bytes = fixture(fixture_name);
    assert_eq!(decode(&bytes).unwrap(), *expected, "decoded {fixture_name}");
    assert_eq!(encode(expected).unwrap(), bytes, "encoded {fixture_name}");
    assert_eq!(
        encoded_len(expected).unwrap(),
        bytes.len(),
        "length {fixture_name}"
    );
}

#[test]
fn all_spec_052_catalog_directions_resolve_to_native_width_codecs() {
    let client_opcodes: [(u32, u16); 17] = [
        (CmsgArenaTeamQuery::OPCODE, 0x034B),
        (CmsgArenaTeamRoster::OPCODE, 0x034D),
        (CmsgArenaTeamInvite::OPCODE, 0x034F),
        (CmsgArenaTeamAccept::OPCODE, 0x0351),
        (CmsgArenaTeamDecline::OPCODE, 0x0352),
        (CmsgArenaTeamLeave::OPCODE, 0x0353),
        (CmsgArenaTeamRemove::OPCODE, 0x0354),
        (CmsgArenaTeamDisband::OPCODE, 0x0355),
        (CmsgArenaTeamLeader::OPCODE, 0x0356),
        (CmsgInspectArenaTeamsClient::OPCODE, 0x0377),
        (CmsgCommentatorEnable::OPCODE, 0x03B5),
        (CmsgCommentatorGetMapInfo::OPCODE, 0x03B7),
        (CmsgCommentatorGetPlayerInfo::OPCODE, 0x03B9),
        (CmsgCommentatorEnterInstance::OPCODE, 0x03BC),
        (CmsgCommentatorExitInstance::OPCODE, 0x03BD),
        (CmsgCommentatorInstanceCommand::OPCODE, 0x03BE),
        (CmsgCommentatorSkirmishQueueCommand::OPCODE, 0x051B),
    ];
    for (opcode, expected) in client_opcodes {
        assert_eq!(opcode, u32::from(expected));
        assert_eq!(
            resolve_client_opcode(ClientOpcode::new(opcode))
                .unwrap()
                .opcode(),
            expected
        );
    }

    let server_opcodes: [(u16, u16); 15] = [
        (SmsgArenaTeamCommandResult::OPCODE, 0x0349),
        (SmsgArenaTeamQueryResponse::OPCODE, 0x034C),
        (SmsgArenaTeamRoster::OPCODE, 0x034E),
        (SmsgArenaTeamInvite::OPCODE, 0x0350),
        (SmsgArenaTeamEvent::OPCODE, 0x0357),
        (SmsgArenaTeamStats::OPCODE, 0x035B),
        (SmsgArenaError::OPCODE, 0x0376),
        (SmsgInspectArenaTeamsServer::OPCODE, 0x0377),
        (SmsgCommentatorStateChanged::OPCODE, 0x03B6),
        (SmsgCommentatorMapInfo::OPCODE, 0x03B8),
        (SmsgCommentatorPlayerInfo::OPCODE, 0x03BB),
        (SmsgArenaUnitDestroyed::OPCODE, 0x04C7),
        (SmsgArenaTeamChangeFailedQueued::OPCODE, 0x04C8),
        (SmsgCommentatorSkirmishQueueResult1::OPCODE, 0x051C),
        (SmsgCommentatorSkirmishQueueResult2::OPCODE, 0x051D),
    ];
    for (opcode, expected) in server_opcodes {
        assert_eq!(opcode, expected);
        assert_eq!(
            resolve_server_opcode(ServerOpcode::new(opcode))
                .unwrap()
                .opcode(),
            expected
        );
    }
}

#[test]
fn every_independent_literal_has_exact_length_and_rejects_prefixes_and_suffixes() {
    for (fixture_name, decode) in decoders() {
        let bytes = fixture(fixture_name);
        assert_boundaries(&bytes, decode);
        assert!(
            decode(&bytes).unwrap(),
            "fixture {fixture_name} must decode and re-encode with matching size"
        );
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "Grouped arena fixtures share constructed records and make wire branches auditable"
)]
fn team_and_inspect_codecs_match_independent_bytes() {
    assert_exact(
        "team-command-result",
        &SmsgArenaTeamCommandResult::new(0x0102_0304, name("R"), name("P"), 0x0A0B_0C0D).unwrap(),
        SmsgArenaTeamCommandResult::decode_body,
        SmsgArenaTeamCommandResult::encode_body,
        SmsgArenaTeamCommandResult::encoded_body_len,
    );
    assert_exact(
        "team-query",
        &CmsgArenaTeamQuery::new(0x1122_3344),
        CmsgArenaTeamQuery::decode_body,
        CmsgArenaTeamQuery::encode_body,
        CmsgArenaTeamQuery::encoded_body_len,
    );
    assert_exact(
        "team-query-response",
        &SmsgArenaTeamQueryResponse::new(
            0x1122_3344,
            name("A"),
            0x5566_7788,
            [
                0x0102_0304,
                0x1112_1314,
                0x2122_2324,
                0x3132_3334,
                0x4142_4344,
            ],
        )
        .unwrap(),
        SmsgArenaTeamQueryResponse::decode_body,
        SmsgArenaTeamQueryResponse::encode_body,
        SmsgArenaTeamQueryResponse::encoded_body_len,
    );
    assert_exact(
        "team-roster-request",
        &CmsgArenaTeamRoster::new(0x1122_3344),
        CmsgArenaTeamRoster::decode_body,
        CmsgArenaTeamRoster::encode_body,
        CmsgArenaTeamRoster::encoded_body_len,
    );
    let member = ArenaMember::new(
        Guid::new(0x0102_0304_0506_0708),
        0x7F,
        name("N"),
        0x1112_1314,
        0x21,
        0x22,
        0x3132_3334,
        0x4142_4344,
        0x5152_5354,
        0x6162_6364,
        0x7172_7374,
        None,
    )
    .unwrap();
    assert_exact(
        "team-roster-zero-members",
        &SmsgArenaTeamRoster::new(0x0102_0304, 0, 0x0506_0708, Vec::new()).unwrap(),
        SmsgArenaTeamRoster::decode_body,
        SmsgArenaTeamRoster::encode_body,
        SmsgArenaTeamRoster::encoded_body_len,
    );
    let second_member = ArenaMember::new(
        Guid::new(0x1112_1314_1516_1718),
        1,
        name("R"),
        0x2526_2728,
        0x2D,
        0x2E,
        0x3536_3738,
        0x4142_4344,
        0x5152_5354,
        0x6162_6364,
        0x7172_7374,
        None,
    )
    .unwrap();
    let roster =
        SmsgArenaTeamRoster::new(0x0102_0304, 0, 0x0506_0708, vec![member.clone()]).unwrap();
    assert_exact(
        "team-roster-no-ratings",
        &roster,
        SmsgArenaTeamRoster::decode_body,
        SmsgArenaTeamRoster::encode_body,
        SmsgArenaTeamRoster::encoded_body_len,
    );
    let rated_member = ArenaMember::new(
        Guid::new(0x0102_0304_0506_0708),
        0x7F,
        name("N"),
        0x1112_1314,
        0x21,
        0x22,
        0x3132_3334,
        0x4142_4344,
        0x5152_5354,
        0x6162_6364,
        0x7172_7374,
        Some((0x7FC0_1234, 0x8000_0000)),
    )
    .unwrap();
    let rated_roster =
        SmsgArenaTeamRoster::new(0x0102_0304, 0xFE, 0x0506_0708, vec![rated_member]).unwrap();
    assert_exact(
        "team-roster-two-members",
        &SmsgArenaTeamRoster::new(0x0102_0304, 0, 0x0506_0708, vec![member, second_member])
            .unwrap(),
        SmsgArenaTeamRoster::decode_body,
        SmsgArenaTeamRoster::encode_body,
        SmsgArenaTeamRoster::encoded_body_len,
    );
    assert_exact(
        "team-roster-ratings",
        &rated_roster,
        SmsgArenaTeamRoster::decode_body,
        SmsgArenaTeamRoster::encode_body,
        SmsgArenaTeamRoster::encoded_body_len,
    );
    assert_exact(
        "team-invite-request",
        &CmsgArenaTeamInvite::new(0x1122_3344, name("P")),
        CmsgArenaTeamInvite::decode_body,
        CmsgArenaTeamInvite::encode_body,
        CmsgArenaTeamInvite::encoded_body_len,
    );
    assert_exact(
        "team-invite-notice",
        &SmsgArenaTeamInvite::new(name("I"), name("T")).unwrap(),
        SmsgArenaTeamInvite::decode_body,
        SmsgArenaTeamInvite::encode_body,
        SmsgArenaTeamInvite::encoded_body_len,
    );
    assert_exact(
        "team-accept",
        &CmsgArenaTeamAccept::new(),
        CmsgArenaTeamAccept::decode_body,
        CmsgArenaTeamAccept::encode_body,
        CmsgArenaTeamAccept::encoded_body_len,
    );
    assert_exact(
        "team-decline",
        &CmsgArenaTeamDecline::new(),
        CmsgArenaTeamDecline::decode_body,
        CmsgArenaTeamDecline::encode_body,
        CmsgArenaTeamDecline::encoded_body_len,
    );
    assert_exact(
        "team-leave",
        &CmsgArenaTeamLeave::new(0x1122_3344),
        CmsgArenaTeamLeave::decode_body,
        CmsgArenaTeamLeave::encode_body,
        CmsgArenaTeamLeave::encoded_body_len,
    );
    assert_exact(
        "team-remove",
        &CmsgArenaTeamRemove::new(0x1122_3344, name("P")),
        CmsgArenaTeamRemove::decode_body,
        CmsgArenaTeamRemove::encode_body,
        CmsgArenaTeamRemove::encoded_body_len,
    );
    assert_exact(
        "team-disband",
        &CmsgArenaTeamDisband::new(0x1122_3344),
        CmsgArenaTeamDisband::decode_body,
        CmsgArenaTeamDisband::encode_body,
        CmsgArenaTeamDisband::encoded_body_len,
    );
    assert_exact(
        "team-leader",
        &CmsgArenaTeamLeader::new(0x1122_3344, name("P")),
        CmsgArenaTeamLeader::decode_body,
        CmsgArenaTeamLeader::encode_body,
        CmsgArenaTeamLeader::encoded_body_len,
    );
    for (event, strings, guid, fixture_name) in [
        (
            3,
            vec![name("A"), name("B")],
            Some(Guid::new(0x0102_0304_0506_0708)),
            "team-event-3",
        ),
        (
            4,
            vec![name("L")],
            Some(Guid::new(0x0102_0304_0506_0708)),
            "team-event-4",
        ),
        (
            5,
            vec![name("K"), name("T"), name("C")],
            None,
            "team-event-5",
        ),
        (6, vec![name("L"), name("T")], None, "team-event-6"),
        (7, vec![name("O"), name("N")], None, "team-event-7"),
        (8, vec![name("C"), name("T")], None, "team-event-8"),
    ] {
        let event_body = SmsgArenaTeamEvent::new(event, strings, guid).unwrap();
        assert_eq!(
            SmsgArenaTeamEvent::decode_body(&fixture(fixture_name)).unwrap(),
            event_body
        );
        assert_eq!(event_body.encode_body().unwrap(), fixture(fixture_name));
        assert_eq!(
            event_body.encoded_body_len().unwrap(),
            fixture(fixture_name).len()
        );
    }
    assert_exact(
        "team-event-zero-strings",
        &SmsgArenaTeamEvent::new(5, Vec::new(), None).unwrap(),
        SmsgArenaTeamEvent::decode_body,
        SmsgArenaTeamEvent::encode_body,
        SmsgArenaTeamEvent::encoded_body_len,
    );
    assert_exact(
        "team-event-three-empty-strings",
        &SmsgArenaTeamEvent::new(5, vec![name(""); 3], None).unwrap(),
        SmsgArenaTeamEvent::decode_body,
        SmsgArenaTeamEvent::encode_body,
        SmsgArenaTeamEvent::encoded_body_len,
    );
    assert_exact(
        "team-event-unknown-selector",
        &SmsgArenaTeamEvent::new(0xFE, vec![name("X")], None).unwrap(),
        SmsgArenaTeamEvent::decode_body,
        SmsgArenaTeamEvent::encode_body,
        SmsgArenaTeamEvent::encoded_body_len,
    );
    assert_exact(
        "team-stats",
        &SmsgArenaTeamStats::new([
            0x0102_0304,
            0x1112_1314,
            0x2122_2324,
            0x3132_3334,
            0x4142_4344,
            0x5152_5354,
            0x6162_6364,
        ]),
        SmsgArenaTeamStats::decode_body,
        SmsgArenaTeamStats::encode_body,
        SmsgArenaTeamStats::encoded_body_len,
    );
    assert_exact(
        "arena-unit-destroyed",
        &SmsgArenaUnitDestroyed::new(Guid::new(0x0102_0304_0506_0708)),
        SmsgArenaUnitDestroyed::decode_body,
        SmsgArenaUnitDestroyed::encode_body,
        SmsgArenaUnitDestroyed::encoded_body_len,
    );
    assert_exact(
        "arena-team-change-failed-queued",
        &SmsgArenaTeamChangeFailedQueued::new(0xFE),
        SmsgArenaTeamChangeFailedQueued::decode_body,
        SmsgArenaTeamChangeFailedQueued::encode_body,
        SmsgArenaTeamChangeFailedQueued::encoded_body_len,
    );
    assert_exact(
        "inspect-request",
        &CmsgInspectArenaTeamsClient::new(Guid::new(0x0102_0304_0506_0708)),
        CmsgInspectArenaTeamsClient::decode_body,
        CmsgInspectArenaTeamsClient::encode_body,
        CmsgInspectArenaTeamsClient::encoded_body_len,
    );
    assert_exact(
        "inspect-response",
        &SmsgInspectArenaTeamsServer::new(
            Guid::new(0x0102_0304_0506_0708),
            2,
            [
                0x1122_3344,
                0x0102_0304,
                0x2122_2324,
                0x3132_3334,
                0x4142_4344,
                0x5152_5354,
            ],
        ),
        SmsgInspectArenaTeamsServer::decode_body,
        SmsgInspectArenaTeamsServer::encode_body,
        SmsgInspectArenaTeamsServer::encoded_body_len,
    );
}

#[test]
fn arena_conditional_selectors_and_unknown_values_preserve_native_shapes() {
    for (error, team_type, fixture_name) in [
        (0, Some(5), "arena-error-zero"),
        (1, None, "arena-error-one"),
        (0x1122_3344, None, "arena-error-unknown"),
    ] {
        let message = SmsgArenaError::new(error, team_type).unwrap();
        assert_eq!(
            SmsgArenaError::decode_body(&fixture(fixture_name)).unwrap(),
            message
        );
        assert_eq!(message.encode_body().unwrap(), fixture(fixture_name));
    }
    assert!(SmsgArenaError::new(0, None).is_err());
    assert!(SmsgArenaError::new(1, Some(2)).is_err());
    assert!(SmsgArenaTeamEvent::new(3, Vec::new(), None).is_err());
    assert!(SmsgArenaTeamEvent::new(7, Vec::new(), Some(Guid::new(1))).is_err());
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "Grouped commentator fixtures share keys and records across nested wire branches"
)]
fn commentator_layouts_preserve_nested_counts_signedness_and_raw_words() {
    assert_exact(
        "commentator-enable",
        &CmsgCommentatorEnable::new(2),
        CmsgCommentatorEnable::decode_body,
        CmsgCommentatorEnable::encode_body,
        CmsgCommentatorEnable::encoded_body_len,
    );
    assert_exact(
        "commentator-state",
        &SmsgCommentatorStateChanged::new(Guid::new(0x0102_0304_0506_0708), 0xFE),
        SmsgCommentatorStateChanged::decode_body,
        SmsgCommentatorStateChanged::encode_body,
        SmsgCommentatorStateChanged::encoded_body_len,
    );
    assert_exact(
        "commentator-map-request",
        &CmsgCommentatorGetMapInfo::new(name("Map")),
        CmsgCommentatorGetMapInfo::decode_body,
        CmsgCommentatorGetMapInfo::encode_body,
        CmsgCommentatorGetMapInfo::encoded_body_len,
    );
    let key = CommentatorInstanceKey {
        first: 0x0506_0708,
        second: 0x090A,
        third: 0x0B,
    };
    let instance = CommentatorInstance {
        map_id: 4,
        key,
        guid: Guid::new(0x0102_0304_0506_0708),
        unknown: 0x0C0D_0E0F,
    };
    let maps = SmsgCommentatorMapInfo::new(
        Guid::new(0x0102_0304_0506_0708),
        vec![CommentatorMap {
            unknown: [1, 2, 3],
            instances: vec![instance],
        }],
    );
    assert_exact(
        "commentator-map-info",
        &maps,
        SmsgCommentatorMapInfo::decode_body,
        SmsgCommentatorMapInfo::encode_body,
        SmsgCommentatorMapInfo::encoded_body_len,
    );
    assert_exact(
        "commentator-map-info-zero-maps",
        &SmsgCommentatorMapInfo::new(Guid::new(0x0102_0304_0506_0708), Vec::new()),
        SmsgCommentatorMapInfo::decode_body,
        SmsgCommentatorMapInfo::encode_body,
        SmsgCommentatorMapInfo::encoded_body_len,
    );
    assert_exact(
        "commentator-map-info-zero-instances",
        &SmsgCommentatorMapInfo::new(
            Guid::new(0x0102_0304_0506_0708),
            vec![CommentatorMap {
                unknown: [1, 2, 3],
                instances: Vec::new(),
            }],
        ),
        SmsgCommentatorMapInfo::decode_body,
        SmsgCommentatorMapInfo::encode_body,
        SmsgCommentatorMapInfo::encoded_body_len,
    );
    assert_exact(
        "commentator-map-info-two-maps-two-instances",
        &SmsgCommentatorMapInfo::new(
            Guid::new(0x0102_0304_0506_0708),
            vec![
                CommentatorMap {
                    unknown: [1, 2, 3],
                    instances: vec![
                        instance,
                        CommentatorInstance {
                            map_id: 5,
                            key: CommentatorInstanceKey {
                                first: 0x1516_1718,
                                second: 0x191A,
                                third: 0x1B,
                            },
                            guid: Guid::new(0x1112_1314_1516_1718),
                            unknown: 0x1C1D_1E1F,
                        },
                    ],
                },
                CommentatorMap {
                    unknown: [4, 5, 6],
                    instances: Vec::new(),
                },
            ],
        ),
        SmsgCommentatorMapInfo::decode_body,
        SmsgCommentatorMapInfo::encode_body,
        SmsgCommentatorMapInfo::encoded_body_len,
    );
    assert_exact(
        "commentator-player-request",
        &CmsgCommentatorGetPlayerInfo::new(0x1122_3344, key),
        CmsgCommentatorGetPlayerInfo::decode_body,
        CmsgCommentatorGetPlayerInfo::encode_body,
        CmsgCommentatorGetPlayerInfo::encoded_body_len,
    );
    let player = CommentatorPlayer::new(
        Guid::new(0x0102_0304_0506_0708),
        name("N"),
        [0x11, 0x22, 0x33],
        [1, 2, 3, 4, 5],
        key,
        [6, 7, 8, 9, 10],
        0xAA,
    )
    .unwrap();
    let player_info = SmsgCommentatorPlayerInfo::new(
        0x1122_3344,
        key,
        Guid::new(0x0102_0304_0506_0708),
        1,
        vec![player],
    )
    .unwrap();
    assert_exact(
        "commentator-player-info-one",
        &player_info,
        SmsgCommentatorPlayerInfo::decode_body,
        SmsgCommentatorPlayerInfo::encode_body,
        SmsgCommentatorPlayerInfo::encoded_body_len,
    );
    let player_two = CommentatorPlayer::new(
        Guid::new(0x1112_1314_1516_1718),
        name("Q"),
        [0x44, 0x55, 0x66],
        [11, 12, 13, 14, 15],
        CommentatorInstanceKey {
            first: 0x1122_3344,
            second: 0x5566,
            third: 0x77,
        },
        [16, 17, 18, 19, 20],
        0xBB,
    )
    .unwrap();
    assert_exact(
        "commentator-player-info-two",
        &SmsgCommentatorPlayerInfo::new(
            0x1122_3344,
            key,
            Guid::new(0x0102_0304_0506_0708),
            2,
            vec![player_info.players()[0].clone(), player_two],
        )
        .unwrap(),
        SmsgCommentatorPlayerInfo::decode_body,
        SmsgCommentatorPlayerInfo::encode_body,
        SmsgCommentatorPlayerInfo::encoded_body_len,
    );
    let negative = SmsgCommentatorPlayerInfo::new(
        0x1122_3344,
        key,
        Guid::new(0x0102_0304_0506_0708),
        -1,
        Vec::new(),
    )
    .unwrap();
    assert_exact(
        "commentator-player-info-negative",
        &negative,
        SmsgCommentatorPlayerInfo::decode_body,
        SmsgCommentatorPlayerInfo::encode_body,
        SmsgCommentatorPlayerInfo::encoded_body_len,
    );
    assert_exact(
        "commentator-player-info-zero",
        &SmsgCommentatorPlayerInfo::new(
            0x1122_3344,
            key,
            Guid::new(0x0102_0304_0506_0708),
            0,
            Vec::new(),
        )
        .unwrap(),
        SmsgCommentatorPlayerInfo::decode_body,
        SmsgCommentatorPlayerInfo::encode_body,
        SmsgCommentatorPlayerInfo::encoded_body_len,
    );
    assert!(
        SmsgCommentatorPlayerInfo::new(
            1,
            key,
            Guid::new(2),
            0,
            vec![player_info.players()[0].clone()]
        )
        .is_err()
    );
    assert_exact(
        "commentator-enter",
        &CmsgCommentatorEnterInstance::new(0x1122_3344, key, Guid::new(0x0102_0304_0506_0708)),
        CmsgCommentatorEnterInstance::decode_body,
        CmsgCommentatorEnterInstance::encode_body,
        CmsgCommentatorEnterInstance::encoded_body_len,
    );
    assert_exact(
        "commentator-exit",
        &CmsgCommentatorExitInstance::new(),
        CmsgCommentatorExitInstance::decode_body,
        CmsgCommentatorExitInstance::encode_body,
        CmsgCommentatorExitInstance::encoded_body_len,
    );
    for (command, fixture_name, guids, arguments) in [
        (
            0,
            "commentator-instance-command-0",
            [Guid::new(0), Guid::new(0), Guid::new(0x0102_0304_0506_0708)],
            [1, 2, 3, 4, 0],
        ),
        (
            1,
            "commentator-instance-command-1",
            [
                Guid::new(0x0102_0304_0506_0708),
                Guid::new(0x1112_1314_1516_1718),
                Guid::new(0x0102_0304_0506_0708),
            ],
            [1, 2, 3, 4, 1],
        ),
        (
            2,
            "commentator-instance-command-2",
            [
                Guid::new(0x0102_0304_0506_0708),
                Guid::new(0x1112_1314_1516_1718),
                Guid::new(0x0102_0304_0506_0708),
            ],
            [1, 2, 3, 4, 0],
        ),
    ] {
        let message =
            CmsgCommentatorInstanceCommand::new(guids[0], guids[1], guids[2], command, arguments);
        assert_eq!(
            CmsgCommentatorInstanceCommand::decode_body(&fixture(fixture_name)).unwrap(),
            message
        );
        assert_eq!(message.encode_body().unwrap(), fixture(fixture_name));
        assert_eq!(message.encoded_body_len().unwrap(), 48);
    }
    for (command, mode, first, second, team, fixture_name) in [
        (0, 7, 0, 0, 0, "commentator-skirmish-command-0"),
        (1, 1, 0, 0, 0, "commentator-skirmish-command-1"),
        (
            2,
            1,
            0x0102_0304_0506_0708,
            0x1112_1314_1516_1718,
            u32::MAX,
            "commentator-skirmish-command-2",
        ),
        (3, 1, 0, 0, 0, "commentator-skirmish-command-3"),
    ] {
        let message = CmsgCommentatorSkirmishQueueCommand::new(
            command,
            mode,
            Guid::new(first),
            Guid::new(second),
            team,
        );
        assert_eq!(
            CmsgCommentatorSkirmishQueueCommand::decode_body(&fixture(fixture_name)).unwrap(),
            message
        );
        assert_eq!(message.encode_body().unwrap(), fixture(fixture_name));
        assert_eq!(message.encoded_body_len().unwrap(), 28);
    }
    let queue = SmsgCommentatorSkirmishQueueResult1::new(
        3,
        vec![
            SkirmishQueueEntry {
                first: Guid::new(0x0102_0304_0506_0708),
                second: Guid::new(0x1112_1314_1516_1718),
                flag: 0xFE,
            },
            SkirmishQueueEntry {
                first: Guid::new(0),
                second: Guid::new(0xFEDC_BA98_7654_3210),
                flag: 1,
            },
        ],
    );
    assert_exact(
        "commentator-queue-result1",
        &queue,
        SmsgCommentatorSkirmishQueueResult1::decode_body,
        SmsgCommentatorSkirmishQueueResult1::encode_body,
        SmsgCommentatorSkirmishQueueResult1::encoded_body_len,
    );
    assert_exact(
        "commentator-queue-result1-zero",
        &SmsgCommentatorSkirmishQueueResult1::new(0x0102_0304, Vec::new()),
        SmsgCommentatorSkirmishQueueResult1::decode_body,
        SmsgCommentatorSkirmishQueueResult1::encode_body,
        SmsgCommentatorSkirmishQueueResult1::encoded_body_len,
    );
    assert_exact(
        "commentator-queue-result2",
        &SmsgCommentatorSkirmishQueueResult2::new(0x1122_3344),
        SmsgCommentatorSkirmishQueueResult2::decode_body,
        SmsgCommentatorSkirmishQueueResult2::encode_body,
        SmsgCommentatorSkirmishQueueResult2::encoded_body_len,
    );
}

#[test]
fn short_counted_bodies_fail_before_reserving_and_wrong_branch_shapes_are_rejected() {
    let mut roster = vec![0; 13];
    roster[5..9].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(SmsgArenaTeamRoster::decode_body(&roster).is_err());

    let mut map_info = vec![0; 12];
    map_info[..4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(SmsgCommentatorMapInfo::decode_body(&map_info).is_err());

    let mut queue = vec![0; 8];
    queue[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(SmsgCommentatorSkirmishQueueResult1::decode_body(&queue).is_err());

    let mut player_info = fixture("commentator-player-info-negative");
    player_info[19..23].copy_from_slice(&i32::MAX.to_le_bytes());
    assert!(SmsgCommentatorPlayerInfo::decode_body(&player_info).is_err());

    let mut empty_roster = fixture("team-roster-no-ratings");
    empty_roster[5..9].fill(0);
    empty_roster.truncate(13);
    assert!(SmsgArenaTeamRoster::decode_body(&empty_roster).is_ok());
    assert!(SmsgArenaTeamRoster::decode_body(&fixture("team-roster-ratings")[..13]).is_err());
    assert!(SmsgArenaTeamEvent::decode_body(&[3, 1, b'A', 0]).is_err());
    assert!(CmsgArenaTeamInvite::decode_body(&[1, 0, 0, 0, b'P']).is_err());
}

#[test]
fn commentator_nested_instance_u32_max_fails_with_typed_truncation() {
    let mut body = vec![0; 28];
    body[..4].copy_from_slice(&1_u32.to_le_bytes());
    body[24..28].copy_from_slice(&u32::MAX.to_le_bytes());

    let error = SmsgCommentatorMapInfo::decode_body(&body).unwrap_err();
    assert!(matches!(
        error,
        ArenaError::Read(ReadError::Truncated { .. })
    ));
}

#[test]
fn arena_event_u8_count_and_commentator_nested_limits_are_enforced() {
    let mut event = vec![3, u8::MAX];
    assert!(SmsgArenaTeamEvent::decode_body(&event).is_err());
    event.extend(std::iter::repeat_n(0, 8));
    assert!(SmsgArenaTeamEvent::decode_body(&event).is_err());
    assert!(SmsgArenaTeamEvent::decode_body(&[5, 4, 0, 0, 0, 0]).is_err());
    assert!(SmsgArenaTeamEvent::new(5, vec![name(""); 4], None).is_err());

    let mut count_overflow = Vec::with_capacity(2 + 256);
    count_overflow.push(5);
    count_overflow.push(0);
    count_overflow.extend(std::iter::repeat_n(0, 256));
    assert!(SmsgArenaTeamEvent::decode_body(&count_overflow).is_err());
}

#[test]
fn command_result_names_obey_native_buffer_capacities() {
    let message = SmsgArenaTeamCommandResult::new(
        0x0102_0304,
        filled_name(b'T', 95),
        filled_name(b'P', 47),
        0x0A0B_0C0D,
    )
    .unwrap();
    let mut expected = 0x0102_0304_u32.to_le_bytes().to_vec();
    push_c_string(&mut expected, b'T', 95);
    push_c_string(&mut expected, b'P', 47);
    expected.extend_from_slice(&0x0A0B_0C0D_u32.to_le_bytes());
    assert_eq!(message.encode_body().unwrap(), expected);
    assert_eq!(message.encoded_body_len().unwrap(), expected.len());
    assert_eq!(
        SmsgArenaTeamCommandResult::decode_body(&expected).unwrap(),
        message
    );

    let mut team_overlong = 0x0102_0304_u32.to_le_bytes().to_vec();
    push_c_string(&mut team_overlong, b'T', 96);
    push_c_string(&mut team_overlong, b'P', 47);
    team_overlong.extend_from_slice(&0x0A0B_0C0D_u32.to_le_bytes());
    assert!(SmsgArenaTeamCommandResult::decode_body(&team_overlong).is_err());

    let mut player_overlong = 0x0102_0304_u32.to_le_bytes().to_vec();
    push_c_string(&mut player_overlong, b'T', 95);
    push_c_string(&mut player_overlong, b'P', 48);
    player_overlong.extend_from_slice(&0x0A0B_0C0D_u32.to_le_bytes());
    assert!(SmsgArenaTeamCommandResult::decode_body(&player_overlong).is_err());
    assert!(
        SmsgArenaTeamCommandResult::new(0, filled_name(b'T', 96), filled_name(b'P', 47), 0,)
            .is_err()
    );
    assert!(
        SmsgArenaTeamCommandResult::new(0, filled_name(b'T', 95), filled_name(b'P', 48), 0,)
            .is_err()
    );
}

#[test]
fn query_and_invite_names_obey_native_buffer_capacities() {
    let query = SmsgArenaTeamQueryResponse::new(
        0x1122_3344,
        filled_name(b'Q', 95),
        0x5566_7788,
        [1, 2, 3, 4, 5],
    )
    .unwrap();
    let mut expected_query = 0x1122_3344_u32.to_le_bytes().to_vec();
    push_c_string(&mut expected_query, b'Q', 95);
    expected_query.extend_from_slice(&0x5566_7788_u32.to_le_bytes());
    for word in [1_u32, 2, 3, 4, 5] {
        expected_query.extend_from_slice(&word.to_le_bytes());
    }
    assert_eq!(query.encode_body().unwrap(), expected_query);
    assert_eq!(query.encoded_body_len().unwrap(), expected_query.len());
    assert_eq!(
        SmsgArenaTeamQueryResponse::decode_body(&expected_query).unwrap(),
        query
    );

    let mut query_overlong = 0x1122_3344_u32.to_le_bytes().to_vec();
    push_c_string(&mut query_overlong, b'Q', 96);
    query_overlong.extend_from_slice(&[0; 24]);
    assert!(SmsgArenaTeamQueryResponse::decode_body(&query_overlong).is_err());
    assert!(SmsgArenaTeamQueryResponse::new(0, filled_name(b'Q', 96), 0, [0; 5]).is_err());

    let invite = SmsgArenaTeamInvite::new(filled_name(b'I', 47), filled_name(b'T', 95)).unwrap();
    let mut expected_invite = Vec::new();
    push_c_string(&mut expected_invite, b'I', 47);
    push_c_string(&mut expected_invite, b'T', 95);
    assert_eq!(invite.encode_body().unwrap(), expected_invite);
    assert_eq!(invite.encoded_body_len().unwrap(), expected_invite.len());
    assert_eq!(
        SmsgArenaTeamInvite::decode_body(&expected_invite).unwrap(),
        invite
    );

    let mut inviter_overlong = Vec::new();
    push_c_string(&mut inviter_overlong, b'I', 48);
    push_c_string(&mut inviter_overlong, b'T', 95);
    assert!(SmsgArenaTeamInvite::decode_body(&inviter_overlong).is_err());
    let mut team_overlong = Vec::new();
    push_c_string(&mut team_overlong, b'I', 47);
    push_c_string(&mut team_overlong, b'T', 96);
    assert!(SmsgArenaTeamInvite::decode_body(&team_overlong).is_err());
    assert!(SmsgArenaTeamInvite::new(filled_name(b'I', 48), filled_name(b'T', 95)).is_err());
    assert!(SmsgArenaTeamInvite::new(filled_name(b'I', 47), filled_name(b'T', 96)).is_err());
}

#[test]
fn roster_and_event_names_obey_native_buffer_capacities() {
    let member = ArenaMember::new(
        Guid::new(0x0102_0304_0506_0708),
        1,
        filled_name(b'R', 47),
        0x1112_1314,
        0x21,
        0x22,
        1,
        2,
        3,
        4,
        5,
        None,
    )
    .unwrap();
    let roster = SmsgArenaTeamRoster::new(0x0102_0304, 0, 0x0506_0708, vec![member]).unwrap();
    let mut expected_roster = 0x0102_0304_u32.to_le_bytes().to_vec();
    expected_roster.push(0);
    expected_roster.extend_from_slice(&1_u32.to_le_bytes());
    expected_roster.extend_from_slice(&0x0506_0708_u32.to_le_bytes());
    expected_roster.extend_from_slice(&0x0102_0304_0506_0708_u64.to_le_bytes());
    expected_roster.push(1);
    push_c_string(&mut expected_roster, b'R', 47);
    expected_roster.extend_from_slice(&0x1112_1314_u32.to_le_bytes());
    expected_roster.extend_from_slice(&[0x21, 0x22]);
    for word in [1_u32, 2, 3, 4, 5] {
        expected_roster.extend_from_slice(&word.to_le_bytes());
    }
    assert_eq!(roster.encode_body().unwrap(), expected_roster);
    assert_eq!(roster.encoded_body_len().unwrap(), expected_roster.len());
    assert_eq!(
        SmsgArenaTeamRoster::decode_body(&expected_roster).unwrap(),
        roster
    );

    let mut roster_overlong = 0x0102_0304_u32.to_le_bytes().to_vec();
    roster_overlong.push(0);
    roster_overlong.extend_from_slice(&1_u32.to_le_bytes());
    roster_overlong.extend_from_slice(&0x0506_0708_u32.to_le_bytes());
    roster_overlong.extend_from_slice(&0x0102_0304_0506_0708_u64.to_le_bytes());
    roster_overlong.push(1);
    push_c_string(&mut roster_overlong, b'R', 48);
    roster_overlong.extend_from_slice(&0x1112_1314_u32.to_le_bytes());
    roster_overlong.extend_from_slice(&[0x21, 0x22]);
    for word in [1_u32, 2, 3, 4, 5] {
        roster_overlong.extend_from_slice(&word.to_le_bytes());
    }
    assert!(SmsgArenaTeamRoster::decode_body(&roster_overlong).is_err());
    assert!(
        ArenaMember::new(
            Guid::default(),
            0,
            filled_name(b'R', 48),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            None,
        )
        .is_err()
    );

    let event = SmsgArenaTeamEvent::new(5, vec![filled_name(b'E', 255)], None).unwrap();
    let mut expected_event = vec![5, 1];
    push_c_string(&mut expected_event, b'E', 255);
    assert_eq!(event.encode_body().unwrap(), expected_event);
    assert_eq!(event.encoded_body_len().unwrap(), expected_event.len());
    assert_eq!(
        SmsgArenaTeamEvent::decode_body(&expected_event).unwrap(),
        event
    );

    let mut event_overlong = vec![5, 1];
    push_c_string(&mut event_overlong, b'E', 256);
    assert!(SmsgArenaTeamEvent::decode_body(&event_overlong).is_err());
    assert!(SmsgArenaTeamEvent::new(5, vec![filled_name(b'E', 256)], None).is_err());
}

#[test]
fn commentator_player_names_obey_native_buffer_capacities() {
    let key = CommentatorInstanceKey {
        first: 0x1122_3344,
        second: 0x5566,
        third: 0x77,
    };
    let player = CommentatorPlayer::new(
        Guid::new(0x0102_0304_0506_0708),
        filled_name(b'C', 47),
        [0x11, 0x22, 0x33],
        [1, 2, 3, 4, 5],
        key,
        [6, 7, 8, 9, 10],
        0xAA,
    )
    .unwrap();
    let message = SmsgCommentatorPlayerInfo::new(
        0xA1A2_A3A4,
        key,
        Guid::new(0xB1B2_B3B4_B5B6_B7B8),
        1,
        vec![player],
    )
    .unwrap();
    let mut expected = 0xA1A2_A3A4_u32.to_le_bytes().to_vec();
    expected.extend_from_slice(&0x1122_3344_u32.to_le_bytes());
    expected.extend_from_slice(&0x5566_u16.to_le_bytes());
    expected.push(0x77);
    expected.extend_from_slice(&0xB1B2_B3B4_B5B6_B7B8_u64.to_le_bytes());
    expected.extend_from_slice(&1_i32.to_le_bytes());
    expected.extend_from_slice(&0x0102_0304_0506_0708_u64.to_le_bytes());
    push_c_string(&mut expected, b'C', 47);
    expected.extend_from_slice(&[0x11, 0x22, 0x33]);
    for word in [1_u32, 2, 3, 4, 5] {
        expected.extend_from_slice(&word.to_le_bytes());
    }
    expected.extend_from_slice(&0x1122_3344_u32.to_le_bytes());
    expected.extend_from_slice(&0x5566_u16.to_le_bytes());
    expected.push(0x77);
    for word in [6_u32, 7, 8, 9, 10] {
        expected.extend_from_slice(&word.to_le_bytes());
    }
    expected.push(0xAA);
    assert_eq!(message.encode_body().unwrap(), expected);
    assert_eq!(message.encoded_body_len().unwrap(), expected.len());
    assert_eq!(
        SmsgCommentatorPlayerInfo::decode_body(&expected).unwrap(),
        message
    );

    let mut overlong = 0xA1A2_A3A4_u32.to_le_bytes().to_vec();
    overlong.extend_from_slice(&0x1122_3344_u32.to_le_bytes());
    overlong.extend_from_slice(&0x5566_u16.to_le_bytes());
    overlong.push(0x77);
    overlong.extend_from_slice(&0xB1B2_B3B4_B5B6_B7B8_u64.to_le_bytes());
    overlong.extend_from_slice(&1_i32.to_le_bytes());
    overlong.extend_from_slice(&0x0102_0304_0506_0708_u64.to_le_bytes());
    push_c_string(&mut overlong, b'C', 48);
    overlong.extend_from_slice(&[0x11, 0x22, 0x33]);
    for word in [1_u32, 2, 3, 4, 5] {
        overlong.extend_from_slice(&word.to_le_bytes());
    }
    overlong.extend_from_slice(&0x1122_3344_u32.to_le_bytes());
    overlong.extend_from_slice(&0x5566_u16.to_le_bytes());
    overlong.push(0x77);
    for word in [6_u32, 7, 8, 9, 10] {
        overlong.extend_from_slice(&word.to_le_bytes());
    }
    overlong.push(0xAA);
    assert!(SmsgCommentatorPlayerInfo::decode_body(&overlong).is_err());
    assert!(
        CommentatorPlayer::new(
            Guid::default(),
            filled_name(b'C', 48),
            [0; 3],
            [0; 5],
            key,
            [0; 5],
            0,
        )
        .is_err()
    );
}

proptest! {
    #[test]
    fn arbitrary_input_successful_decodes_reencode_and_redecode(bytes in proptest::collection::vec(any::<u8>(), 0..2048)) {
        for (fixture_name, check) in decoders() {
            if let Ok(invariants_hold) = check(&bytes) {
                prop_assert!(
                    invariants_hold,
                    "successful {fixture_name} decode must encode to its measured length and survive re-decode"
                );
            }
        }
    }
}
