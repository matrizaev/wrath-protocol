//! Public codec acceptance tests for SPEC-004 reconnect replies and proofs.

use proptest::prelude::any;
use proptest::test_runner::TestCaseError;
use proptest::{prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::login::messages::logon_proof::TelemetryKey;
use wrath_protocol::login::messages::reconnect::{
    CmsgReconnectProof, ReconnectError, SmsgReconnectChallengeReply, SmsgReconnectProofReply,
};
use wrath_protocol::login::messages::{LoginFailure, LoginResult};

fn fixture(text: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16))
        .collect()
}

fn sequence<const N: usize>(first: u8) -> [u8; N] {
    let mut bytes = [0; N];
    for (byte, value) in bytes.iter_mut().zip(first..) {
        *byte = value;
    }
    bytes
}

fn telemetry_keys() -> Vec<TelemetryKey> {
    vec![
        TelemetryKey::new(
            0x1122,
            0x3344_5566,
            [0xa0, 0xa1, 0xa2, 0xa3],
            sequence(0x80),
        ),
        TelemetryKey::new(
            0xbeef,
            0x0102_0304,
            [0xd0, 0xd1, 0xd2, 0xd3],
            sequence(0xa0),
        ),
    ]
}

fn proof_with_keys(keys: Vec<TelemetryKey>) -> Result<CmsgReconnectProof, ReconnectError> {
    CmsgReconnectProof::try_new(sequence(0x10), sequence(0x20), sequence(0x40), keys)
}

fn assert_every_prefix_fails<T>(
    packet: &[u8],
    decode: impl Fn(&[u8]) -> Result<T, ReconnectError>,
) {
    for prefix_length in 0..packet.len() {
        assert!(
            packet
                .get(..prefix_length)
                .is_some_and(|prefix| decode(prefix).is_err()),
            "prefix {prefix_length}"
        );
    }
}

#[test]
fn reconnect_challenge_success_matches_literal_and_all_prefixes()
-> Result<(), Box<dyn std::error::Error>> {
    let bytes = fixture(include_str!("fixtures/spec_004/challenge-success.hex"))?;
    let expected = SmsgReconnectChallengeReply::Success {
        challenge: sequence(0x10),
        checksum_salt: sequence(0x30),
    };
    let decoded = SmsgReconnectChallengeReply::decode_packet(&bytes)?;
    assert_eq!(decoded, expected);
    assert_eq!(decoded.result(), LoginResult::SUCCESS);
    assert_eq!(decoded.opcode(), 0x02);
    assert_eq!(decoded.encoded_packet_len(), 34);
    assert_eq!(expected.encode_packet()?, bytes);
    assert_every_prefix_fails(&bytes, SmsgReconnectChallengeReply::decode_packet);

    let mut trailing = bytes;
    trailing.push(0);
    assert!(matches!(
        SmsgReconnectChallengeReply::decode_packet(&trailing),
        Err(ReconnectError::Read(ReadError::TrailingBytes {
            offset: 34,
            remaining: 1,
        }))
    ));
    Ok(())
}

#[test]
fn reconnect_challenge_failures_preserve_all_raw_nonzero_results()
-> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        (
            "03",
            include_str!("fixtures/spec_004/challenge-fail-03.hex"),
        ),
        (
            "09",
            include_str!("fixtures/spec_004/challenge-fail-09.hex"),
        ),
        (
            "19",
            include_str!("fixtures/spec_004/challenge-fail-19.hex"),
        ),
        (
            "ff",
            include_str!("fixtures/spec_004/challenge-fail-ff.hex"),
        ),
    ];
    for (label, text) in cases {
        let bytes = fixture(text)?;
        let result = u8::from_str_radix(label, 16)?;
        let expected =
            SmsgReconnectChallengeReply::Failure(LoginFailure::try_from(LoginResult::new(result))?);
        let decoded = SmsgReconnectChallengeReply::decode_packet(&bytes)?;
        assert_eq!(decoded, expected, "result {label}");
        assert_eq!(decoded.result().value(), result, "result {label}");
        assert_eq!(decoded.encoded_packet_len(), 2, "result {label}");
        assert_eq!(decoded.encode_packet()?, bytes, "result {label}");
        assert_every_prefix_fails(&bytes, SmsgReconnectChallengeReply::decode_packet);
    }
    let mut extra = fixture(include_str!("fixtures/spec_004/challenge-fail-ff.hex"))?;
    extra.push(0);
    assert!(matches!(
        SmsgReconnectChallengeReply::decode_packet(&extra),
        Err(ReconnectError::Read(ReadError::TrailingBytes {
            offset: 2,
            remaining: 1,
        }))
    ));
    Ok(())
}

#[test]
fn reconnect_client_proof_zero_and_two_keys_match_independent_packets()
-> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        (
            "L004-PROOF-ZERO",
            include_str!("fixtures/spec_004/proof-zero.hex"),
            Vec::new(),
            58,
        ),
        (
            "L004-PROOF-TWO",
            include_str!("fixtures/spec_004/proof-two.hex"),
            telemetry_keys(),
            118,
        ),
    ];
    for (label, text, keys, packet_length) in cases {
        let bytes = fixture(text)?;
        let expected = proof_with_keys(keys)?;
        let decoded = CmsgReconnectProof::decode_packet(&bytes)?;
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.challenge(), &sequence::<16>(0x10), "{label}");
        assert_eq!(decoded.proof(), &sequence::<20>(0x20), "{label}");
        assert_eq!(decoded.checksum(), &sequence::<20>(0x40), "{label}");
        assert_eq!(decoded.opcode(), 0x03, "{label}");
        assert_eq!(decoded.encoded_packet_len(), packet_length, "{label}");
        assert_eq!(decoded.encode_packet()?, bytes, "{label}");
        assert_every_prefix_fails(&bytes, CmsgReconnectProof::decode_packet);
    }
    let two = CmsgReconnectProof::decode_packet(&fixture(include_str!(
        "fixtures/spec_004/proof-two.hex"
    ))?)?;
    assert_eq!(two.telemetry_count(), 2);
    assert_eq!(two.telemetry_keys(), telemetry_keys());

    let mut trailing = fixture(include_str!("fixtures/spec_004/proof-zero.hex"))?;
    trailing.push(0);
    assert!(matches!(
        CmsgReconnectProof::decode_packet(&trailing),
        Err(ReconnectError::Read(ReadError::TrailingBytes {
            offset: 58,
            remaining: 1,
        }))
    ));
    Ok(())
}

#[test]
fn reconnect_client_proof_maximum_key_count_matches_literal()
-> Result<(), Box<dyn std::error::Error>> {
    let bytes = fixture(include_str!("fixtures/spec_004/proof-max.hex"))?;
    let key = telemetry_keys()[0];
    let expected = proof_with_keys(vec![key; usize::from(u8::MAX)])?;
    let decoded = CmsgReconnectProof::decode_packet(&bytes)?;
    assert_eq!(decoded, expected);
    assert_eq!(decoded.telemetry_count(), u8::MAX);
    assert_eq!(decoded.telemetry_keys().len(), usize::from(u8::MAX));
    assert_eq!(decoded.encoded_packet_len(), 7708);
    assert_eq!(decoded.encode_packet()?, bytes);
    assert_every_prefix_fails(&bytes, CmsgReconnectProof::decode_packet);
    Ok(())
}

#[test]
fn reconnect_client_proof_rejects_256_keys_and_short_counted_records()
-> Result<(), Box<dyn std::error::Error>> {
    let too_many = proof_with_keys(vec![telemetry_keys()[0]; 256]);
    assert!(matches!(
        too_many,
        Err(ReconnectError::TooManyKeys {
            actual: 256,
            maximum: 255,
        })
    ));

    let short = fixture(include_str!("fixtures/spec_004/proof-keys-short.hex"))?;
    assert!(matches!(
        CmsgReconnectProof::decode_packet(&short),
        Err(ReconnectError::Read(ReadError::Truncated {
            offset: 58,
            needed: 60,
            remaining: 30,
        }))
    ));
    let mut count_overflow = fixture(include_str!("fixtures/spec_004/proof-zero.hex"))?;
    if let Some(count) = count_overflow.get_mut(57) {
        *count = u8::MAX;
    }
    assert!(matches!(
        CmsgReconnectProof::decode_packet(&count_overflow),
        Err(ReconnectError::Read(ReadError::Truncated {
            offset: 58,
            needed: 7650,
            remaining: 0,
        }))
    ));
    Ok(())
}

#[test]
fn reconnect_server_proof_success_and_failures_have_distinct_native_shapes()
-> Result<(), Box<dyn std::error::Error>> {
    let success_bytes = fixture(include_str!("fixtures/spec_004/server-success.hex"))?;
    let success = SmsgReconnectProofReply::Success { flags: 0xabcd };
    let decoded_success = SmsgReconnectProofReply::decode_packet(&success_bytes)?;
    assert_eq!(decoded_success, success);
    assert_eq!(decoded_success.result(), LoginResult::SUCCESS);
    assert_eq!(decoded_success.opcode(), 0x03);
    assert_eq!(decoded_success.encoded_packet_len(), 4);
    assert_eq!(success.encode_packet()?, success_bytes);
    assert_every_prefix_fails(&success_bytes, SmsgReconnectProofReply::decode_packet);
    let mut success_trailing = success_bytes;
    success_trailing.push(0);
    assert!(matches!(
        SmsgReconnectProofReply::decode_packet(&success_trailing),
        Err(ReconnectError::Read(ReadError::TrailingBytes {
            offset: 4,
            remaining: 1,
        }))
    ));

    let cases = [
        ("03", include_str!("fixtures/spec_004/server-fail-03.hex")),
        ("04", include_str!("fixtures/spec_004/server-fail-04.hex")),
        ("09", include_str!("fixtures/spec_004/server-fail-09.hex")),
        ("19", include_str!("fixtures/spec_004/server-fail-19.hex")),
        ("ff", include_str!("fixtures/spec_004/server-fail-ff.hex")),
    ];
    for (label, text) in cases {
        let bytes = fixture(text)?;
        let result = u8::from_str_radix(label, 16)?;
        let expected =
            SmsgReconnectProofReply::Failure(LoginFailure::try_from(LoginResult::new(result))?);
        let decoded = SmsgReconnectProofReply::decode_packet(&bytes)?;
        assert_eq!(decoded, expected, "result {label}");
        assert_eq!(decoded.result().value(), result, "result {label}");
        assert_eq!(decoded.encoded_packet_len(), 2, "result {label}");
        assert_eq!(decoded.encode_packet()?, bytes, "result {label}");
        assert_every_prefix_fails(&bytes, SmsgReconnectProofReply::decode_packet);
    }

    let success_short = fixture(include_str!("fixtures/spec_004/server-success-short.hex"))?;
    assert!(matches!(
        SmsgReconnectProofReply::decode_packet(&success_short),
        Err(ReconnectError::Read(ReadError::Truncated {
            offset: 2,
            needed: 2,
            remaining: 0,
        }))
    ));
    Ok(())
}

#[test]
fn native_unpadded_version_failure_is_complete_and_legacy_padding_trails()
-> Result<(), Box<dyn std::error::Error>> {
    let native = fixture(include_str!("fixtures/spec_004/version-fail-native.hex"))?;
    let reply = SmsgReconnectProofReply::decode_packet(&native)?;
    assert_eq!(reply.result().value(), 0x09);
    assert_eq!(reply.encoded_packet_len(), 2);
    assert_eq!(reply.encode_packet()?, native);

    let padded = fixture(include_str!("fixtures/spec_004/version-fail-padded.hex"))?;
    assert!(matches!(
        SmsgReconnectProofReply::decode_packet(&padded),
        Err(ReconnectError::Read(ReadError::TrailingBytes {
            offset: 2,
            remaining: 2,
        }))
    ));
    Ok(())
}

#[test]
fn reconnect_codecs_reject_wrong_opcode_and_opposite_layout()
-> Result<(), Box<dyn std::error::Error>> {
    assert!(matches!(
        SmsgReconnectChallengeReply::decode_packet(&[0x03, 0x00]),
        Err(ReconnectError::UnexpectedOpcode { actual: 0x03 })
    ));
    assert!(matches!(
        CmsgReconnectProof::decode_packet(&[0x02]),
        Err(ReconnectError::UnexpectedOpcode { actual: 0x02 })
    ));
    let server_success = fixture(include_str!("fixtures/spec_004/server-success.hex"))?;
    assert!(matches!(
        CmsgReconnectProof::decode_packet(&server_success),
        Err(ReconnectError::Read(ReadError::Truncated { .. }))
    ));
    let client_proof = fixture(include_str!("fixtures/spec_004/proof-zero.hex"))?;
    assert!(matches!(
        SmsgReconnectProofReply::decode_packet(&client_proof),
        Err(ReconnectError::Read(ReadError::TrailingBytes { .. }))
    ));
    Ok(())
}

#[test]
fn reconnect_debug_output_redacts_proof_material() -> Result<(), Box<dyn std::error::Error>> {
    let proof = proof_with_keys(telemetry_keys())?;
    let formatted = format!("{proof:?}");
    assert!(!formatted.contains("10, 17, 18"));
    assert!(!formatted.contains("32, 33, 34"));
    assert!(!formatted.contains("64, 65, 66"));
    assert!(!formatted.contains("160, 161, 162"));
    assert!(formatted.contains("REDACTED"));

    let challenge = SmsgReconnectChallengeReply::Success {
        challenge: sequence(0x10),
        checksum_salt: sequence(0x30),
    };
    let challenge_debug = format!("{challenge:?}");
    assert!(challenge_debug.contains("REDACTED"));
    Ok(())
}

proptest! {
    #[test]
    fn arbitrary_reconnect_packets_never_panic_and_successes_reencode(input in proptest::collection::vec(any::<u8>(), 0..10000)) {
        if let Ok(decoded) = SmsgReconnectChallengeReply::decode_packet(&input) {
            let encoded = decoded.encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.as_slice(), input.as_slice());
            prop_assert_eq!(decoded.encoded_packet_len(), input.len());
        }
        if let Ok(decoded) = CmsgReconnectProof::decode_packet(&input) {
            let encoded = decoded.encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.as_slice(), input.as_slice());
            prop_assert_eq!(decoded.encoded_packet_len(), input.len());
        }
        if let Ok(decoded) = SmsgReconnectProofReply::decode_packet(&input) {
            let encoded = decoded.encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.as_slice(), input.as_slice());
            prop_assert_eq!(decoded.encoded_packet_len(), input.len());
        }
    }

    #[test]
    fn every_wire_telemetry_count_round_trips(count in any::<u8>()) {
        let keys = vec![telemetry_keys()[0]; usize::from(count)];
        let proof = proof_with_keys(keys)?;
        let bytes = proof.encode_packet().map_err(|error| TestCaseError::fail(error.to_string()))?;
        let expected_len = usize::from(count)
            .checked_mul(30)
            .and_then(|length| length.checked_add(58));
        prop_assert_eq!(Some(bytes.len()), expected_len);
        let decoded = CmsgReconnectProof::decode_packet(&bytes)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;
        prop_assert_eq!(decoded.telemetry_count(), count);
        prop_assert_eq!(decoded, proof);
    }
}
