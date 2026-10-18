//! Public protocol and crypto-boundary acceptance tests for SPEC-008.

use std::net::Ipv4Addr;

use wrath_protocol::crypto::login::{
    CredentialErrorKind, CredentialField, LoginCryptoError, ServerVerifier,
};
use wrath_protocol::login::messages::challenge_request::{ChallengeMetadata, CmsgChallengeRequest};

fn parse_hex_fixture(text: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16))
        .collect()
}

#[test]
fn crypto_rejected_names_remain_valid_unchanged_login_wire_names() {
    let cases = [
        (
            "S001-LOGON-EMPTY",
            include_str!("fixtures/spec_001/logon-empty.hex"),
            "",
            CredentialErrorKind::Length,
        ),
        (
            "S001-RECONNECT-NUL",
            include_str!("fixtures/spec_001/reconnect-nul.hex"),
            "A\0B",
            CredentialErrorKind::DisallowedCharacter,
        ),
        (
            "S001-RECONNECT-B",
            include_str!("fixtures/spec_001/reconnect-b.hex"),
            "ÉA",
            CredentialErrorKind::DisallowedCharacter,
        ),
    ];

    for (fixture_id, packet_text, expected_name, expected_kind) in cases {
        let packet = parse_hex_fixture(packet_text).unwrap();
        let request = CmsgChallengeRequest::decode_packet(&packet).unwrap();
        assert_eq!(request.data().account_name(), expected_name, "{fixture_id}");
        assert_eq!(request.encode_packet().unwrap(), packet, "{fixture_id}");
        assert!(
            matches!(
                ServerVerifier::from_database(request.data().account_name(), [0; 32], [0; 32]),
                Err(LoginCryptoError::InvalidCredential {
                    field: CredentialField::Username,
                    kind,
                }) if kind == expected_kind
            ),
            "{fixture_id}"
        );
    }

    let packet = parse_hex_fixture(include_str!("fixtures/spec_001/logon-max.hex")).unwrap();
    let request = CmsgChallengeRequest::decode_packet(&packet).unwrap();
    assert_eq!(request.data().account_name().len(), usize::from(u8::MAX));
    assert!(
        request
            .data()
            .account_name()
            .bytes()
            .all(|byte| byte == b'A')
    );
    assert_eq!(request.encode_packet().unwrap(), packet);
    assert!(matches!(
        ServerVerifier::from_database(request.data().account_name(), [0; 32], [0; 32]),
        Err(LoginCryptoError::InvalidCredential {
            field: CredentialField::Username,
            kind: CredentialErrorKind::Length,
        })
    ));
}

#[test]
fn wire_account_spelling_is_not_crypto_normalized() {
    let metadata = ChallengeMetadata {
        platform: [0; 4],
        operating_system: [0; 4],
        locale: [0; 4],
        utc_offset_minutes: 0,
        claimed_ip: Ipv4Addr::UNSPECIFIED,
    };
    let request = CmsgChallengeRequest::logon(metadata, "tEsT".to_owned()).unwrap();
    let packet = request.encode_packet().unwrap();
    let decoded = CmsgChallengeRequest::decode_packet(&packet).unwrap();

    assert_eq!(decoded.data().account_name(), "tEsT");
    assert!(ServerVerifier::from_database("tEsT", [0; 32], [0; 32]).is_ok());
    assert_ne!(decoded.data().account_name(), "TEST");
}
