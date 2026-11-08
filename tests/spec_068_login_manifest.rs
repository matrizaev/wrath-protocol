//! SPEC-068 login-direction manifest checks against all SPEC-007 packet fixtures.

#![expect(
    clippy::expect_used,
    reason = "manifest rows and packet fixtures are checked-in test data"
)]
#![expect(
    clippy::panic,
    reason = "invalid manifest rows are test-definition failures"
)]

use std::collections::BTreeSet;

use wrath_protocol::login::messages::challenge_request::CmsgChallengeRequest;
use wrath_protocol::login::{
    ClientLoginMessage, ServerLoginMessage, decode_client_packet, decode_server_packet,
};

const MANIFEST: &str = include_str!("fixtures/spec_068/dispatch-manifest.tsv");
const HEADER: &str = "protocol_family\topcode_wire_width\topcode_value\tdirection\tpublic_payload_type\tdispatch_variant\towner_spec\tdecode_context\tencode_options\tfixture_refs";

macro_rules! fixture {
    ($id:literal, $path:literal) => {
        ($id, concat!("tests/", $path), include_str!($path))
    };
}

const FIXTURES: &[(&str, &str, &str)] = &[
    fixture!("S001-LOGON-A", "fixtures/spec_001/logon-a.hex"),
    fixture!("S001-RECONNECT-B", "fixtures/spec_001/reconnect-b.hex"),
    fixture!("S003-PROOF-MIN", "fixtures/spec_003/proof-min.hex"),
    fixture!("S003-PROOF-MASK-0", "fixtures/spec_003/proof-mask-0.hex"),
    fixture!("S003-PROOF-MASK-1", "fixtures/spec_003/proof-mask-1.hex"),
    fixture!("S003-PROOF-MASK-2", "fixtures/spec_003/proof-mask-2.hex"),
    fixture!("S003-PROOF-MASK-3", "fixtures/spec_003/proof-mask-3.hex"),
    fixture!("S003-PROOF-MASK-4", "fixtures/spec_003/proof-mask-4.hex"),
    fixture!("S003-PROOF-MASK-5", "fixtures/spec_003/proof-mask-5.hex"),
    fixture!("S003-PROOF-MASK-6", "fixtures/spec_003/proof-mask-6.hex"),
    fixture!("S003-PROOF-MASK-7", "fixtures/spec_003/proof-mask-7.hex"),
    fixture!("S003-PROOF-MAX", "fixtures/spec_003/proof-max.hex"),
    fixture!(
        "S004-RECONNECT-PROOF-ZERO",
        "fixtures/spec_004/proof-zero.hex"
    ),
    fixture!(
        "S004-RECONNECT-PROOF-TWO",
        "fixtures/spec_004/proof-two.hex"
    ),
    fixture!(
        "S004-RECONNECT-PROOF-MAX",
        "fixtures/spec_004/proof-max.hex"
    ),
    fixture!("S003-SURVEY-DATA", "fixtures/spec_003/survey-data.hex"),
    fixture!("S003-SURVEY-FAILED", "fixtures/spec_003/survey-failed.hex"),
    fixture!("S003-SURVEY-RAW", "fixtures/spec_003/survey-raw.hex"),
    fixture!("S003-SURVEY-MAX", "fixtures/spec_003/survey-max.hex"),
    fixture!("S005-REALM-REQUEST", "fixtures/spec_005/request.hex"),
    fixture!(
        "S005-REALM-REQUEST-RAW",
        "fixtures/spec_005/request-raw.hex"
    ),
    fixture!("S006-TRANSFER-ACCEPT", "fixtures/spec_006/accept.hex"),
    fixture!("S006-TRANSFER-RESUME", "fixtures/spec_006/resume.hex"),
    fixture!("S006-TRANSFER-CANCEL", "fixtures/spec_006/cancel.hex"),
    fixture!(
        "S006-TRANSFER-RESUME-ZERO",
        "fixtures/spec_006/resume-zero.hex"
    ),
    fixture!(
        "S006-TRANSFER-RESUME-MAX",
        "fixtures/spec_006/resume-max.hex"
    ),
    fixture!("S002-CHALLENGE-MASK-0", "fixtures/spec_002/mask-0.hex"),
    fixture!("S002-CHALLENGE-MASK-1", "fixtures/spec_002/mask-1.hex"),
    fixture!("S002-CHALLENGE-MASK-2", "fixtures/spec_002/mask-2.hex"),
    fixture!("S002-CHALLENGE-MASK-3", "fixtures/spec_002/mask-3.hex"),
    fixture!("S002-CHALLENGE-MASK-4", "fixtures/spec_002/mask-4.hex"),
    fixture!("S002-CHALLENGE-MASK-5", "fixtures/spec_002/mask-5.hex"),
    fixture!("S002-CHALLENGE-MASK-6", "fixtures/spec_002/mask-6.hex"),
    fixture!("S002-CHALLENGE-MASK-7", "fixtures/spec_002/mask-7.hex"),
    fixture!(
        "S002-CHALLENGE-FAIL-UNLOCKABLE",
        "fixtures/spec_002/fail-unlockable.hex"
    ),
    fixture!("S002-FAIL-ACCOUNT", "fixtures/spec_002/fail-account.hex"),
    fixture!("S002-FAIL-BANNED", "fixtures/spec_002/fail-banned.hex"),
    fixture!("S002-FAIL-BUSY", "fixtures/spec_002/fail-busy.hex"),
    fixture!("S002-FAIL-LOCKED", "fixtures/spec_002/fail-locked.hex"),
    fixture!("S002-FAIL-VERSION", "fixtures/spec_002/fail-version.hex"),
    fixture!("S002-RESULT-01", "fixtures/spec_002/failure-01.hex"),
    fixture!("S002-RESULT-11", "fixtures/spec_002/failure-11.hex"),
    fixture!("S002-RESULT-12", "fixtures/spec_002/failure-12.hex"),
    fixture!("S002-RESULT-16", "fixtures/spec_002/failure-16.hex"),
    fixture!("S002-RESULT-17", "fixtures/spec_002/failure-17.hex"),
    fixture!("S002-RESULT-18", "fixtures/spec_002/failure-18.hex"),
    fixture!("S002-RESULT-20", "fixtures/spec_002/failure-20.hex"),
    fixture!("S002-RESULT-21", "fixtures/spec_002/failure-21.hex"),
    fixture!("S002-RESULT-FF", "fixtures/spec_002/failure-ff.hex"),
    fixture!(
        "S003-LOGON-PROOF-SUCCESS",
        "fixtures/spec_003/server-success.hex"
    ),
    fixture!(
        "S003-LOGON-PROOF-RESULT-04",
        "fixtures/spec_003/server-fail-04.hex"
    ),
    fixture!(
        "S003-LOGON-PROOF-FAIL-09",
        "fixtures/spec_003/server-fail-09.hex"
    ),
    fixture!(
        "S003-LOGON-PROOF-FAIL-FF",
        "fixtures/spec_003/server-fail-ff.hex"
    ),
    fixture!(
        "S004-RECONNECT-CHALLENGE-SUCCESS",
        "fixtures/spec_004/challenge-success.hex"
    ),
    fixture!(
        "S004-RECONNECT-CHALLENGE-FAIL-09",
        "fixtures/spec_004/challenge-fail-09.hex"
    ),
    fixture!(
        "S004-RECONNECT-PROOF-SUCCESS",
        "fixtures/spec_004/server-success.hex"
    ),
    fixture!(
        "S004-RECONNECT-PROOF-FAIL-04",
        "fixtures/spec_004/server-fail-04.hex"
    ),
    fixture!("S005-REALM-EMPTY-ZERO", "fixtures/spec_005/empty-zero.hex"),
    fixture!("S005-REALM-EMPTY-AC", "fixtures/spec_005/empty-ac.hex"),
    fixture!(
        "S005-REALM-ADVERTISED-BUILD",
        "fixtures/spec_005/advertised-build.hex"
    ),
    fixture!(
        "S005-REALM-UNEQUAL-RAW",
        "fixtures/spec_005/unequal-raw.hex"
    ),
    fixture!("S005-REALM-COUNT-MAX", "fixtures/spec_005/count-max.hex"),
    fixture!("S005-REALM-BODY-MAX", "fixtures/spec_005/body-max.hex"),
    fixture!(
        "S006-TRANSFER-INIT-EMPTY",
        "fixtures/spec_006/init-empty.hex"
    ),
    fixture!(
        "S006-TRANSFER-INIT-BINARY",
        "fixtures/spec_006/init-binary.hex"
    ),
    fixture!("S006-TRANSFER-INIT-MAX", "fixtures/spec_006/init-max.hex"),
    fixture!(
        "S006-TRANSFER-DATA-EMPTY",
        "fixtures/spec_006/data-empty.hex"
    ),
    fixture!(
        "S006-TRANSFER-DATA-BINARY",
        "fixtures/spec_006/data-binary.hex"
    ),
    fixture!("S006-TRANSFER-DATA-MAX", "fixtures/spec_006/data-max.hex"),
];

#[derive(Clone, Copy)]
struct Row<'a> {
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

fn login_rows() -> Vec<Row<'static>> {
    let mut lines = MANIFEST
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    assert_eq!(lines.next(), Some(HEADER));
    let all_rows: Vec<&str> = lines.collect();
    assert_eq!(
        all_rows.len(),
        1090,
        "manifest currently has 1,074 world and 16 login rows"
    );
    all_rows
        .into_iter()
        .filter(|line| line.starts_with("login\t"))
        .map(|line| {
            let [
                family,
                opcode_wire_width,
                opcode_value,
                direction,
                public_payload_type,
                dispatch_variant,
                owner_spec,
                decode_context,
                encode_options,
                fixture_refs,
            ]: [&str; 10] = line
                .split('\t')
                .collect::<Vec<_>>()
                .try_into()
                .expect("manifest row has ten columns");
            assert_eq!(family, "login");
            Row {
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

fn opcode(row: Row<'_>) -> u8 {
    u8::from_str_radix(
        row.opcode_value
            .strip_prefix("0x")
            .expect("login opcode has 0x prefix"),
        16,
    )
    .expect("login opcode is hexadecimal u8")
}

fn client_descriptor(opcode: u8) -> (&'static str, &'static str, &'static str) {
    match opcode {
        0x00 | 0x02 => (
            "wrath_protocol::login::messages::challenge_request::CmsgChallengeRequest",
            "wrath_protocol::login::framing::ClientLoginMessage::Challenge",
            "SPEC-001",
        ),
        0x01 => (
            "wrath_protocol::login::messages::logon_proof::CmsgLogonProof",
            "wrath_protocol::login::framing::ClientLoginMessage::CmsgLogonProof",
            "SPEC-003",
        ),
        0x03 => (
            "wrath_protocol::login::messages::reconnect::proof_client::CmsgReconnectProof",
            "wrath_protocol::login::framing::ClientLoginMessage::CmsgReconnectProof",
            "SPEC-004",
        ),
        0x04 => (
            "wrath_protocol::login::messages::survey::CmsgSurveyResult",
            "wrath_protocol::login::framing::ClientLoginMessage::CmsgSurveyResult",
            "SPEC-003",
        ),
        0x10 => (
            "wrath_protocol::login::messages::realm_list::CmsgRealmListRequest",
            "wrath_protocol::login::framing::ClientLoginMessage::CmsgRealmListRequest",
            "SPEC-005",
        ),
        0x32 => (
            "wrath_protocol::login::messages::transfer::CmsgTransferAccept",
            "wrath_protocol::login::framing::ClientLoginMessage::CmsgTransferAccept",
            "SPEC-006",
        ),
        0x33 => (
            "wrath_protocol::login::messages::transfer::CmsgTransferResume",
            "wrath_protocol::login::framing::ClientLoginMessage::CmsgTransferResume",
            "SPEC-006",
        ),
        0x34 => (
            "wrath_protocol::login::messages::transfer::CmsgTransferCancel",
            "wrath_protocol::login::framing::ClientLoginMessage::CmsgTransferCancel",
            "SPEC-006",
        ),
        _ => panic!("unknown C2S login opcode {opcode:#04X}"),
    }
}

fn server_descriptor(opcode: u8) -> (&'static str, &'static str, &'static str) {
    match opcode {
        0x00 => (
            "wrath_protocol::login::messages::logon_challenge_reply::SmsgLogonChallengeReply",
            "wrath_protocol::login::framing::ServerLoginMessage::LogonChallenge",
            "SPEC-002",
        ),
        0x01 => (
            "wrath_protocol::login::messages::logon_proof::SmsgLogonProofReply",
            "wrath_protocol::login::framing::ServerLoginMessage::SmsgLogonProof",
            "SPEC-003",
        ),
        0x02 => (
            "wrath_protocol::login::messages::reconnect::challenge_server::SmsgReconnectChallengeReply",
            "wrath_protocol::login::framing::ServerLoginMessage::ReconnectChallenge",
            "SPEC-004",
        ),
        0x03 => (
            "wrath_protocol::login::messages::reconnect::proof_server::SmsgReconnectProofReply",
            "wrath_protocol::login::framing::ServerLoginMessage::SmsgReconnectProof",
            "SPEC-004",
        ),
        0x10 => (
            "wrath_protocol::login::messages::realm_list::SmsgRealmListReply",
            "wrath_protocol::login::framing::ServerLoginMessage::RealmList",
            "SPEC-005",
        ),
        0x30 => (
            "wrath_protocol::login::messages::transfer::SmsgTransferInitiate",
            "wrath_protocol::login::framing::ServerLoginMessage::SmsgTransferInitiate",
            "SPEC-006",
        ),
        0x31 => (
            "wrath_protocol::login::messages::transfer::SmsgTransferData",
            "wrath_protocol::login::framing::ServerLoginMessage::SmsgTransferData",
            "SPEC-006",
        ),
        _ => panic!("unknown S2C login opcode {opcode:#04X}"),
    }
}

fn client_variant_matches(message: &ClientLoginMessage, opcode: u8) -> bool {
    match opcode {
        0x00 => matches!(
            message,
            ClientLoginMessage::Challenge(CmsgChallengeRequest::Logon(_))
        ),
        0x02 => matches!(
            message,
            ClientLoginMessage::Challenge(CmsgChallengeRequest::Reconnect(_))
        ),
        0x01 => matches!(message, ClientLoginMessage::CmsgLogonProof(_)),
        0x03 => matches!(message, ClientLoginMessage::CmsgReconnectProof(_)),
        0x04 => matches!(message, ClientLoginMessage::CmsgSurveyResult(_)),
        0x10 => matches!(message, ClientLoginMessage::CmsgRealmListRequest(_)),
        0x32 => matches!(message, ClientLoginMessage::CmsgTransferAccept(_)),
        0x33 => matches!(message, ClientLoginMessage::CmsgTransferResume(_)),
        0x34 => matches!(message, ClientLoginMessage::CmsgTransferCancel(_)),
        _ => false,
    }
}

fn server_variant_matches(message: &ServerLoginMessage, opcode: u8) -> bool {
    match opcode {
        0x00 => matches!(message, ServerLoginMessage::LogonChallenge(_)),
        0x01 => matches!(message, ServerLoginMessage::SmsgLogonProof(_)),
        0x02 => matches!(message, ServerLoginMessage::ReconnectChallenge(_)),
        0x03 => matches!(message, ServerLoginMessage::SmsgReconnectProof(_)),
        0x10 => matches!(message, ServerLoginMessage::RealmList(_)),
        0x30 => matches!(message, ServerLoginMessage::SmsgTransferInitiate(_)),
        0x31 => matches!(message, ServerLoginMessage::SmsgTransferData(_)),
        _ => false,
    }
}

fn fixture_bytes(fixture_id: &str, path: &str) -> Vec<u8> {
    let (_, expected_path, hex) = FIXTURES
        .iter()
        .find(|(id, _, _)| *id == fixture_id)
        .expect("login fixture ID exists in static fixture index");
    assert_eq!(path, *expected_path, "login fixture ID/path pair is exact");
    hex.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("login fixture octet is hexadecimal"))
        .collect()
}

#[test]
fn every_login_manifest_direction_routes_all_listed_owner_fixtures() {
    let rows = login_rows();
    assert_eq!(rows.len(), 16, "login protocol has 16 admitted directions");
    let mut keys = BTreeSet::new();
    let mut fixture_count = 0;

    for row in rows {
        assert_eq!(row.opcode_wire_width, "8");
        assert_eq!(row.decode_context, "none");
        assert_eq!(row.encode_options, "complete_packet");
        let opcode = opcode(row);
        assert!(
            keys.insert((opcode, row.direction)),
            "duplicate login direction"
        );
        let fixtures: Vec<(&str, &str)> = row
            .fixture_refs
            .split(';')
            .map(|reference| {
                let (id, path) = reference
                    .split_once('@')
                    .expect("fixture reference separates ID and path");
                (id, path)
            })
            .collect();
        assert!(!fixtures.is_empty(), "each login direction has fixtures");
        fixture_count += fixtures.len();

        match row.direction {
            "C2S" => {
                let descriptor = client_descriptor(opcode);
                assert_eq!(row.public_payload_type, descriptor.0);
                assert_eq!(row.dispatch_variant, descriptor.1);
                assert_eq!(row.owner_spec, descriptor.2);
                for (id, path) in fixtures {
                    let bytes = fixture_bytes(id, path);
                    assert_eq!(bytes.first().copied(), Some(opcode), "{id}");
                    let decoded = decode_client_packet(&bytes)
                        .expect("login C2S manifest fixture decodes publicly");
                    assert!(client_variant_matches(&decoded, opcode), "{id}");
                    assert_eq!(decoded.encoded_packet_len(), bytes.len(), "{id}");
                    assert_eq!(
                        decoded.encode_packet().expect("login packet encodes"),
                        bytes,
                        "{id}"
                    );
                }
            }
            "S2C" => {
                let descriptor = server_descriptor(opcode);
                assert_eq!(row.public_payload_type, descriptor.0);
                assert_eq!(row.dispatch_variant, descriptor.1);
                assert_eq!(row.owner_spec, descriptor.2);
                for (id, path) in fixtures {
                    let bytes = fixture_bytes(id, path);
                    assert_eq!(bytes.first().copied(), Some(opcode), "{id}");
                    let decoded = decode_server_packet(&bytes)
                        .expect("login S2C manifest fixture decodes publicly");
                    assert!(server_variant_matches(&decoded, opcode), "{id}");
                    assert_eq!(decoded.encoded_packet_len(), bytes.len(), "{id}");
                    assert_eq!(
                        decoded.encode_packet().expect("login packet encodes"),
                        bytes,
                        "{id}"
                    );
                }
            }
            direction => panic!("invalid login direction in manifest: {direction}"),
        }
    }

    assert_eq!(keys.len(), 16);
    assert_eq!(
        keys.iter()
            .map(|(opcode, _)| opcode)
            .collect::<BTreeSet<_>>()
            .len(),
        11
    );
    assert_eq!(
        fixture_count, 69,
        "manifest includes all SPEC-007 positive cases"
    );
}
