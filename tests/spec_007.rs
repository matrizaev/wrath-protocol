//! Public framing and directional-dispatch acceptance tests for SPEC-007.

use std::fmt::Debug;

use proptest::prelude::any;
use proptest::{prop_assert, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::login::{
    ClientLoginMessage, LoginDirection, LoginFrameError, LoginPrefix, ServerLoginMessage,
    decode_client_packet, decode_client_prefix, decode_server_packet, decode_server_prefix,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ClientShape {
    Challenge,
    LogonProof,
    ReconnectProof,
    SurveyResult,
    RealmListRequest,
    TransferAccept,
    TransferResume,
    TransferCancel,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ServerShape {
    LogonChallenge,
    LogonProof,
    ReconnectChallenge,
    ReconnectProof,
    RealmList,
    TransferInitiate,
    TransferData,
}

#[expect(
    clippy::expect_used,
    reason = "checked-in independent packet fixtures contain valid hexadecimal"
)]
fn parse_fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).expect("fixture octet is valid hexadecimal"))
        .collect()
}

#[expect(
    clippy::expect_used,
    reason = "positive fixture cases require successful production codec operations"
)]
fn must<T, E: Debug>(result: Result<T, E>) -> T {
    result.expect("positive fixture operation succeeds")
}

#[expect(
    clippy::expect_used,
    reason = "fixture boundaries are computed from valid in-slice offsets"
)]
fn must_some<T>(value: Option<T>) -> T {
    value.expect("fixture boundary exists")
}

fn client_shape(message: &ClientLoginMessage) -> ClientShape {
    match message {
        ClientLoginMessage::Challenge(_) => ClientShape::Challenge,
        ClientLoginMessage::CmsgLogonProof(_) => ClientShape::LogonProof,
        ClientLoginMessage::CmsgReconnectProof(_) => ClientShape::ReconnectProof,
        ClientLoginMessage::CmsgSurveyResult(_) => ClientShape::SurveyResult,
        ClientLoginMessage::CmsgRealmListRequest(_) => ClientShape::RealmListRequest,
        ClientLoginMessage::CmsgTransferAccept(_) => ClientShape::TransferAccept,
        ClientLoginMessage::CmsgTransferResume(_) => ClientShape::TransferResume,
        ClientLoginMessage::CmsgTransferCancel(_) => ClientShape::TransferCancel,
    }
}

fn server_shape(message: &ServerLoginMessage) -> ServerShape {
    match message {
        ServerLoginMessage::LogonChallenge(_) => ServerShape::LogonChallenge,
        ServerLoginMessage::SmsgLogonProof(_) => ServerShape::LogonProof,
        ServerLoginMessage::ReconnectChallenge(_) => ServerShape::ReconnectChallenge,
        ServerLoginMessage::SmsgReconnectProof(_) => ServerShape::ReconnectProof,
        ServerLoginMessage::RealmList(_) => ServerShape::RealmList,
        ServerLoginMessage::SmsgTransferInitiate(_) => ServerShape::TransferInitiate,
        ServerLoginMessage::SmsgTransferData(_) => ServerShape::TransferData,
    }
}

fn check_client_fixture(id: &str, text: &str, expected_length: usize, expected_shape: ClientShape) {
    let bytes = parse_fixture(text);
    assert_eq!(bytes.len(), expected_length, "{id}");

    for split in 0..bytes.len() {
        let prefix = must_some(bytes.get(..split));
        let first = must(decode_client_prefix(prefix));
        let repeated = must(decode_client_prefix(prefix));
        assert_eq!(
            first, repeated,
            "{id}: prefix result changed at split {split}"
        );
        assert!(matches!(&first, LoginPrefix::Incomplete { .. }));
        if let LoginPrefix::Incomplete { minimum_total } = first {
            assert!(minimum_total > prefix.len(), "{id}: split {split}");
        }
    }

    let result = must(decode_client_prefix(&bytes));
    assert!(matches!(&result, LoginPrefix::Complete { .. }), "{id}");
    let LoginPrefix::Complete {
        message: decoded,
        consumed,
    } = result
    else {
        return;
    };
    assert_eq!(consumed, expected_length, "{id}");
    assert_eq!(client_shape(&decoded), expected_shape, "{id}");
    assert_eq!(decoded.encoded_packet_len(), expected_length, "{id}");
    assert_eq!(must(decoded.encode_packet()), bytes, "{id}");
    assert_eq!(must(decode_client_packet(&bytes)), decoded, "{id}");
}

fn check_server_fixture(id: &str, text: &str, expected_length: usize, expected_shape: ServerShape) {
    let bytes = parse_fixture(text);
    assert_eq!(bytes.len(), expected_length, "{id}");

    for split in 0..bytes.len() {
        let prefix = must_some(bytes.get(..split));
        let first = must(decode_server_prefix(prefix));
        let repeated = must(decode_server_prefix(prefix));
        assert_eq!(
            first, repeated,
            "{id}: prefix result changed at split {split}"
        );
        assert!(matches!(&first, LoginPrefix::Incomplete { .. }));
        if let LoginPrefix::Incomplete { minimum_total } = first {
            assert!(minimum_total > prefix.len(), "{id}: split {split}");
        }
    }

    let result = must(decode_server_prefix(&bytes));
    assert!(matches!(&result, LoginPrefix::Complete { .. }), "{id}");
    let LoginPrefix::Complete {
        message: decoded,
        consumed,
    } = result
    else {
        return;
    };
    assert_eq!(consumed, expected_length, "{id}");
    assert_eq!(server_shape(&decoded), expected_shape, "{id}");
    assert_eq!(decoded.encoded_packet_len(), expected_length, "{id}");
    assert_eq!(must(decoded.encode_packet()), bytes, "{id}");
    assert_eq!(must(decode_server_packet(&bytes)), decoded, "{id}");
}

fn assert_client_prefix_is_stable_at_every_split(input: &[u8]) {
    for split in 0..=input.len() {
        let prefix = must_some(input.get(..split));
        let first = decode_client_prefix(prefix);
        let repeated = decode_client_prefix(prefix);
        assert_eq!(
            format!("{first:?}"),
            format!("{repeated:?}"),
            "client split {split}"
        );
        if let Ok(LoginPrefix::Incomplete { minimum_total }) = first {
            assert!(minimum_total > split, "client split {split}");
        }
        if let Ok(LoginPrefix::Complete { consumed, .. }) = first {
            assert!(consumed <= split, "client split {split}");
        }
    }
}

fn assert_server_prefix_is_stable_at_every_split(input: &[u8]) {
    for split in 0..=input.len() {
        let prefix = must_some(input.get(..split));
        let first = decode_server_prefix(prefix);
        let repeated = decode_server_prefix(prefix);
        assert_eq!(
            format!("{first:?}"),
            format!("{repeated:?}"),
            "server split {split}"
        );
        if let Ok(LoginPrefix::Incomplete { minimum_total }) = first {
            assert!(minimum_total > split, "server split {split}");
        }
        if let Ok(LoginPrefix::Complete { consumed, .. }) = first {
            assert!(consumed <= split, "server split {split}");
        }
    }
}

fn assert_client_fixture_truncates(text: &str, id: &str) {
    let bytes = parse_fixture(text);
    assert_client_prefix_is_stable_at_every_split(&bytes);
    let prefix = must(decode_client_prefix(&bytes));
    assert!(matches!(&prefix, LoginPrefix::Incomplete { .. }), "{id}");
    let LoginPrefix::Incomplete { minimum_total } = prefix else {
        return;
    };
    assert!(minimum_total > bytes.len(), "{id}");
    assert!(
        matches!(
            decode_client_packet(&bytes),
            Err(LoginFrameError::Read(ReadError::Truncated {
                offset: 0,
                needed,
                remaining
            })) if needed == minimum_total && remaining == bytes.len()
        ),
        "{id}"
    );
}

fn assert_server_fixture_truncates(text: &str, id: &str) {
    let bytes = parse_fixture(text);
    assert_server_prefix_is_stable_at_every_split(&bytes);
    let prefix = must(decode_server_prefix(&bytes));
    assert!(matches!(&prefix, LoginPrefix::Incomplete { .. }), "{id}");
    let LoginPrefix::Incomplete { minimum_total } = prefix else {
        return;
    };
    assert!(minimum_total > bytes.len(), "{id}");
    assert!(
        matches!(
            decode_server_packet(&bytes),
            Err(LoginFrameError::Read(ReadError::Truncated {
                offset: 0,
                needed,
                remaining
            })) if needed == minimum_total && remaining == bytes.len()
        ),
        "{id}"
    );
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "keep complete client-direction fixture matrix explicit and auditable"
)]
fn all_client_direction_fixtures_dispatch_with_exact_sizes_and_every_split() {
    let cases = [
        (
            "S001-LOGON-A",
            include_str!("fixtures/spec_001/logon-a.hex"),
            38,
            ClientShape::Challenge,
        ),
        (
            "S001-RECONNECT-B",
            include_str!("fixtures/spec_001/reconnect-b.hex"),
            37,
            ClientShape::Challenge,
        ),
        (
            "S003-PROOF-MIN",
            include_str!("fixtures/spec_003/proof-min.hex"),
            75,
            ClientShape::LogonProof,
        ),
        (
            "S003-PROOF-MASK-0",
            include_str!("fixtures/spec_003/proof-mask-0.hex"),
            135,
            ClientShape::LogonProof,
        ),
        (
            "S003-PROOF-MASK-1",
            include_str!("fixtures/spec_003/proof-mask-1.hex"),
            171,
            ClientShape::LogonProof,
        ),
        (
            "S003-PROOF-MASK-2",
            include_str!("fixtures/spec_003/proof-mask-2.hex"),
            155,
            ClientShape::LogonProof,
        ),
        (
            "S003-PROOF-MASK-3",
            include_str!("fixtures/spec_003/proof-mask-3.hex"),
            191,
            ClientShape::LogonProof,
        ),
        (
            "S003-PROOF-MASK-4",
            include_str!("fixtures/spec_003/proof-mask-4.hex"),
            139,
            ClientShape::LogonProof,
        ),
        (
            "S003-PROOF-MASK-5",
            include_str!("fixtures/spec_003/proof-mask-5.hex"),
            175,
            ClientShape::LogonProof,
        ),
        (
            "S003-PROOF-MASK-6",
            include_str!("fixtures/spec_003/proof-mask-6.hex"),
            159,
            ClientShape::LogonProof,
        ),
        (
            "S003-PROOF-MASK-7",
            include_str!("fixtures/spec_003/proof-mask-7.hex"),
            195,
            ClientShape::LogonProof,
        ),
        (
            "S003-PROOF-MAX",
            include_str!("fixtures/spec_003/proof-max.hex"),
            8_037,
            ClientShape::LogonProof,
        ),
        (
            "S004-RECONNECT-PROOF-ZERO",
            include_str!("fixtures/spec_004/proof-zero.hex"),
            58,
            ClientShape::ReconnectProof,
        ),
        (
            "S004-RECONNECT-PROOF-TWO",
            include_str!("fixtures/spec_004/proof-two.hex"),
            118,
            ClientShape::ReconnectProof,
        ),
        (
            "S004-RECONNECT-PROOF-MAX",
            include_str!("fixtures/spec_004/proof-max.hex"),
            7_708,
            ClientShape::ReconnectProof,
        ),
        (
            "S003-SURVEY-DATA",
            include_str!("fixtures/spec_003/survey-data.hex"),
            12,
            ClientShape::SurveyResult,
        ),
        (
            "S003-SURVEY-FAILED",
            include_str!("fixtures/spec_003/survey-failed.hex"),
            8,
            ClientShape::SurveyResult,
        ),
        (
            "S003-SURVEY-RAW",
            include_str!("fixtures/spec_003/survey-raw.hex"),
            10,
            ClientShape::SurveyResult,
        ),
        (
            "S003-SURVEY-MAX",
            include_str!("fixtures/spec_003/survey-max.hex"),
            65_543,
            ClientShape::SurveyResult,
        ),
        (
            "S005-REALM-REQUEST",
            include_str!("fixtures/spec_005/request.hex"),
            5,
            ClientShape::RealmListRequest,
        ),
        (
            "S005-REALM-REQUEST-RAW",
            include_str!("fixtures/spec_005/request-raw.hex"),
            5,
            ClientShape::RealmListRequest,
        ),
        (
            "S006-TRANSFER-ACCEPT",
            include_str!("fixtures/spec_006/accept.hex"),
            1,
            ClientShape::TransferAccept,
        ),
        (
            "S006-TRANSFER-RESUME",
            include_str!("fixtures/spec_006/resume.hex"),
            9,
            ClientShape::TransferResume,
        ),
        (
            "S006-TRANSFER-CANCEL",
            include_str!("fixtures/spec_006/cancel.hex"),
            1,
            ClientShape::TransferCancel,
        ),
        (
            "S006-TRANSFER-RESUME-ZERO",
            include_str!("fixtures/spec_006/resume-zero.hex"),
            9,
            ClientShape::TransferResume,
        ),
        (
            "S006-TRANSFER-RESUME-MAX",
            include_str!("fixtures/spec_006/resume-max.hex"),
            9,
            ClientShape::TransferResume,
        ),
    ];

    for (id, bytes, expected_length, expected_shape) in cases {
        check_client_fixture(id, bytes, expected_length, expected_shape);
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "keep complete server-direction fixture matrix explicit and auditable"
)]
fn all_server_direction_fixtures_dispatch_with_exact_sizes_and_every_split() {
    let cases = [
        (
            "S002-CHALLENGE-MASK-0",
            include_str!("fixtures/spec_002/mask-0.hex"),
            119,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-CHALLENGE-MASK-1",
            include_str!("fixtures/spec_002/mask-1.hex"),
            139,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-CHALLENGE-MASK-2",
            include_str!("fixtures/spec_002/mask-2.hex"),
            131,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-CHALLENGE-MASK-3",
            include_str!("fixtures/spec_002/mask-3.hex"),
            151,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-CHALLENGE-MASK-4",
            include_str!("fixtures/spec_002/mask-4.hex"),
            120,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-CHALLENGE-MASK-5",
            include_str!("fixtures/spec_002/mask-5.hex"),
            140,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-CHALLENGE-MASK-6",
            include_str!("fixtures/spec_002/mask-6.hex"),
            132,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-CHALLENGE-MASK-7",
            include_str!("fixtures/spec_002/mask-7.hex"),
            152,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-CHALLENGE-FAIL-UNLOCKABLE",
            include_str!("fixtures/spec_002/fail-unlockable.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-FAIL-ACCOUNT",
            include_str!("fixtures/spec_002/fail-account.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-FAIL-BANNED",
            include_str!("fixtures/spec_002/fail-banned.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-FAIL-BUSY",
            include_str!("fixtures/spec_002/fail-busy.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-FAIL-LOCKED",
            include_str!("fixtures/spec_002/fail-locked.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-FAIL-VERSION",
            include_str!("fixtures/spec_002/fail-version.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-RESULT-01",
            include_str!("fixtures/spec_002/failure-01.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-RESULT-11",
            include_str!("fixtures/spec_002/failure-11.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-RESULT-12",
            include_str!("fixtures/spec_002/failure-12.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-RESULT-16",
            include_str!("fixtures/spec_002/failure-16.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-RESULT-17",
            include_str!("fixtures/spec_002/failure-17.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-RESULT-18",
            include_str!("fixtures/spec_002/failure-18.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-RESULT-20",
            include_str!("fixtures/spec_002/failure-20.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-RESULT-21",
            include_str!("fixtures/spec_002/failure-21.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-RESULT-FF",
            include_str!("fixtures/spec_002/failure-ff.hex"),
            3,
            ServerShape::LogonChallenge,
        ),
        (
            "S003-LOGON-PROOF-SUCCESS",
            include_str!("fixtures/spec_003/server-success.hex"),
            32,
            ServerShape::LogonProof,
        ),
        (
            "S003-LOGON-PROOF-RESULT-04",
            include_str!("fixtures/spec_003/server-fail-04.hex"),
            4,
            ServerShape::LogonProof,
        ),
        (
            "S003-LOGON-PROOF-FAIL-09",
            include_str!("fixtures/spec_003/server-fail-09.hex"),
            2,
            ServerShape::LogonProof,
        ),
        (
            "S003-LOGON-PROOF-FAIL-FF",
            include_str!("fixtures/spec_003/server-fail-ff.hex"),
            2,
            ServerShape::LogonProof,
        ),
        (
            "S004-RECONNECT-CHALLENGE-SUCCESS",
            include_str!("fixtures/spec_004/challenge-success.hex"),
            34,
            ServerShape::ReconnectChallenge,
        ),
        (
            "S004-RECONNECT-CHALLENGE-FAIL-09",
            include_str!("fixtures/spec_004/challenge-fail-09.hex"),
            2,
            ServerShape::ReconnectChallenge,
        ),
        (
            "S004-RECONNECT-PROOF-SUCCESS",
            include_str!("fixtures/spec_004/server-success.hex"),
            4,
            ServerShape::ReconnectProof,
        ),
        (
            "S004-RECONNECT-PROOF-FAIL-04",
            include_str!("fixtures/spec_004/server-fail-04.hex"),
            2,
            ServerShape::ReconnectProof,
        ),
        (
            "S005-REALM-EMPTY-ZERO",
            include_str!("fixtures/spec_005/empty-zero.hex"),
            11,
            ServerShape::RealmList,
        ),
        (
            "S005-REALM-EMPTY-AC",
            include_str!("fixtures/spec_005/empty-ac.hex"),
            11,
            ServerShape::RealmList,
        ),
        (
            "S005-REALM-ADVERTISED-BUILD",
            include_str!("fixtures/spec_005/advertised-build.hex"),
            32,
            ServerShape::RealmList,
        ),
        (
            "S005-REALM-UNEQUAL-RAW",
            include_str!("fixtures/spec_005/unequal-raw.hex"),
            48,
            ServerShape::RealmList,
        ),
        (
            "S005-REALM-COUNT-MAX",
            include_str!("fixtures/spec_005/count-max.hex"),
            65_531,
            ServerShape::RealmList,
        ),
        (
            "S005-REALM-BODY-MAX",
            include_str!("fixtures/spec_005/body-max.hex"),
            65_538,
            ServerShape::RealmList,
        ),
        (
            "S006-TRANSFER-INIT-EMPTY",
            include_str!("fixtures/spec_006/init-empty.hex"),
            26,
            ServerShape::TransferInitiate,
        ),
        (
            "S006-TRANSFER-INIT-BINARY",
            include_str!("fixtures/spec_006/init-binary.hex"),
            29,
            ServerShape::TransferInitiate,
        ),
        (
            "S006-TRANSFER-INIT-MAX",
            include_str!("fixtures/spec_006/init-max.hex"),
            280,
            ServerShape::TransferInitiate,
        ),
        (
            "S006-TRANSFER-DATA-EMPTY",
            include_str!("fixtures/spec_006/data-empty.hex"),
            3,
            ServerShape::TransferData,
        ),
        (
            "S006-TRANSFER-DATA-BINARY",
            include_str!("fixtures/spec_006/data-binary.hex"),
            7,
            ServerShape::TransferData,
        ),
        (
            "S006-TRANSFER-DATA-MAX",
            include_str!("fixtures/spec_006/data-max.hex"),
            65_538,
            ServerShape::TransferData,
        ),
    ];

    for (id, bytes, expected_length, expected_shape) in cases {
        check_server_fixture(id, bytes, expected_length, expected_shape);
    }
}

#[test]
fn remaining_client_count_and_security_fixtures_keep_their_boundaries() {
    let cases = [
        (
            "S001-LOGON-EMPTY",
            include_str!("fixtures/spec_001/logon-empty.hex"),
            34,
            ClientShape::Challenge,
        ),
        (
            "S001-LOGON-MAX",
            include_str!("fixtures/spec_001/logon-max.hex"),
            289,
            ClientShape::Challenge,
        ),
        (
            "S001-RECONNECT-NUL",
            include_str!("fixtures/spec_001/reconnect-nul.hex"),
            37,
            ClientShape::Challenge,
        ),
        (
            "S003-PROOF-UPPER",
            include_str!("fixtures/spec_003/proof-upper.hex"),
            75,
            ClientShape::LogonProof,
        ),
        (
            "S003-PROOF-ALL-UPPER",
            include_str!("fixtures/spec_003/proof-all-upper.hex"),
            75,
            ClientShape::LogonProof,
        ),
        (
            "S003-TOKEN-EMPTY",
            include_str!("fixtures/spec_003/token-empty.hex"),
            76,
            ClientShape::LogonProof,
        ),
        (
            "S003-TOKEN-UTF8",
            include_str!("fixtures/spec_003/token-utf8.hex"),
            79,
            ClientShape::LogonProof,
        ),
    ];
    for (id, bytes, length, shape) in cases {
        check_client_fixture(id, bytes, length, shape);
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "explicit server conditional layouts and raw result fixtures stay auditable"
)]
fn remaining_server_count_mask_and_result_fixtures_keep_their_boundaries() {
    let cases = [
        (
            "S002-PARAMS-EMPTY",
            include_str!("fixtures/spec_002/params-empty.hex"),
            86,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-PARAMS-MAX",
            include_str!("fixtures/spec_002/params-max.hex"),
            596,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-PRIME-33",
            include_str!("fixtures/spec_002/prime-33.hex"),
            120,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-SECURITY-UPPER",
            include_str!("fixtures/spec_002/security-upper.hex"),
            119,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-SECURITY-ALL-UPPER",
            include_str!("fixtures/spec_002/security-all-upper.hex"),
            152,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-AUTH-RAW",
            include_str!("fixtures/spec_002/auth-raw.hex"),
            120,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-MATRIX-MIN",
            include_str!("fixtures/spec_002/matrix-min.hex"),
            131,
            ServerShape::LogonChallenge,
        ),
        (
            "S002-MATRIX-MAX",
            include_str!("fixtures/spec_002/matrix-max.hex"),
            131,
            ServerShape::LogonChallenge,
        ),
        (
            "S003-LOGON-RESULT-01",
            include_str!("fixtures/spec_003/server-fail-01.hex"),
            2,
            ServerShape::LogonProof,
        ),
        (
            "S003-LOGON-RESULT-03",
            include_str!("fixtures/spec_003/server-fail-03.hex"),
            2,
            ServerShape::LogonProof,
        ),
        (
            "S003-LOGON-RESULT-05",
            include_str!("fixtures/spec_003/server-fail-05.hex"),
            2,
            ServerShape::LogonProof,
        ),
        (
            "S003-LOGON-RESULT-08",
            include_str!("fixtures/spec_003/server-fail-08.hex"),
            2,
            ServerShape::LogonProof,
        ),
        (
            "S003-LOGON-RESULT-19",
            include_str!("fixtures/spec_003/server-fail-19.hex"),
            2,
            ServerShape::LogonProof,
        ),
        (
            "S003-LOGON-RESULT-20",
            include_str!("fixtures/spec_003/server-fail-20.hex"),
            2,
            ServerShape::LogonProof,
        ),
        (
            "S003-LOGON-RESULT-21",
            include_str!("fixtures/spec_003/server-fail-21.hex"),
            2,
            ServerShape::LogonProof,
        ),
        (
            "S003-VERSION-FAIL-NATIVE",
            include_str!("fixtures/spec_003/version-fail-native.hex"),
            2,
            ServerShape::LogonProof,
        ),
        (
            "S004-CHALLENGE-FAIL-03",
            include_str!("fixtures/spec_004/challenge-fail-03.hex"),
            2,
            ServerShape::ReconnectChallenge,
        ),
        (
            "S004-CHALLENGE-FAIL-19",
            include_str!("fixtures/spec_004/challenge-fail-19.hex"),
            2,
            ServerShape::ReconnectChallenge,
        ),
        (
            "S004-CHALLENGE-FAIL-FF",
            include_str!("fixtures/spec_004/challenge-fail-ff.hex"),
            2,
            ServerShape::ReconnectChallenge,
        ),
        (
            "S004-PROOF-FAIL-03",
            include_str!("fixtures/spec_004/server-fail-03.hex"),
            2,
            ServerShape::ReconnectProof,
        ),
        (
            "S004-PROOF-FAIL-09",
            include_str!("fixtures/spec_004/server-fail-09.hex"),
            2,
            ServerShape::ReconnectProof,
        ),
        (
            "S004-PROOF-FAIL-19",
            include_str!("fixtures/spec_004/server-fail-19.hex"),
            2,
            ServerShape::ReconnectProof,
        ),
        (
            "S004-PROOF-FAIL-FF",
            include_str!("fixtures/spec_004/server-fail-ff.hex"),
            2,
            ServerShape::ReconnectProof,
        ),
        (
            "S004-VERSION-FAIL-NATIVE",
            include_str!("fixtures/spec_004/version-fail-native.hex"),
            2,
            ServerShape::ReconnectProof,
        ),
        (
            "S005-REALM-STRING-MAX",
            include_str!("fixtures/spec_005/string-max.hex"),
            533,
            ServerShape::RealmList,
        ),
        (
            "S005-REALM-SIGNED-ZERO",
            include_str!("fixtures/spec_005/signed-zero.hex"),
            23,
            ServerShape::RealmList,
        ),
    ];
    for (id, bytes, length, shape) in cases {
        check_server_fixture(id, bytes, length, shape);
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "assert independent semantic expectations for each dispatched message family"
)]
fn directional_dispatch_exposes_literal_payload_fields() {
    let client_challenge = parse_fixture(include_str!("fixtures/spec_001/logon-a.hex"));
    let client_challenge = must(decode_client_packet(&client_challenge));
    assert!(matches!(
        &client_challenge,
        ClientLoginMessage::Challenge(message) if message.data().account_name() == "TEST"
    ));

    let client_proof = parse_fixture(include_str!("fixtures/spec_003/proof-min.hex"));
    let client_proof = must(decode_client_packet(&client_proof));
    assert!(matches!(
        &client_proof,
        ClientLoginMessage::CmsgLogonProof(message)
            if message.client_public_key().first() == Some(&0)
                && message.client_proof().first() == Some(&0x20)
                && message.telemetry_count() == 0
                && message.security().raw_mask() == 0
    ));

    let reconnect_proof = parse_fixture(include_str!("fixtures/spec_004/proof-zero.hex"));
    let reconnect_proof = must(decode_client_packet(&reconnect_proof));
    assert!(matches!(
        &reconnect_proof,
        ClientLoginMessage::CmsgReconnectProof(message)
            if message.challenge().first() == Some(&0x10)
                && message.proof().first() == Some(&0x20)
                && message.checksum().first() == Some(&0x40)
                && message.telemetry_count() == 0
    ));

    let survey = parse_fixture(include_str!("fixtures/spec_003/survey-data.hex"));
    let survey = must(decode_client_packet(&survey));
    assert!(matches!(
        &survey,
        ClientLoginMessage::CmsgSurveyResult(message)
            if message.survey_id() == 0x1122_3344
                && message.error() == 0
                && message.report() == [0x00, 0xff, 0x41, 0x00]
    ));

    let realm_request = parse_fixture(include_str!("fixtures/spec_005/request-raw.hex"));
    let realm_request = must(decode_client_packet(&realm_request));
    assert!(matches!(
        realm_request,
        ClientLoginMessage::CmsgRealmListRequest(message) if message.reserved() == 0x1122_3344
    ));

    let resume = parse_fixture(include_str!("fixtures/spec_006/resume.hex"));
    let resume = must(decode_client_packet(&resume));
    assert!(matches!(
        resume,
        ClientLoginMessage::CmsgTransferResume(message)
            if message.offset() == 0x0102_0304_0506_0708
    ));

    let logon_challenge = parse_fixture(include_str!("fixtures/spec_002/mask-0.hex"));
    let logon_challenge = must(decode_server_packet(&logon_challenge));
    assert!(matches!(
        logon_challenge,
        ServerLoginMessage::LogonChallenge(
            wrath_protocol::login::messages::logon_challenge_reply::SmsgLogonChallengeReply::Success(ref message)
        ) if message.generator() == [0x07]
            && message.security().raw_mask() == 0
    ));

    let logon_result = parse_fixture(include_str!("fixtures/spec_003/server-success.hex"));
    let logon_result = must(decode_server_packet(&logon_result));
    assert!(matches!(
        logon_result,
        ServerLoginMessage::SmsgLogonProof(
            wrath_protocol::login::messages::logon_proof::SmsgLogonProofReply::Success(ref message)
        ) if message.account_flags() == 0x1122_3344
            && message.survey_id() == 0x5566_7788
            && message.logon_flags() == 0x99aa
    ));

    let reconnect_challenge =
        parse_fixture(include_str!("fixtures/spec_004/challenge-success.hex"));
    let reconnect_challenge = must(decode_server_packet(&reconnect_challenge));
    assert!(matches!(
        reconnect_challenge,
        ServerLoginMessage::ReconnectChallenge(
            wrath_protocol::login::messages::reconnect::SmsgReconnectChallengeReply::Success {
                challenge,
                checksum_salt,
            }
        ) if challenge.first() == Some(&0x10) && checksum_salt.first() == Some(&0x30)
    ));

    let reconnect_result = parse_fixture(include_str!("fixtures/spec_004/server-success.hex"));
    let reconnect_result = must(decode_server_packet(&reconnect_result));
    assert!(matches!(
        reconnect_result,
        ServerLoginMessage::SmsgReconnectProof(
            wrath_protocol::login::messages::reconnect::SmsgReconnectProofReply::Success {
                flags: 0xabcd
            }
        )
    ));

    let realm_reply = parse_fixture(include_str!("fixtures/spec_005/advertised-build.hex"));
    let realm_reply = must(decode_server_packet(&realm_reply));
    assert!(matches!(
        realm_reply,
        ServerLoginMessage::RealmList(ref message)
            if message.header() == 0
                && message.footer() == 0x0010
                && message.realms().first().is_some_and(|realm| {
                    realm.name().as_bytes() == b"A"
                        && realm.address().as_bytes() == b"1:2"
                        && realm.build().is_some()
                })
    ));

    let transfer_initiate = parse_fixture(include_str!("fixtures/spec_006/init-binary.hex"));
    let transfer_initiate = must(decode_server_packet(&transfer_initiate));
    assert!(matches!(
        transfer_initiate,
        ServerLoginMessage::SmsgTransferInitiate(ref message)
            if message.filename() == [0x41, 0x00, 0xff]
                && message.file_size() == 0x0102_0304_0506_0708
    ));

    let transfer_data = parse_fixture(include_str!("fixtures/spec_006/data-binary.hex"));
    let transfer_data = must(decode_server_packet(&transfer_data));
    assert!(matches!(
        transfer_data,
        ServerLoginMessage::SmsgTransferData(ref message)
            if message.data() == [0x00, 0xff, 0x41, 0x00]
    ));
}

#[test]
fn known_other_direction_and_unknown_opcodes_are_distinct() {
    let unknown = parse_fixture(include_str!("fixtures/spec_007/unknown-opcode.hex"));
    assert_client_prefix_is_stable_at_every_split(&unknown);
    assert_server_prefix_is_stable_at_every_split(&unknown);
    assert!(matches!(
        decode_client_prefix(&unknown),
        Err(LoginFrameError::UnknownOpcode {
            opcode: 0xff,
            direction: LoginDirection::ClientToServer,
        })
    ));
    assert!(matches!(
        decode_server_prefix(&unknown),
        Err(LoginFrameError::UnknownOpcode {
            opcode: 0xff,
            direction: LoginDirection::ServerToClient,
        })
    ));

    let wrong_client = parse_fixture(include_str!("fixtures/spec_007/wrong-direction.hex"));
    assert_client_prefix_is_stable_at_every_split(&wrong_client);
    assert!(matches!(
        decode_client_prefix(&wrong_client),
        Err(LoginFrameError::WrongDirection {
            opcode: 0x30,
            direction: LoginDirection::ClientToServer,
        })
    ));
    assert!(matches!(
        decode_client_prefix(&[0x31]),
        Err(LoginFrameError::WrongDirection {
            opcode: 0x31,
            direction: LoginDirection::ClientToServer,
        })
    ));
    assert!(matches!(
        decode_server_prefix(&[0x04]),
        Err(LoginFrameError::WrongDirection {
            opcode: 0x04,
            direction: LoginDirection::ServerToClient,
        })
    ));
    for opcode in [0x32, 0x33, 0x34] {
        assert!(matches!(
            decode_server_prefix(&[opcode]),
            Err(LoginFrameError::WrongDirection {
                direction: LoginDirection::ServerToClient,
                ..
            })
        ));
    }
}

#[test]
fn exact_decoders_reject_concatenation_and_prefixes_preserve_following_packets() {
    let cases = [
        (
            include_str!("fixtures/spec_007/server-two-failures.hex"),
            false,
        ),
        (
            include_str!("fixtures/spec_007/server-four-then-two.hex"),
            false,
        ),
        (
            include_str!("fixtures/spec_007/client-survey-followed.hex"),
            true,
        ),
    ];
    for (text, is_client) in cases {
        let bytes = parse_fixture(text);
        if is_client {
            assert_client_prefix_is_stable_at_every_split(&bytes);
        } else {
            assert_server_prefix_is_stable_at_every_split(&bytes);
        }
        let consumed = if is_client {
            let result = must(decode_client_prefix(&bytes));
            assert!(matches!(&result, LoginPrefix::Complete { .. }));
            if let LoginPrefix::Complete { consumed, .. } = result {
                consumed
            } else {
                return;
            }
        } else {
            let result = must(decode_server_prefix(&bytes));
            assert!(matches!(&result, LoginPrefix::Complete { .. }));
            if let LoginPrefix::Complete { consumed, .. } = result {
                consumed
            } else {
                return;
            }
        };
        assert!(consumed < bytes.len());
        let remainder = must_some(bytes.get(consumed..));
        assert_ne!(remainder, &[]);
        if is_client {
            assert!(matches!(
                decode_client_packet(&bytes),
                Err(LoginFrameError::Read(ReadError::TrailingBytes { offset, remaining }))
                    if offset == consumed && remaining == remainder.len()
            ));
            assert!(matches!(
                decode_client_prefix(remainder),
                Ok(LoginPrefix::Complete { consumed: next, .. }) if next == remainder.len()
            ));
        } else {
            assert!(matches!(
                decode_server_packet(&bytes),
                Err(LoginFrameError::Read(ReadError::TrailingBytes { offset, remaining }))
                    if offset == consumed && remaining == remainder.len()
            ));
            assert!(matches!(
                decode_server_prefix(remainder),
                Ok(LoginPrefix::Complete { consumed: next, .. }) if next == remainder.len()
            ));
        }
    }

    let opcode_only = parse_fixture(include_str!("fixtures/spec_007/client-opcode-only.hex"));
    assert_client_prefix_is_stable_at_every_split(&opcode_only);
    let mut remaining = opcode_only.as_slice();
    for (expected_length, expected_shape) in [
        (1usize, ClientShape::TransferAccept),
        (1, ClientShape::TransferCancel),
        (9, ClientShape::TransferResume),
    ] {
        let result = must(decode_client_prefix(remaining));
        assert!(matches!(&result, LoginPrefix::Complete { .. }));
        if let LoginPrefix::Complete { message, consumed } = result {
            assert_eq!(consumed, expected_length);
            assert_eq!(client_shape(&message), expected_shape);
            remaining = must_some(remaining.get(consumed..));
        } else {
            return;
        }
    }
    assert_eq!(remaining, &[]);
}

#[test]
fn all_same_direction_representative_pairs_have_independent_boundaries() {
    let client = [
        parse_fixture(include_str!("fixtures/spec_001/logon-a.hex")),
        parse_fixture(include_str!("fixtures/spec_001/reconnect-b.hex")),
        parse_fixture(include_str!("fixtures/spec_003/proof-min.hex")),
        parse_fixture(include_str!("fixtures/spec_004/proof-zero.hex")),
        parse_fixture(include_str!("fixtures/spec_003/survey-data.hex")),
        parse_fixture(include_str!("fixtures/spec_005/request.hex")),
        parse_fixture(include_str!("fixtures/spec_006/accept.hex")),
        parse_fixture(include_str!("fixtures/spec_006/resume.hex")),
        parse_fixture(include_str!("fixtures/spec_006/cancel.hex")),
    ];
    for first in &client {
        for second in &client {
            let mut stream = first.clone();
            stream.extend_from_slice(second);
            let prefix = must(decode_client_prefix(&stream));
            assert!(matches!(&prefix, LoginPrefix::Complete { .. }));
            let LoginPrefix::Complete { consumed, .. } = prefix else {
                return;
            };
            assert_eq!(consumed, first.len());
            assert_eq!(stream.get(consumed..), Some(second.as_slice()));
            assert!(matches!(
                decode_client_packet(&stream),
                Err(LoginFrameError::Read(ReadError::TrailingBytes { offset, .. }))
                    if offset == first.len()
            ));
        }
    }

    let server = [
        parse_fixture(include_str!("fixtures/spec_002/fail-version.hex")),
        parse_fixture(include_str!("fixtures/spec_003/server-success.hex")),
        parse_fixture(include_str!("fixtures/spec_004/challenge-success.hex")),
        parse_fixture(include_str!("fixtures/spec_004/server-success.hex")),
        parse_fixture(include_str!("fixtures/spec_005/empty-ac.hex")),
        parse_fixture(include_str!("fixtures/spec_006/init-empty.hex")),
        parse_fixture(include_str!("fixtures/spec_006/data-binary.hex")),
    ];
    for first in &server {
        for second in &server {
            let mut stream = first.clone();
            stream.extend_from_slice(second);
            let prefix = must(decode_server_prefix(&stream));
            assert!(matches!(&prefix, LoginPrefix::Complete { .. }));
            let LoginPrefix::Complete { consumed, .. } = prefix else {
                return;
            };
            assert_eq!(consumed, first.len());
            assert_eq!(stream.get(consumed..), Some(second.as_slice()));
            assert!(matches!(
                decode_server_packet(&stream),
                Err(LoginFrameError::Read(ReadError::TrailingBytes { offset, .. }))
                    if offset == first.len()
            ));
        }
    }
}

#[test]
fn earliest_known_framing_errors_do_not_become_incomplete() {
    let bad_protocol = parse_fixture(include_str!("fixtures/spec_001/bad-protocol.hex"));
    assert_client_prefix_is_stable_at_every_split(&bad_protocol);
    assert!(matches!(
        decode_client_prefix(&bad_protocol),
        Err(LoginFrameError::Challenge(
            wrath_protocol::login::messages::challenge_request::ChallengeError::UnsupportedProtocol {
                actual: 7
            }
        ))
    ));

    let reserved = parse_fixture(include_str!("fixtures/spec_002/reserved-nonzero.hex"));
    assert_server_prefix_is_stable_at_every_split(&reserved);
    assert!(matches!(
        decode_server_prefix(&reserved),
        Err(LoginFrameError::LogonChallenge(
            wrath_protocol::login::messages::logon_challenge_reply::LogonChallengeError::InvalidReserved {
                actual: 1
            }
        ))
    ));

    let matrix_zero = parse_fixture(include_str!("fixtures/spec_002/matrix-zero-count.hex"));
    assert_server_prefix_is_stable_at_every_split(&matrix_zero);
    assert!(matches!(
        decode_server_prefix(&matrix_zero),
        Err(LoginFrameError::LogonChallenge(
            wrath_protocol::login::messages::logon_challenge_reply::LogonChallengeError::InvalidMatrixChallengeCount {
                actual: 0
            }
        ))
    ));

    let transfer_overlong = parse_fixture(include_str!("fixtures/spec_006/init-overlong.hex"));
    assert_server_prefix_is_stable_at_every_split(&transfer_overlong);
    assert!(matches!(
        decode_server_prefix(&transfer_overlong),
        Err(LoginFrameError::Transfer(
            wrath_protocol::login::messages::transfer::TransferError::FilenameTooLong {
                actual: 255,
                maximum: 254
            }
        ))
    ));

    let realm_too_small = parse_fixture(include_str!("fixtures/spec_005/body-too-small.hex"));
    assert_server_prefix_is_stable_at_every_split(&realm_too_small);
    assert!(matches!(
        decode_server_prefix(&realm_too_small),
        Err(LoginFrameError::Realm(
            wrath_protocol::login::messages::realm_list::RealmListError::InvalidBodyLength {
                actual: 7,
                minimum: 8
            }
        ))
    ));

    let incomplete = decode_client_prefix(&[0x00, 0x08, 0x22, 0x00]);
    assert!(matches!(
        incomplete,
        Ok(LoginPrefix::Incomplete { minimum_total: 38 })
    ));
    assert!(matches!(
        decode_client_packet(&[0x00, 0x08, 0x22, 0x00]),
        Err(LoginFrameError::Read(ReadError::Truncated {
            offset: 0,
            needed: 38,
            remaining: 4
        }))
    ));
}

#[test]
fn realm_prefix_rejects_counts_impossible_from_declared_body() {
    fn has_expected_count_error(
        error: &LoginFrameError,
        count: usize,
        minimum_bytes: usize,
        remaining: usize,
    ) -> bool {
        matches!(
            error,
            LoginFrameError::Realm(
                wrath_protocol::login::messages::realm_list::RealmListError::InfeasibleCount {
                    count: actual_count,
                    minimum_bytes: actual_minimum,
                    remaining: actual_remaining,
                }
            ) if *actual_count == count
                && *actual_minimum == minimum_bytes
                && *actual_remaining == remaining
        )
    }

    let cases = [
        (
            "L005-COUNT-IMPOSSIBLE",
            include_str!("fixtures/spec_005/count-impossible.hex"),
            65_535usize,
            786_420usize,
            0usize,
        ),
        (
            "L005-COUNT-OVER-FEASIBLE",
            include_str!("fixtures/spec_005/count-over-feasible.hex"),
            5_461,
            65_532,
            65_520,
        ),
    ];

    for (id, text, count, minimum_bytes, remaining) in cases {
        let packet = parse_fixture(text);
        let before_count = must_some(packet.get(..8));
        assert!(
            matches!(
                decode_server_prefix(before_count),
                Ok(LoginPrefix::Incomplete { minimum_total: 9 })
            ),
            "{id}: count field is incomplete"
        );

        let count_prefix = must_some(packet.get(..9));
        let prefix_result = decode_server_prefix(count_prefix);
        assert!(
            matches!(
                &prefix_result,
                Err(error) if has_expected_count_error(
                    error,
                    count,
                    minimum_bytes,
                    remaining,
                )
            ),
            "{id}: prefix decoder"
        );
        let exact_result = decode_server_packet(count_prefix);
        assert!(
            matches!(
                &exact_result,
                Err(error) if has_expected_count_error(
                    error,
                    count,
                    minimum_bytes,
                    remaining,
                )
            ),
            "{id}: exact decoder"
        );
    }
}

#[test]
fn incomplete_payload_fixtures_truncate_and_remain_stable_at_every_split() {
    for (id, text) in [
        (
            "S003-KEYS-SHORT",
            include_str!("fixtures/spec_003/keys-short.hex"),
        ),
        (
            "S003-TOKEN-SHORT",
            include_str!("fixtures/spec_003/token-short.hex"),
        ),
        (
            "S003-SURVEY-SHORT",
            include_str!("fixtures/spec_003/survey-short.hex"),
        ),
        (
            "S004-PROOF-KEYS-SHORT",
            include_str!("fixtures/spec_004/proof-keys-short.hex"),
        ),
    ] {
        assert_client_fixture_truncates(text, id);
    }

    for (id, text) in [
        (
            "S002-AUTH-SHORT",
            include_str!("fixtures/spec_002/auth-short.hex"),
        ),
        (
            "S003-SERVER-FOUR-SHORT",
            include_str!("fixtures/spec_003/server-four-short.hex"),
        ),
        (
            "S004-SERVER-SUCCESS-SHORT",
            include_str!("fixtures/spec_004/server-success-short.hex"),
        ),
        (
            "S006-DATA-SHORT",
            include_str!("fixtures/spec_006/data-short.hex"),
        ),
    ] {
        assert_server_fixture_truncates(text, id);
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "keep malformed fixture-to-public-error mappings explicit"
)]
fn malformed_child_fixtures_keep_typed_errors_through_framing() {
    let bad_name_length = parse_fixture(include_str!("fixtures/spec_001/bad-name-length.hex"));
    assert_client_prefix_is_stable_at_every_split(&bad_name_length);
    assert!(matches!(
        decode_client_prefix(&bad_name_length),
        Err(LoginFrameError::Challenge(
            wrath_protocol::login::messages::challenge_request::ChallengeError::InconsistentNameLength {
                body_length: 34,
                name_bytes: 3
            }
        ))
    ));
    assert!(matches!(
        decode_client_packet(&bad_name_length),
        Err(LoginFrameError::Challenge(
            wrath_protocol::login::messages::challenge_request::ChallengeError::InconsistentNameLength { .. }
        ))
    ));

    let bad_utf8 = parse_fixture(include_str!("fixtures/spec_001/bad-utf8.hex"));
    assert_client_prefix_is_stable_at_every_split(&bad_utf8);
    assert!(matches!(
        decode_client_prefix(&bad_utf8),
        Err(LoginFrameError::Challenge(
            wrath_protocol::login::messages::challenge_request::ChallengeError::InvalidAccountUtf8 { .. }
        ))
    ));
    assert!(matches!(
        decode_client_packet(&bad_utf8),
        Err(LoginFrameError::Challenge(
            wrath_protocol::login::messages::challenge_request::ChallengeError::InvalidAccountUtf8 { .. }
        ))
    ));

    let name_unterminated = parse_fixture(include_str!("fixtures/spec_005/name-unterminated.hex"));
    assert_server_prefix_is_stable_at_every_split(&name_unterminated);
    let name_unterminated_result = decode_server_prefix(&name_unterminated);
    assert!(
        matches!(
            &name_unterminated_result,
            Err(LoginFrameError::Realm(
                wrath_protocol::login::messages::realm_list::RealmListError::Primitive(
                    wrath_protocol::types::PrimitiveError::Read(
                        ReadError::MissingTerminator { .. }
                    )
                )
            ))
        ),
        "{name_unterminated_result:?}"
    );
    assert!(matches!(
        decode_server_packet(&name_unterminated),
        Err(LoginFrameError::Realm(
            wrath_protocol::login::messages::realm_list::RealmListError::Primitive(
                wrath_protocol::types::PrimitiveError::Read(ReadError::MissingTerminator { .. })
            )
        ))
    ));

    let address_unterminated =
        parse_fixture(include_str!("fixtures/spec_005/address-unterminated.hex"));
    assert_server_prefix_is_stable_at_every_split(&address_unterminated);
    assert!(matches!(
        decode_server_prefix(&address_unterminated),
        Err(LoginFrameError::Realm(
            wrath_protocol::login::messages::realm_list::RealmListError::Primitive(
                wrath_protocol::types::PrimitiveError::Read(ReadError::MissingTerminator { .. })
            )
        ))
    ));

    let string_too_long = parse_fixture(include_str!("fixtures/spec_005/string-too-long.hex"));
    assert_server_prefix_is_stable_at_every_split(&string_too_long);
    assert!(matches!(
        decode_server_prefix(&string_too_long),
        Err(LoginFrameError::Realm(
            wrath_protocol::login::messages::realm_list::RealmListError::RealmStringTooLong {
                field: "name",
                actual: 256,
                maximum: 255
            }
        ))
    ));

    for (id, text) in [
        (
            "S005-COUNT-IMPOSSIBLE",
            include_str!("fixtures/spec_005/count-impossible.hex"),
        ),
        (
            "S005-COUNT-OVER-FEASIBLE",
            include_str!("fixtures/spec_005/count-over-feasible.hex"),
        ),
        (
            "S005-STRING-UNTERMINATED",
            include_str!("fixtures/spec_005/string-unterminated.hex"),
        ),
    ] {
        let bytes = parse_fixture(text);
        assert_server_prefix_is_stable_at_every_split(&bytes);
        assert!(
            matches!(
                decode_server_prefix(&bytes),
                Err(LoginFrameError::Realm(
                    wrath_protocol::login::messages::realm_list::RealmListError::InfeasibleCount { .. }
                ))
            ),
            "{id}"
        );
    }

    let build_short = parse_fixture(include_str!("fixtures/spec_005/build-short.hex"));
    assert_server_prefix_is_stable_at_every_split(&build_short);
    let build_short_result = decode_server_prefix(&build_short);
    assert!(
        matches!(
            &build_short_result,
            Err(LoginFrameError::Realm(
                wrath_protocol::login::messages::realm_list::RealmListError::Read(
                    ReadError::Truncated {
                        offset: 25,
                        needed: 5,
                        remaining: 4
                    }
                )
            ))
        ),
        "{build_short_result:?}"
    );
}

#[test]
fn trailing_fixture_paths_keep_prefix_boundaries_and_exact_errors() {
    for (id, text) in [
        (
            "S001-TRAILING",
            include_str!("fixtures/spec_001/trailing.hex"),
        ),
        (
            "S006-ACCEPT-TRAILING",
            include_str!("fixtures/spec_006/accept-trailing.hex"),
        ),
        (
            "S006-CANCEL-TRAILING",
            include_str!("fixtures/spec_006/cancel-trailing.hex"),
        ),
    ] {
        let bytes = parse_fixture(text);
        assert_client_prefix_is_stable_at_every_split(&bytes);
        let prefix = must(decode_client_prefix(&bytes));
        assert!(
            matches!(
                prefix,
                LoginPrefix::Complete { consumed, .. } if consumed < bytes.len()
            ),
            "{id}"
        );
        assert!(
            matches!(
                decode_client_packet(&bytes),
                Err(LoginFrameError::Read(ReadError::TrailingBytes { .. }))
            ),
            "{id}"
        );
    }

    for (id, text) in [
        (
            "S002-FAIL-TRAILING",
            include_str!("fixtures/spec_002/fail-trailing.hex"),
        ),
        (
            "S003-VERSION-FAIL-PADDED",
            include_str!("fixtures/spec_003/version-fail-padded.hex"),
        ),
        (
            "S004-VERSION-FAIL-PADDED",
            include_str!("fixtures/spec_004/version-fail-padded.hex"),
        ),
    ] {
        let bytes = parse_fixture(text);
        assert_server_prefix_is_stable_at_every_split(&bytes);
        let prefix = must(decode_server_prefix(&bytes));
        assert!(
            matches!(
                prefix,
                LoginPrefix::Complete { consumed, .. } if consumed < bytes.len()
            ),
            "{id}"
        );
        assert!(
            matches!(
                decode_server_packet(&bytes),
                Err(LoginFrameError::Read(ReadError::TrailingBytes { .. }))
            ),
            "{id}"
        );
    }
}

#[test]
fn reviewed_native_proof_boundaries_do_not_guess_padding_or_origin() {
    let logon_then_reconnect =
        parse_fixture(include_str!("fixtures/spec_007/server-two-failures.hex"));
    assert!(matches!(
        decode_server_prefix(&logon_then_reconnect),
        Ok(LoginPrefix::Complete { consumed: 2, .. })
    ));
    assert!(matches!(
        decode_server_packet(&logon_then_reconnect),
        Err(LoginFrameError::Read(ReadError::TrailingBytes {
            offset: 2,
            remaining: 2
        }))
    ));

    let result_four_then_failure =
        parse_fixture(include_str!("fixtures/spec_007/server-four-then-two.hex"));
    assert!(matches!(
        decode_server_prefix(&result_four_then_failure),
        Ok(LoginPrefix::Complete { consumed: 4, .. })
    ));

    let survey_then_accept =
        parse_fixture(include_str!("fixtures/spec_007/client-survey-followed.hex"));
    assert!(matches!(
        decode_client_prefix(&survey_then_accept),
        Ok(LoginPrefix::Complete { consumed: 10, .. })
    ));
    let survey = must(decode_client_prefix(&survey_then_accept));
    assert!(matches!(
        &survey,
        LoginPrefix::Complete {
            message: ClientLoginMessage::CmsgSurveyResult(_),
            consumed: 10
        }
    ));
    if let LoginPrefix::Complete {
        message: ClientLoginMessage::CmsgSurveyResult(report),
        ..
    } = survey
    {
        assert_eq!(report.report(), &[0x32, 0x34]);
        assert_eq!(report.encoded_packet_len(), 10);
    }
    let next = must_some(survey_then_accept.get(10..));
    assert!(matches!(
        decode_client_prefix(next),
        Ok(LoginPrefix::Complete {
            message: ClientLoginMessage::CmsgTransferAccept(_),
            consumed: 1
        })
    ));

    assert!(matches!(
        decode_client_prefix(&[0x01, 0x09]),
        Ok(LoginPrefix::Incomplete { minimum_total }) if minimum_total > 2
    ));
}

#[test]
fn exact_mode_rejects_one_byte_trailing_and_prefix_mode_reports_remaining_packet() {
    let accept = parse_fixture(include_str!("fixtures/spec_006/accept.hex"));
    let mut concatenated = accept;
    concatenated.extend_from_slice(&parse_fixture(include_str!("fixtures/spec_006/cancel.hex")));
    assert!(matches!(
        decode_client_packet(&concatenated),
        Err(LoginFrameError::Read(ReadError::TrailingBytes {
            offset: 1,
            remaining: 1
        }))
    ));
    assert!(matches!(
        decode_client_prefix(&concatenated),
        Ok(LoginPrefix::Complete {
            message: ClientLoginMessage::CmsgTransferAccept(_),
            consumed: 1
        })
    ));

    assert!(matches!(
        decode_client_prefix(&[]),
        Ok(LoginPrefix::Incomplete { minimum_total: 1 })
    ));
    assert!(matches!(
        decode_server_prefix(&[]),
        Ok(LoginPrefix::Incomplete { minimum_total: 1 })
    ));
}

proptest! {
    #[test]
    fn arbitrary_inputs_never_panic_and_incomplete_bounds_advance(bytes in proptest::collection::vec(any::<u8>(), 0..2048)) {
        let client = decode_client_prefix(&bytes);
        if let Ok(LoginPrefix::Incomplete { minimum_total }) = client {
            prop_assert!(minimum_total > bytes.len());
        }
        if let Ok(LoginPrefix::Complete { message, consumed }) = client {
            prop_assert!(consumed > 0);
            prop_assert!(consumed <= bytes.len());
            prop_assert_eq!(message.encoded_packet_len(), consumed);
        }

        let server = decode_server_prefix(&bytes);
        if let Ok(LoginPrefix::Incomplete { minimum_total }) = server {
            prop_assert!(minimum_total > bytes.len());
        }
        if let Ok(LoginPrefix::Complete { message, consumed }) = server {
            prop_assert!(consumed > 0);
            prop_assert!(consumed <= bytes.len());
            prop_assert_eq!(message.encoded_packet_len(), consumed);
        }
    }
}
