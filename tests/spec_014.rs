//! Public exact-byte and malformed-input tests for SPEC-014.

use proptest::prelude::*;
use wrath_protocol::codec::ReadError;
use wrath_protocol::compression::{CompressionError, ZlibCompressionLevel, decompress_zlib};
use wrath_protocol::types::WireCString;
use wrath_protocol::world::envelope::EnvelopeError;
use wrath_protocol::world::messages::authentication::{
    AddonKeyData, AddonRecord, AuthAddon, AuthResponseBody, AuthSessionFields, AuthSuccess,
    AuthSystemErrorExtension, AuthenticationError, BannedAddon, CmsgAuthSession, SmsgAddonInfo,
    SmsgAuthChallenge, SmsgAuthResponse,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, CodecStatus, ServerOpcode, resolve_client_opcode, resolve_server_opcode,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in protocol fixtures contain valid hexadecimal octets"
)]
fn parse_hex_fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "test values use explicitly NUL-free raw string bytes"
)]
fn wire_string(bytes: &[u8]) -> WireCString {
    WireCString::try_from_bytes(bytes).unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture-prefix bounds are derived from the fixture lengths under test"
)]
fn prefix(bytes: &[u8], length: usize) -> &[u8] {
    bytes.get(..length).unwrap()
}

#[test]
fn auth_challenge_matches_independent_literal_and_fixed_40_byte_contract() {
    assert_eq!(SmsgAuthChallenge::OPCODE, 0x01EC);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgAuthChallenge::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let fixture = parse_hex_fixture(include_str!("fixtures/spec_014/auth-challenge-40.hex"));
    let decoded = SmsgAuthChallenge::decode_body(&fixture).unwrap();
    assert_eq!(decoded.unknown1(), 1);
    assert_eq!(decoded.server_seed(), 0x1122_3344);
    assert_eq!(decoded.seed().first(), Some(&0xA0));
    assert_eq!(decoded.seed().last(), Some(&0xBF));
    assert_eq!(decoded.encoded_body_len(), 40);
    assert_eq!(decoded.encode_body().unwrap(), fixture);

    let independently_built = SmsgAuthChallenge::new(
        1,
        0x1122_3344,
        [
            0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xAB, 0xAC, 0xAD,
            0xAE, 0xAF, 0xB0, 0xB1, 0xB2, 0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xBB,
            0xBC, 0xBD, 0xBE, 0xBF,
        ],
    );
    assert_eq!(independently_built.encode_body().unwrap(), fixture);
    for length in 0..fixture.len() {
        assert!(SmsgAuthChallenge::decode_body(prefix(&fixture, length)).is_err());
    }
    let mut trailing = fixture;
    trailing.push(0xEE);
    assert!(matches!(
        SmsgAuthChallenge::decode_body(&trailing),
        Err(AuthenticationError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn auth_session_zero_addon_request_preserves_prefix_and_expanded_bytes() {
    assert_eq!(CmsgAuthSession::OPCODE, 0x01ED);
    assert_eq!(
        resolve_client_opcode(ClientOpcode::new(CmsgAuthSession::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let fixture = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-session-zero-addons.hex"
    ));
    let decoded = CmsgAuthSession::decode_body(&fixture, 32).unwrap();
    assert_eq!(decoded.client_build(), 12_340);
    assert_eq!(decoded.login_server_id(), 0x1112_1314);
    assert_eq!(decoded.account().as_bytes(), b"TestUser");
    assert_eq!(decoded.login_server_type(), 0x0102_0304);
    assert_eq!(decoded.client_seed(), 0x2122_2324);
    assert_eq!(decoded.region_id(), 0x3132_3334);
    assert_eq!(decoded.battleground_id(), 0x4142_4344);
    assert_eq!(decoded.realm_id(), 0x5152_5354);
    assert_eq!(decoded.dos_response(), 0x0102_0304_0506_0708);
    assert_eq!(decoded.client_proof().first(), Some(&0x80));
    assert_eq!(decoded.client_proof().last(), Some(&0x93));
    assert!(format!("{decoded:?}").contains("<redacted>"));
    assert!(!format!("{decoded:?}").contains("128, 129"));
    assert_eq!(decoded.addons(), []);
    assert_eq!(decoded.current_time(), 0xAABB_CCDD);

    let prepared = decoded.prepare_body(ZlibCompressionLevel::None).unwrap();
    assert_eq!(prepared.encoded_body_len(), prepared.as_bytes().len());
    assert_eq!(prefix(prepared.as_bytes(), 69), prefix(&fixture, 69));
    let expanded = decompress_zlib(prepared.as_bytes().get(69..).unwrap(), 32).unwrap();
    assert_eq!(expanded, [0, 0, 0, 0, 0xDD, 0xCC, 0xBB, 0xAA]);

    let constructed = CmsgAuthSession::try_from(AuthSessionFields {
        client_build: 12_340,
        login_server_id: 0x1112_1314,
        account: wire_string(b"TestUser"),
        login_server_type: 0x0102_0304,
        client_seed: 0x2122_2324,
        region_id: 0x3132_3334,
        battleground_id: 0x4142_4344,
        realm_id: 0x5152_5354,
        dos_response: 0x0102_0304_0506_0708,
        client_proof: [
            0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8A, 0x8B, 0x8C, 0x8D,
            0x8E, 0x8F, 0x90, 0x91, 0x92, 0x93,
        ],
        addons: Vec::new(),
        current_time: 0xAABB_CCDD,
    })
    .unwrap();
    let constructed = constructed
        .prepare_body(ZlibCompressionLevel::None)
        .unwrap();
    assert_eq!(prefix(constructed.as_bytes(), 69), prefix(&fixture, 69));
    assert_eq!(
        decompress_zlib(constructed.as_bytes().get(69..).unwrap(), 32).unwrap(),
        expanded
    );

    for length in 0..fixture.len() {
        assert!(
            CmsgAuthSession::decode_body(prefix(&fixture, length), 32).is_err(),
            "auth-session prefix {length}"
        );
    }
}

#[test]
fn auth_session_conditional_no_suffix_candidate_is_not_decoded() {
    let fixture = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-session-no-addon-suffix.hex"
    ));
    assert_eq!(fixture.len(), 65);
    assert!(matches!(
        CmsgAuthSession::decode_body(&fixture, 0),
        Err(AuthenticationError::Read(ReadError::Truncated {
            needed: 4,
            remaining: 0,
            ..
        }))
    ));
    for length in 0..fixture.len() {
        assert!(
            CmsgAuthSession::decode_body(prefix(&fixture, length), 32).is_err(),
            "conditional no-suffix candidate prefix {length}"
        );
    }
}

#[test]
fn auth_session_multiple_raw_byte_addons_are_typed_and_prepared_once() {
    let fixture = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-session-two-addons-raw-account.hex"
    ));
    let decoded = CmsgAuthSession::decode_body(&fixture, 64).unwrap();
    assert_eq!(decoded.account().as_bytes(), [b'T', b'e', 0xFF, b's', b't']);
    assert_eq!(decoded.addons().len(), 2);
    let first = decoded.addons().first().unwrap();
    assert_eq!(first.name().as_bytes(), b"Alpha");
    assert_eq!(first.flags(), 0xA1);
    assert_eq!(first.crc_or_unknown(), 0x0102_0304);
    assert_eq!(first.unknown(), 0xA0B0_C0D0);
    let second = decoded.addons().get(1).unwrap();
    assert_eq!(second.name().as_bytes(), [0xFE]);
    assert_eq!(second.flags(), 0xF2);
    assert_eq!(second.crc_or_unknown(), 0x1122_3344);
    assert_eq!(second.unknown(), 0x5566_7788);
    assert_eq!(decoded.current_time(), 0xDEAD_BEEF);

    let prepared = decoded.prepare_body(ZlibCompressionLevel::None).unwrap();
    assert_eq!(prefix(prepared.as_bytes(), 66), prefix(&fixture, 66));
    let expanded = decompress_zlib(prepared.as_bytes().get(66..).unwrap(), 64).unwrap();
    let expected_expanded = [
        2, 0, 0, 0, b'A', b'l', b'p', b'h', b'a', 0, 0xA1, 4, 3, 2, 1, 0xD0, 0xC0, 0xB0, 0xA0,
        0xFE, 0, 0xF2, 0x44, 0x33, 0x22, 0x11, 0x88, 0x77, 0x66, 0x55, 0xEF, 0xBE, 0xAD, 0xDE,
    ];
    assert_eq!(expanded, expected_expanded);

    let constructed = CmsgAuthSession::try_from(AuthSessionFields {
        client_build: 12_340,
        login_server_id: 0x1112_1314,
        account: wire_string(&[b'T', b'e', 0xFF, b's', b't']),
        login_server_type: 0x0102_0304,
        client_seed: 0x2122_2324,
        region_id: 0x3132_3334,
        battleground_id: 0x4142_4344,
        realm_id: 0x5152_5354,
        dos_response: 0x0102_0304_0506_0708,
        client_proof: [
            0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8A, 0x8B, 0x8C, 0x8D,
            0x8E, 0x8F, 0x90, 0x91, 0x92, 0x93,
        ],
        addons: vec![
            AuthAddon::new(wire_string(b"Alpha"), 0xA1, 0x0102_0304, 0xA0B0_C0D0),
            AuthAddon::new(wire_string(&[0xFE]), 0xF2, 0x1122_3344, 0x5566_7788),
        ],
        current_time: 0xDEAD_BEEF,
    })
    .unwrap()
    .prepare_body(ZlibCompressionLevel::None)
    .unwrap();
    assert_eq!(prefix(constructed.as_bytes(), 66), prefix(&fixture, 66));
    assert_eq!(
        decompress_zlib(constructed.as_bytes().get(66..).unwrap(), 64).unwrap(),
        expected_expanded
    );
    for length in 0..fixture.len() {
        assert!(
            CmsgAuthSession::decode_body(prefix(&fixture, length), 64).is_err(),
            "two-addon auth-session prefix {length}"
        );
    }
}

#[test]
fn auth_session_rejects_wrong_build_bad_counts_sizes_and_compressed_boundaries() {
    let wrong_build = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-session-wrong-build.hex"
    ));
    assert!(matches!(
        CmsgAuthSession::decode_body(&wrong_build, 32),
        Err(AuthenticationError::UnsupportedBuild { actual: 12_341 })
    ));
    let constructor = CmsgAuthSession::try_from(AuthSessionFields {
        client_build: 12_341,
        login_server_id: 0,
        account: wire_string(b"x"),
        login_server_type: 0,
        client_seed: 0,
        region_id: 0,
        battleground_id: 0,
        realm_id: 0,
        dos_response: 0,
        client_proof: [0; 20],
        addons: Vec::new(),
        current_time: 0,
    });
    assert!(matches!(
        constructor,
        Err(AuthenticationError::UnsupportedBuild { actual: 12_341 })
    ));

    let truncated = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-session-zlib-truncated.hex"
    ));
    assert!(matches!(
        CmsgAuthSession::decode_body(&truncated, 64),
        Err(AuthenticationError::Envelope(EnvelopeError::Compression(
            CompressionError::IncompleteStream
        )))
    ));
    let trailing = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-session-zlib-trailing.hex"
    ));
    assert!(matches!(
        CmsgAuthSession::decode_body(&trailing, 64),
        Err(AuthenticationError::Envelope(EnvelopeError::Compression(
            CompressionError::TrailingInput { .. }
        )))
    ));
    let mismatch = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-session-addon-size-mismatch.hex"
    ));
    assert!(matches!(
        CmsgAuthSession::decode_body(&mismatch, 64),
        Err(AuthenticationError::ExpandedAddonSizeMismatch {
            declared: 9,
            actual: 8
        })
    ));
    let infeasible = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-session-addon-count-infeasible.hex"
    ));
    assert!(matches!(
        CmsgAuthSession::decode_body(&infeasible, 64),
        Err(AuthenticationError::AuthAddonCountInfeasible {
            count: u32::MAX,
            ..
        })
    ));
    let unterminated = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-session-addon-name-unterminated.hex"
    ));
    assert!(matches!(
        CmsgAuthSession::decode_body(&unterminated, 64),
        Err(AuthenticationError::Read(
            ReadError::MissingTerminator { .. }
        ))
    ));

    let valid = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-session-zero-addons.hex"
    ));
    assert!(matches!(
        CmsgAuthSession::decode_body(&valid, 7),
        Err(AuthenticationError::Envelope(EnvelopeError::Compression(
            CompressionError::OutputLimitExceeded { limit: 7 }
        )))
    ));
    assert!(CmsgAuthSession::decode_body(&valid, 32).is_ok());
}

#[test]
fn auth_session_explicit_zero_size_is_source_backed_and_requires_exact_body() {
    let valid = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-session-zero-addons.hex"
    ));
    let mut zero_without_stream = valid.get(..69).unwrap().to_vec();
    zero_without_stream
        .get_mut(65..69)
        .unwrap()
        .copy_from_slice(&0_u32.to_le_bytes());
    let decoded = CmsgAuthSession::decode_body(&zero_without_stream, 32).unwrap();
    assert_eq!(decoded.addons(), []);
    assert_eq!(decoded.current_time(), 0);
    assert_eq!(
        decoded
            .prepare_body(ZlibCompressionLevel::None)
            .unwrap()
            .as_bytes(),
        zero_without_stream
    );

    let mut zero_with_tail = valid;
    zero_with_tail
        .get_mut(65..69)
        .unwrap()
        .copy_from_slice(&0_u32.to_le_bytes());
    assert!(matches!(
        CmsgAuthSession::decode_body(&zero_with_tail, 32),
        Err(AuthenticationError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn auth_response_result_and_success_shapes_preserve_exact_bytes() {
    assert_eq!(SmsgAuthResponse::OPCODE, 0x01EE);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgAuthResponse::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let ok_result = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-response-ok-result-only.hex"
    ));
    let decoded_ok_result = SmsgAuthResponse::decode_body(&ok_result).unwrap();
    assert_eq!(decoded_ok_result.result(), 0x0C);
    assert_eq!(decoded_ok_result.body(), AuthResponseBody::ResultOnly);
    assert_eq!(decoded_ok_result.encoded_body_len(), 1);
    assert_eq!(decoded_ok_result.encode_body().unwrap(), ok_result);
    assert_eq!(
        SmsgAuthResponse::result_only(0x0C)
            .unwrap()
            .encode_body()
            .unwrap(),
        ok_result
    );

    let ok_tail = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-response-ok-full-tail.hex"
    ));
    let success = AuthSuccess::new(0x0102_0304, 0xA5, 0x1122_3344, 0xE7);
    let decoded_ok_tail = SmsgAuthResponse::decode_body(&ok_tail).unwrap();
    assert_eq!(decoded_ok_tail.body(), AuthResponseBody::Success(success));
    assert_eq!(decoded_ok_tail.encoded_body_len(), 11);
    let constructed_ok_tail =
        SmsgAuthResponse::try_new(0x0C, AuthResponseBody::Success(success)).unwrap();
    assert_eq!(constructed_ok_tail.encode_body().unwrap(), ok_tail);
}

#[test]
fn auth_response_queue_shapes_preserve_raw_fields_and_exact_bytes() {
    let success = AuthSuccess::new(0x0102_0304, 0xA5, 0x1122_3344, 0xE7);
    let queue_short = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-response-wait-queue-short.hex"
    ));
    let decoded_queue_short = SmsgAuthResponse::decode_body(&queue_short).unwrap();
    assert_eq!(decoded_queue_short.result(), 0x1B);
    assert_eq!(
        decoded_queue_short.body(),
        AuthResponseBody::Queue {
            success: None,
            queue_position: 0x5566_7788,
            migration: 0xD3,
        }
    );
    assert_eq!(decoded_queue_short.encoded_body_len(), 6);
    assert_eq!(decoded_queue_short.encode_body().unwrap(), queue_short);
    let constructed_queue_short = SmsgAuthResponse::try_new(
        0x1B,
        AuthResponseBody::Queue {
            success: None,
            queue_position: 0x5566_7788,
            migration: 0xD3,
        },
    )
    .unwrap();
    assert_eq!(constructed_queue_short.encode_body().unwrap(), queue_short);

    let queue_full = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-response-wait-queue-full-tail.hex"
    ));
    let decoded_queue_full = SmsgAuthResponse::decode_body(&queue_full).unwrap();
    assert_eq!(
        decoded_queue_full.body(),
        AuthResponseBody::Queue {
            success: Some(success),
            queue_position: 0x5566_7788,
            migration: 0xD3,
        }
    );
    assert_eq!(decoded_queue_full.encoded_body_len(), 16);
    let constructed_queue_full = SmsgAuthResponse::try_new(
        0x1B,
        AuthResponseBody::Queue {
            success: Some(success),
            queue_position: 0x5566_7788,
            migration: 0xD3,
        },
    )
    .unwrap();
    assert_eq!(constructed_queue_full.encode_body().unwrap(), queue_full);
}

#[test]
fn auth_response_result_only_and_system_extension_shapes_match_literals() {
    let auth_failed = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-response-auth-failed-result-only.hex"
    ));
    let decoded_auth_failed = SmsgAuthResponse::decode_body(&auth_failed).unwrap();
    assert_eq!(decoded_auth_failed.result(), 0x0D);
    assert_eq!(decoded_auth_failed.body(), AuthResponseBody::ResultOnly);
    assert_eq!(decoded_auth_failed.encode_body().unwrap(), auth_failed);
    assert_eq!(
        SmsgAuthResponse::result_only(0x0D)
            .unwrap()
            .encode_body()
            .unwrap(),
        auth_failed
    );

    let system_result = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-response-system-error-result-only.hex"
    ));
    let decoded_system_result = SmsgAuthResponse::decode_body(&system_result).unwrap();
    assert_eq!(decoded_system_result.result(), 0x11);
    assert_eq!(decoded_system_result.body(), AuthResponseBody::ResultOnly);
    assert_eq!(decoded_system_result.encode_body().unwrap(), system_result);
    assert_eq!(
        SmsgAuthResponse::result_only(0x11)
            .unwrap()
            .encode_body()
            .unwrap(),
        system_result
    );

    let system_extension = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-response-system-error-extension.hex"
    ));
    let extension = AuthSystemErrorExtension::new(
        AuthSuccess::new(0xA1A2_A3A4, 0xB5, 0xC1C2_C3C4, 0xD6),
        0xE1E2_E3E4,
        0xF7,
    );
    let decoded_extension = SmsgAuthResponse::decode_body(&system_extension).unwrap();
    assert_eq!(
        decoded_extension.body(),
        AuthResponseBody::SystemErrorExtension(extension)
    );
    assert_eq!(decoded_extension.encoded_body_len(), 16);
    let constructed_extension =
        SmsgAuthResponse::try_new(0x11, AuthResponseBody::SystemErrorExtension(extension)).unwrap();
    assert_eq!(
        constructed_extension.encode_body().unwrap(),
        system_extension
    );

    let unknown = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-response-unknown-result-only.hex"
    ));
    let decoded_unknown = SmsgAuthResponse::decode_body(&unknown).unwrap();
    assert_eq!(decoded_unknown.result(), 0xFE);
    assert_eq!(decoded_unknown.body(), AuthResponseBody::ResultOnly);
    assert_eq!(
        SmsgAuthResponse::result_only(0xFE)
            .unwrap()
            .encode_body()
            .unwrap(),
        unknown
    );
}

#[test]
fn auth_response_prefixes_and_unreviewed_shapes_are_typed_errors() {
    let ok_tail = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-response-ok-full-tail.hex"
    ));
    assert!(SmsgAuthResponse::decode_body(&ok_tail[..1]).is_ok());
    for length in 2..ok_tail.len() {
        assert!(SmsgAuthResponse::decode_body(prefix(&ok_tail, length)).is_err());
    }

    let queue_full = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-response-wait-queue-full-tail.hex"
    ));
    for length in [0, 1, 2, 3, 4, 5, 11, 12, 13, 14, 15] {
        assert!(
            SmsgAuthResponse::decode_body(prefix(&queue_full, length)).is_err(),
            "WAIT_QUEUE prefix {length}"
        );
    }
    assert!(SmsgAuthResponse::decode_body(prefix(&queue_full, 6)).is_ok());
    for length in 7..=10 {
        assert!(matches!(
            SmsgAuthResponse::decode_body(prefix(&queue_full, length)),
            Err(AuthenticationError::Read(ReadError::TrailingBytes { .. }))
        ));
    }

    let system_extension = parse_hex_fixture(include_str!(
        "fixtures/spec_014/auth-response-system-error-extension.hex"
    ));
    assert!(SmsgAuthResponse::decode_body(&system_extension[..1]).is_ok());
    for length in 2..system_extension.len() {
        assert!(SmsgAuthResponse::decode_body(prefix(&system_extension, length)).is_err());
    }

    assert!(matches!(
        SmsgAuthResponse::result_only(0x1B),
        Err(AuthenticationError::InvalidAuthResponseShape { .. })
    ));
    assert!(matches!(
        SmsgAuthResponse::try_new(
            0xFE,
            AuthResponseBody::Success(AuthSuccess::new(0, 0, 0, 0))
        ),
        Err(AuthenticationError::InvalidAuthResponseShape { result: 0xFE, .. })
    ));
    assert!(matches!(
        SmsgAuthResponse::try_new(
            0x0D,
            AuthResponseBody::SystemErrorExtension(AuthSystemErrorExtension::new(
                AuthSuccess::new(0, 0, 0, 0),
                0,
                0,
            )),
        ),
        Err(AuthenticationError::InvalidAuthResponseShape { result: 0x0D, .. })
    ));

    let mut unknown_tail = vec![0xFE, 0xAA];
    assert!(matches!(
        SmsgAuthResponse::decode_body(&unknown_tail),
        Err(AuthenticationError::Read(ReadError::TrailingBytes { .. }))
    ));
    unknown_tail.truncate(1);
    assert!(SmsgAuthResponse::decode_body(&unknown_tail).is_ok());
}

#[test]
fn addon_info_empty_and_contextual_records_match_literals() {
    assert_eq!(SmsgAddonInfo::OPCODE, 0x02EF);
    assert_eq!(
        resolve_server_opcode(ServerOpcode::new(SmsgAddonInfo::OPCODE))
            .unwrap()
            .codec_status(),
        CodecStatus::Implemented
    );
    let empty = parse_hex_fixture(include_str!("fixtures/spec_014/addon-info-no-addons.hex"));
    let decoded_empty = SmsgAddonInfo::decode_body(&empty, 0).unwrap();
    assert_eq!(decoded_empty.addons(), []);
    assert_eq!(decoded_empty.banned_addons(), []);
    assert_eq!(decoded_empty.encoded_body_len().unwrap(), 4);
    assert_eq!(decoded_empty.encode_body().unwrap(), empty);
    assert_eq!(
        SmsgAddonInfo::new(Vec::new(), Vec::new())
            .encode_body()
            .unwrap(),
        empty
    );

    let multiple = parse_hex_fixture(include_str!(
        "fixtures/spec_014/addon-info-contextual-two.hex"
    ));
    let decoded_multiple = SmsgAddonInfo::decode_body(&multiple, 2).unwrap();
    assert_eq!(decoded_multiple.addons().len(), 2);
    assert_eq!(decoded_multiple.addons().first().unwrap().state(), 0x10);
    assert_eq!(decoded_multiple.addons().get(1).unwrap().state(), 0x20);
    assert_eq!(decoded_multiple.banned_addons(), []);
    assert_eq!(decoded_multiple.encode_body().unwrap(), multiple);
    let constructed_multiple = SmsgAddonInfo::new(
        vec![
            AddonRecord::try_new(0x10, 0, None, 0, None).unwrap(),
            AddonRecord::try_new(0x20, 0, None, 0, None).unwrap(),
        ],
        Vec::new(),
    );
    assert_eq!(constructed_multiple.encode_body().unwrap(), multiple);
}

#[test]
fn addon_info_key_selector_branches_match_literals() {
    let selectors = parse_hex_fixture(include_str!(
        "fixtures/spec_014/addon-info-selector-branches.hex"
    ));
    let decoded_selectors = SmsgAddonInfo::decode_body(&selectors, 3).unwrap();
    assert_eq!(decoded_selectors.addons().len(), 3);
    assert_eq!(
        decoded_selectors.addons().get(1).unwrap().uses_key_or_crc(),
        0x80
    );
    assert_eq!(
        decoded_selectors
            .addons()
            .get(1)
            .unwrap()
            .key_data()
            .unwrap()
            .selector(),
        0
    );
    let keyed = decoded_selectors.addons().get(2).unwrap();
    assert_eq!(keyed.uses_key_or_crc(), 1);
    assert_eq!(keyed.key_data().unwrap().selector(), 0xF1);
    assert_eq!(
        keyed.key_data().unwrap().public_key().unwrap().first(),
        Some(&0)
    );
    assert_eq!(
        keyed.key_data().unwrap().public_key().unwrap().last(),
        Some(&0xFF)
    );
    assert_eq!(keyed.key_data().unwrap().update_flag(), 0x5566_7788);
    assert_eq!(keyed.url_selector(), 0xFE);
    assert_eq!(keyed.url().unwrap().as_bytes(), [0xFF, b'w', b'o', b'w']);
    assert_eq!(decoded_selectors.encode_body().unwrap(), selectors);

    let mut key = [0_u8; 256];
    for (index, byte) in key.iter_mut().enumerate() {
        *byte = u8::try_from(index).unwrap();
    }
    let independently_built = SmsgAddonInfo::new(
        vec![
            AddonRecord::try_new(0x10, 0, None, 0, None).unwrap(),
            AddonRecord::try_new(
                0x20,
                0x80,
                Some(AddonKeyData::try_new(0, None, 0x1122_3344).unwrap()),
                0,
                None,
            )
            .unwrap(),
            AddonRecord::try_new(
                0x30,
                1,
                Some(AddonKeyData::try_new(0xF1, Some(key), 0x5566_7788).unwrap()),
                0xFE,
                Some(wire_string(&[0xFF, b'w', b'o', b'w'])),
            )
            .unwrap(),
        ],
        Vec::new(),
    );
    assert_eq!(
        independently_built.encoded_body_len().unwrap(),
        selectors.len()
    );
    assert_eq!(independently_built.encode_body().unwrap(), selectors);
}

#[test]
fn addon_info_empty_and_long_url_branches_match_literals() {
    let empty_url = parse_hex_fixture(include_str!("fixtures/spec_014/addon-info-empty-url.hex"));
    let decoded_empty_url = SmsgAddonInfo::decode_body(&empty_url, 1).unwrap();
    assert_eq!(decoded_empty_url.addons().first().unwrap().state(), 0x42);
    assert_eq!(
        decoded_empty_url
            .addons()
            .first()
            .unwrap()
            .url()
            .unwrap()
            .as_bytes(),
        b""
    );
    assert_eq!(decoded_empty_url.encode_body().unwrap(), empty_url);
    let constructed_empty_url = SmsgAddonInfo::new(
        vec![AddonRecord::try_new(0x42, 0, None, 1, Some(wire_string(b""))).unwrap()],
        Vec::new(),
    );
    assert_eq!(constructed_empty_url.encode_body().unwrap(), empty_url);

    let url_255 = parse_hex_fixture(include_str!("fixtures/spec_014/addon-info-url-255.hex"));
    let decoded_url_255 = SmsgAddonInfo::decode_body(&url_255, 1).unwrap();
    assert_eq!(
        decoded_url_255
            .addons()
            .first()
            .unwrap()
            .url()
            .unwrap()
            .as_bytes()
            .len(),
        255
    );
    assert_eq!(decoded_url_255.encode_body().unwrap(), url_255);
    let constructed_url_255 = SmsgAddonInfo::new(
        vec![AddonRecord::try_new(0xFE, 0, None, 0x80, Some(wire_string(&[0x41; 255]))).unwrap()],
        Vec::new(),
    );
    assert_eq!(constructed_url_255.encode_body().unwrap(), url_255);
    for length in 0..url_255.len() {
        assert!(
            SmsgAddonInfo::decode_body(prefix(&url_255, length), 1).is_err(),
            "255-byte URL fixture prefix {length}"
        );
    }
}

#[test]
fn addon_info_banned_records_match_literal() {
    let banned = parse_hex_fixture(include_str!("fixtures/spec_014/addon-info-banned-one.hex"));
    let decoded_banned = SmsgAddonInfo::decode_body(&banned, 0).unwrap();
    assert_eq!(decoded_banned.banned_addons().len(), 1);
    let record = decoded_banned.banned_addons().first().unwrap();
    assert_eq!(record.id(), 0x0102_0304);
    assert_eq!(record.name_hash().first(), Some(&0));
    assert_eq!(record.name_hash().last(), Some(&0x0F));
    assert_eq!(record.version_hash().first(), Some(&0x10));
    assert_eq!(record.version_hash().last(), Some(&0x1F));
    assert_eq!(record.timestamp(), 0x5566_7788);
    assert_eq!(record.status(), 0xAABB_CCDD);
    assert_eq!(decoded_banned.encode_body().unwrap(), banned);
    let independently_banned = SmsgAddonInfo::new(
        Vec::new(),
        vec![BannedAddon::new(
            0x0102_0304,
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
            [
                16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
            ],
            0x5566_7788,
            0xAABB_CCDD,
        )],
    );
    assert_eq!(independently_banned.encoded_body_len().unwrap(), 48);
    assert_eq!(independently_banned.encode_body().unwrap(), banned);
    for length in 0..banned.len() {
        assert!(
            SmsgAddonInfo::decode_body(prefix(&banned, length), 0).is_err(),
            "banned-addon fixture prefix {length}"
        );
    }
}

#[test]
fn addon_info_count_feasibility_context_mismatch_truncation_and_selector_errors() {
    let context_infeasible = parse_hex_fixture(include_str!(
        "fixtures/spec_014/addon-info-context-count-infeasible.hex"
    ));
    assert!(matches!(
        SmsgAddonInfo::decode_body(&context_infeasible, 1),
        Err(AuthenticationError::ContextualAddonCountInfeasible {
            expected_addon_count: 1,
            ..
        })
    ));
    let banned_infeasible = parse_hex_fixture(include_str!(
        "fixtures/spec_014/addon-info-banned-count-infeasible.hex"
    ));
    assert!(matches!(
        SmsgAddonInfo::decode_body(&banned_infeasible, 0),
        Err(AuthenticationError::BannedAddonCountInfeasible {
            count: 2,
            remaining: 0,
        })
    ));
    assert!(matches!(
        SmsgAddonInfo::decode_body(&[0xFF, 0xFF, 0xFF, 0xFF], 0),
        Err(AuthenticationError::BannedAddonCountInfeasible {
            count: u32::MAX,
            remaining: 0,
        })
    ));
    let multiple = parse_hex_fixture(include_str!(
        "fixtures/spec_014/addon-info-contextual-two.hex"
    ));
    assert!(SmsgAddonInfo::decode_body(&multiple, 1).is_err());
    assert!(SmsgAddonInfo::decode_body(&multiple, 2).is_ok());
    for length in 0..multiple.len() {
        assert!(
            SmsgAddonInfo::decode_body(prefix(&multiple, length), 2).is_err(),
            "addon-info prefix {length}"
        );
    }
    let selectors = parse_hex_fixture(include_str!(
        "fixtures/spec_014/addon-info-selector-branches.hex"
    ));
    for length in 0..selectors.len() {
        assert!(
            SmsgAddonInfo::decode_body(prefix(&selectors, length), 3).is_err(),
            "conditional addon-info prefix {length}"
        );
    }
    let mut trailing = multiple;
    trailing.push(0xAA);
    assert!(matches!(
        SmsgAddonInfo::decode_body(&trailing, 2),
        Err(AuthenticationError::Read(ReadError::TrailingBytes { .. }))
    ));
    assert!(matches!(
        AddonKeyData::try_new(0, Some([0; 256]), 0),
        Err(AuthenticationError::AddonSelectorMismatch { .. })
    ));
    assert!(matches!(
        AddonRecord::try_new(
            1,
            0,
            Some(AddonKeyData::try_new(0, None, 0).unwrap()),
            0,
            None
        ),
        Err(AuthenticationError::AddonSelectorMismatch { .. })
    ));
    assert!(matches!(
        AddonRecord::try_new(1, 0, None, 0x80, None),
        Err(AuthenticationError::AddonSelectorMismatch { .. })
    ));
}

#[test]
fn addon_urls_have_no_unreviewed_local_limit_and_raw_selectors_survive() {
    let url = vec![0xA5; 256];
    let message = SmsgAddonInfo::new(
        vec![AddonRecord::try_new(0xFE, 0, None, 0x80, Some(wire_string(&url))).unwrap()],
        Vec::new(),
    );
    let encoded = message.encode_body().unwrap();
    let decoded = SmsgAddonInfo::decode_body(&encoded, 1).unwrap();
    assert_eq!(decoded.addons().first().unwrap().url_selector(), 0x80);
    assert_eq!(
        decoded.addons().first().unwrap().url().unwrap().as_bytes(),
        url
    );
    assert_eq!(decoded.encode_body().unwrap(), encoded);
}

proptest! {
    #[test]
    fn arbitrary_bytes_do_not_panic_in_spec_014_decoders(
        bytes in prop::collection::vec(any::<u8>(), 0..400),
        addon_count in 0_usize..40,
        output_limit in 0_usize..400,
    ) {
        let _challenge_result = SmsgAuthChallenge::decode_body(&bytes);
        let _session_result = CmsgAuthSession::decode_body(&bytes, output_limit);
        let _response_result = SmsgAuthResponse::decode_body(&bytes);
        let _addon_result = SmsgAddonInfo::decode_body(&bytes, addon_count);
    }

    #[test]
    fn auth_challenge_exact_round_trip_preserves_all_raw_words(
        unknown1 in any::<u32>(),
        server_seed in any::<u32>(),
        seed in prop::array::uniform32(any::<u8>()),
    ) {
        let value = SmsgAuthChallenge::new(unknown1, server_seed, seed);
        let bytes = value.encode_body().unwrap();
        prop_assert_eq!(bytes.len(), 40);
        prop_assert_eq!(SmsgAuthChallenge::decode_body(&bytes).unwrap(), value);
    }

    #[test]
    fn structured_auth_sessions_round_trip_with_variable_addon_records(
        login_server_id in any::<u32>(),
        login_server_type in any::<u32>(),
        client_seed in any::<u32>(),
        region_id in any::<u32>(),
        battleground_id in any::<u32>(),
        realm_id in any::<u32>(),
        dos_response in any::<u64>(),
        proof in prop::array::uniform20(any::<u8>()),
        addon_inputs in prop::collection::vec(
            (
                prop::collection::vec(1_u8..=u8::MAX, 0..8),
                any::<u8>(),
                any::<u32>(),
                any::<u32>(),
            ),
            0..4,
        ),
        current_time in any::<u32>(),
    ) {
        let addons = addon_inputs
            .into_iter()
            .map(|(name, flags, first, second)| {
                AuthAddon::new(wire_string(&name), flags, first, second)
            })
            .collect();
        let value = CmsgAuthSession::try_from(AuthSessionFields {
            client_build: 12_340,
            login_server_id,
            account: wire_string(b"PropertyAccount"),
            login_server_type,
            client_seed,
            region_id,
            battleground_id,
            realm_id,
            dos_response,
            client_proof: proof,
            addons,
            current_time,
        })
        .unwrap();
        let prepared = value.prepare_body(ZlibCompressionLevel::Default).unwrap();
        prop_assert_eq!(
            CmsgAuthSession::decode_body(prepared.as_bytes(), 128).unwrap(),
            value
        );
    }
}
