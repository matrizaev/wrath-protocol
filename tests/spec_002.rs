//! Public codec acceptance tests for SPEC-002 logon challenge replies.

use proptest::prelude::any;
use proptest::test_runner::TestCaseError;
use proptest::{prop_assert, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::login::messages::logon_challenge_reply::{
    LogonChallengeError, LogonChallengeSuccess, MatrixChallenge, PinChallenge, SecurityChallenge,
    SmsgLogonChallengeReply,
};
use wrath_protocol::login::messages::{LoginFailure, LoginResult, LoginResultError};

fn parse_hex_fixture(text: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16))
        .collect()
}

fn fixture(text: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    parse_hex_fixture(text)
}

fn sequence_bytes<const N: usize>(first: u8) -> Option<[u8; N]> {
    let mut bytes = [0; N];
    for (index, byte) in bytes.iter_mut().enumerate() {
        let offset = u8::try_from(index).ok()?;
        *byte = first.checked_add(offset)?;
    }
    Some(bytes)
}

fn has_sequence(bytes: &[u8], first: u8) -> bool {
    bytes.iter().enumerate().all(|(index, byte)| {
        u8::try_from(index)
            .ok()
            .and_then(|offset| first.checked_add(offset))
            .is_some_and(|expected| *byte == expected)
    })
}

fn standard_security(mask: u8) -> Option<SecurityChallenge> {
    let pin = if mask & 0x01 != 0 {
        Some(PinChallenge::new(0x1122_3344, sequence_bytes::<16>(0x50)?))
    } else {
        None
    };
    let matrix = if mask & 0x02 != 0 {
        Some(MatrixChallenge::try_new(3, 5, 2, 7, 0x0807_0605_0403_0201).ok()?)
    } else {
        None
    };
    let authenticator = (mask & 0x04 != 0).then_some(1);
    SecurityChallenge::try_new(pin, matrix, authenticator, mask & 0xf8).ok()
}

fn success_with_parameters(
    generator: Vec<u8>,
    large_safe_prime: Vec<u8>,
    security: SecurityChallenge,
) -> Option<LogonChallengeSuccess> {
    LogonChallengeSuccess::try_new(
        sequence_bytes::<32>(0)?,
        generator,
        large_safe_prime,
        sequence_bytes::<32>(0x20)?,
        sequence_bytes::<16>(0x40)?,
        security,
    )
    .ok()
}

fn standard_success(mask: u8) -> Option<LogonChallengeSuccess> {
    let prime = fixture(include_str!("fixtures/spec_008/prime.hex")).ok()?;
    success_with_parameters(vec![0x07], prime, standard_security(mask)?)
}

fn assert_standard_fields(
    success: &LogonChallengeSuccess,
    mask: u8,
) -> Result<(), std::num::ParseIntError> {
    let prime = fixture(include_str!("fixtures/spec_008/prime.hex"))?;
    assert!(has_sequence(success.server_public_key(), 0));
    assert_eq!(success.generator(), &[0x07]);
    assert_eq!(success.generator_count(), 1);
    assert_eq!(success.large_safe_prime(), prime);
    assert_eq!(success.prime_count(), 32);
    assert!(has_sequence(success.salt(), 0x20));
    assert!(has_sequence(success.crc_salt(), 0x40));
    assert_eq!(success.security().raw_mask(), mask);

    let security = success.security();
    assert_eq!(security.pin().is_some(), mask & 0x01 != 0);
    assert_eq!(security.matrix().is_some(), mask & 0x02 != 0);
    assert_eq!(
        security.authenticator_required().is_some(),
        mask & 0x04 != 0
    );
    if let Some(pin) = security.pin() {
        assert_eq!(pin.grid_seed(), 0x1122_3344);
        assert!(has_sequence(pin.salt(), 0x50));
    }
    if let Some(matrix) = security.matrix() {
        assert_eq!(matrix.width(), 3);
        assert_eq!(matrix.height(), 5);
        assert_eq!(matrix.digit_count(), 2);
        assert_eq!(matrix.challenge_count(), 7);
        assert_eq!(matrix.seed(), 0x0807_0605_0403_0201);
    }
    if mask & 0x04 != 0 {
        assert_eq!(security.authenticator_required(), Some(1));
    }
    Ok(())
}

#[test]
fn all_eight_independent_security_masks_read_write_and_match_exact_lengths() {
    let cases = [
        (
            "CHALLENGE-MASK-0",
            include_str!("fixtures/spec_002/mask-0.hex"),
            119,
        ),
        (
            "CHALLENGE-MASK-1",
            include_str!("fixtures/spec_002/mask-1.hex"),
            139,
        ),
        (
            "CHALLENGE-MASK-2",
            include_str!("fixtures/spec_002/mask-2.hex"),
            131,
        ),
        (
            "CHALLENGE-MASK-3",
            include_str!("fixtures/spec_002/mask-3.hex"),
            151,
        ),
        (
            "CHALLENGE-MASK-4",
            include_str!("fixtures/spec_002/mask-4.hex"),
            120,
        ),
        (
            "CHALLENGE-MASK-5",
            include_str!("fixtures/spec_002/mask-5.hex"),
            140,
        ),
        (
            "CHALLENGE-MASK-6",
            include_str!("fixtures/spec_002/mask-6.hex"),
            132,
        ),
        (
            "CHALLENGE-MASK-7",
            include_str!("fixtures/spec_002/mask-7.hex"),
            152,
        ),
    ];

    for (mask, (fixture_id, text, expected_length)) in cases.into_iter().enumerate() {
        let mask = u8::try_from(mask).unwrap();
        let bytes = fixture(text).unwrap();
        assert_eq!(bytes.len(), expected_length, "{fixture_id}");
        let decoded = SmsgLogonChallengeReply::decode_packet(&bytes).unwrap();
        assert_eq!(decoded.opcode(), 0x00, "{fixture_id}");
        assert_eq!(
            decoded.encoded_packet_len(),
            expected_length,
            "{fixture_id}"
        );
        let SmsgLogonChallengeReply::Success(success) = decoded else {
            panic!("{fixture_id} must decode as success");
        };
        assert_standard_fields(&success, mask).unwrap();

        let constructed = SmsgLogonChallengeReply::Success(standard_success(mask).unwrap());
        assert_eq!(
            constructed.encoded_packet_len(),
            expected_length,
            "{fixture_id}"
        );
        assert_eq!(constructed.encode_packet().unwrap(), bytes, "{fixture_id}");
    }
}

#[test]
fn failure_results_are_raw_three_byte_packets_and_result_19_is_supported() {
    let cases = [
        (
            "CHALLENGE-FAIL-BANNED",
            include_str!("fixtures/spec_002/fail-banned.hex"),
            0x03,
        ),
        (
            "CHALLENGE-FAIL-ACCOUNT",
            include_str!("fixtures/spec_002/fail-account.hex"),
            0x04,
        ),
        (
            "CHALLENGE-FAIL-BUSY",
            include_str!("fixtures/spec_002/fail-busy.hex"),
            0x08,
        ),
        (
            "CHALLENGE-FAIL-VERSION",
            include_str!("fixtures/spec_002/fail-version.hex"),
            0x09,
        ),
        (
            "CHALLENGE-FAIL-LOCKED",
            include_str!("fixtures/spec_002/fail-locked.hex"),
            0x10,
        ),
        (
            "CHALLENGE-FAIL-UNLOCKABLE",
            include_str!("fixtures/spec_002/fail-unlockable.hex"),
            0x19,
        ),
        (
            "L002-FAILURE-01",
            include_str!("fixtures/spec_002/failure-01.hex"),
            0x01,
        ),
        (
            "L002-FAILURE-11",
            include_str!("fixtures/spec_002/failure-11.hex"),
            0x11,
        ),
        (
            "L002-FAILURE-12",
            include_str!("fixtures/spec_002/failure-12.hex"),
            0x12,
        ),
        (
            "L002-FAILURE-16",
            include_str!("fixtures/spec_002/failure-16.hex"),
            0x16,
        ),
        (
            "L002-FAILURE-17",
            include_str!("fixtures/spec_002/failure-17.hex"),
            0x17,
        ),
        (
            "L002-FAILURE-18",
            include_str!("fixtures/spec_002/failure-18.hex"),
            0x18,
        ),
        (
            "L002-FAILURE-20",
            include_str!("fixtures/spec_002/failure-20.hex"),
            0x20,
        ),
        (
            "L002-FAILURE-21",
            include_str!("fixtures/spec_002/failure-21.hex"),
            0x21,
        ),
        (
            "L002-FAILURE-FF",
            include_str!("fixtures/spec_002/failure-ff.hex"),
            0xff,
        ),
    ];

    for (fixture_id, text, result) in cases {
        let bytes = fixture(text).unwrap();
        assert_eq!(bytes.len(), 3, "{fixture_id}");
        assert_eq!(bytes[0], 0x00, "{fixture_id} opcode");
        assert_eq!(bytes[1], 0x00, "{fixture_id} reserved");
        assert_eq!(bytes[2], result, "{fixture_id} result");
        let decoded = SmsgLogonChallengeReply::decode_packet(&bytes).unwrap();
        assert_eq!(
            decoded,
            SmsgLogonChallengeReply::Failure(
                LoginFailure::try_from(LoginResult::from(result)).unwrap()
            ),
            "{fixture_id}"
        );
        assert_eq!(decoded.encoded_packet_len(), 3, "{fixture_id}");
        assert_eq!(decoded.encode_packet().unwrap(), bytes, "{fixture_id}");
    }
}

#[test]
fn every_nonzero_result_octet_selects_failure_without_tail() {
    for result in u8::MIN..=u8::MAX {
        if result == 0 {
            continue;
        }
        let mut bytes = fixture(include_str!("fixtures/spec_002/failure-ff.hex")).unwrap();
        bytes[2] = result;
        let decoded = SmsgLogonChallengeReply::decode_packet(&bytes).unwrap();
        let SmsgLogonChallengeReply::Failure(failure) = decoded else {
            panic!("nonzero result must select failure");
        };
        assert_eq!(failure.value(), result);
        assert_eq!(
            SmsgLogonChallengeReply::Failure(failure)
                .encode_packet()
                .unwrap(),
            bytes
        );
    }
}

#[test]
fn reserved_opcode_and_trailing_bytes_fail_with_typed_errors() {
    let reserved = fixture(include_str!("fixtures/spec_002/reserved-nonzero.hex")).unwrap();
    assert!(matches!(
        SmsgLogonChallengeReply::decode_packet(&reserved),
        Err(LogonChallengeError::InvalidReserved { actual: 1 })
    ));

    let mut wrong_opcode = fixture(include_str!("fixtures/spec_002/fail-busy.hex")).unwrap();
    wrong_opcode[0] = 0x02;
    assert!(matches!(
        SmsgLogonChallengeReply::decode_packet(&wrong_opcode),
        Err(LogonChallengeError::UnexpectedOpcode { actual: 0x02 })
    ));

    let failure_with_tail = fixture(include_str!("fixtures/spec_002/fail-trailing.hex")).unwrap();
    assert!(matches!(
        SmsgLogonChallengeReply::decode_packet(&failure_with_tail),
        Err(LogonChallengeError::Read(ReadError::TrailingBytes {
            offset: 3,
            remaining: 1
        }))
    ));

    let mut success_with_tail = fixture(include_str!("fixtures/spec_002/mask-0.hex")).unwrap();
    success_with_tail.push(0xee);
    assert!(matches!(
        SmsgLogonChallengeReply::decode_packet(&success_with_tail),
        Err(LogonChallengeError::Read(ReadError::TrailingBytes {
            remaining: 1,
            ..
        }))
    ));
}

#[test]
fn parameter_boundaries_and_unknown_security_bits_preserve_all_bytes() {
    let cases = [
        (
            "L002-PARAMS-EMPTY",
            include_str!("fixtures/spec_002/params-empty.hex"),
            0,
            0,
            86,
        ),
        (
            "L002-PARAMS-MAX",
            include_str!("fixtures/spec_002/params-max.hex"),
            255,
            255,
            596,
        ),
        (
            "L002-PRIME-33",
            include_str!("fixtures/spec_002/prime-33.hex"),
            1,
            33,
            120,
        ),
    ];
    for (fixture_id, text, generator_count, prime_count, expected_length) in cases {
        let bytes = fixture(text).unwrap();
        assert_eq!(bytes.len(), expected_length, "{fixture_id}");
        let decoded = SmsgLogonChallengeReply::decode_packet(&bytes).unwrap();
        let SmsgLogonChallengeReply::Success(success) = &decoded else {
            panic!("{fixture_id} must be success");
        };
        assert_eq!(success.generator_count(), generator_count, "{fixture_id}");
        assert_eq!(success.prime_count(), prime_count, "{fixture_id}");
        assert_eq!(
            success.generator().len(),
            usize::from(generator_count),
            "{fixture_id}"
        );
        assert_eq!(
            success.large_safe_prime().len(),
            usize::from(prime_count),
            "{fixture_id}"
        );
        assert_eq!(
            decoded.encoded_packet_len(),
            expected_length,
            "{fixture_id}"
        );
        assert_eq!(decoded.encode_packet().unwrap(), bytes, "{fixture_id}");

        let generator = vec![0x07; usize::from(generator_count)];
        let prime = if fixture_id == "L002-PARAMS-EMPTY" {
            Vec::new()
        } else {
            vec![0x89; usize::from(prime_count)]
        };
        let constructed = SmsgLogonChallengeReply::Success(
            success_with_parameters(
                generator,
                prime,
                SecurityChallenge::try_new(None, None, None, 0).unwrap(),
            )
            .unwrap(),
        );
        assert_eq!(
            constructed.encoded_packet_len(),
            expected_length,
            "{fixture_id}"
        );
        assert_eq!(constructed.encode_packet().unwrap(), bytes, "{fixture_id}");
    }
}

#[test]
fn high_security_bits_and_raw_authenticator_fixture_read_and_write() {
    for (fixture_id, text, expected_mask) in [
        (
            "L002-SECURITY-UPPER",
            include_str!("fixtures/spec_002/security-upper.hex"),
            0xe0,
        ),
        (
            "L002-SECURITY-ALL-UPPER",
            include_str!("fixtures/spec_002/security-all-upper.hex"),
            0xff,
        ),
        (
            "L002-AUTH-RAW",
            include_str!("fixtures/spec_002/auth-raw.hex"),
            0x04,
        ),
    ] {
        let bytes = fixture(text).unwrap();
        let decoded = SmsgLogonChallengeReply::decode_packet(&bytes).unwrap();
        let SmsgLogonChallengeReply::Success(success) = &decoded else {
            panic!("{fixture_id} must be success");
        };
        assert_eq!(success.security().raw_mask(), expected_mask, "{fixture_id}");
        if fixture_id == "L002-AUTH-RAW" {
            assert_eq!(success.security().authenticator_required(), Some(0xfe));
            let security = SecurityChallenge::try_new(None, None, Some(0xfe), 0).unwrap();
            let constructed = SmsgLogonChallengeReply::Success(
                success_with_parameters(
                    vec![0x07],
                    fixture(include_str!("fixtures/spec_008/prime.hex")).unwrap(),
                    security,
                )
                .unwrap(),
            );
            assert_eq!(constructed.encode_packet().unwrap(), bytes, "{fixture_id}");
        } else {
            let constructed =
                SmsgLogonChallengeReply::Success(standard_success(expected_mask).unwrap());
            assert_eq!(constructed.encode_packet().unwrap(), bytes, "{fixture_id}");
        }
        assert_eq!(decoded.encode_packet().unwrap(), bytes, "{fixture_id}");
    }
}

#[test]
fn matrix_count_boundary_is_native_wire_validation_not_application_policy() {
    for (fixture_id, text, width, height, digits, count, seed) in [
        (
            "L002-MATRIX-MIN",
            include_str!("fixtures/spec_002/matrix-min.hex"),
            0,
            0,
            0,
            1,
            0,
        ),
        (
            "L002-MATRIX-MAX",
            include_str!("fixtures/spec_002/matrix-max.hex"),
            255,
            255,
            255,
            255,
            u64::MAX,
        ),
    ] {
        let bytes = fixture(text).unwrap();
        let decoded = SmsgLogonChallengeReply::decode_packet(&bytes).unwrap();
        let SmsgLogonChallengeReply::Success(success) = &decoded else {
            panic!("{fixture_id} must be success");
        };
        let matrix = success.security().matrix().unwrap();
        assert_eq!(matrix.width(), width, "{fixture_id}");
        assert_eq!(matrix.height(), height, "{fixture_id}");
        assert_eq!(matrix.digit_count(), digits, "{fixture_id}");
        assert_eq!(matrix.challenge_count(), count, "{fixture_id}");
        assert_eq!(matrix.seed(), seed, "{fixture_id}");
        assert_eq!(decoded.encode_packet().unwrap(), bytes, "{fixture_id}");

        let constructed_matrix =
            MatrixChallenge::try_new(width, height, digits, count, seed).unwrap();
        let security = SecurityChallenge::try_new(None, Some(constructed_matrix), None, 0).unwrap();
        let constructed = SmsgLogonChallengeReply::Success(
            success_with_parameters(
                vec![0x07],
                fixture(include_str!("fixtures/spec_008/prime.hex")).unwrap(),
                security,
            )
            .unwrap(),
        );
        assert_eq!(constructed.encode_packet().unwrap(), bytes, "{fixture_id}");
    }

    let zero_count = fixture(include_str!("fixtures/spec_002/matrix-zero-count.hex")).unwrap();
    assert!(matches!(
        SmsgLogonChallengeReply::decode_packet(&zero_count),
        Err(LogonChallengeError::InvalidMatrixChallengeCount { actual: 0 })
    ));
    assert!(matches!(
        MatrixChallenge::try_new(0, 0, 0, 0, 0),
        Err(LogonChallengeError::InvalidMatrixChallengeCount { actual: 0 })
    ));
}

const PREFIX_FIXTURES: [(&str, &str); 19] = [
    (
        "CHALLENGE-MASK-0",
        include_str!("fixtures/spec_002/mask-0.hex"),
    ),
    (
        "CHALLENGE-MASK-1",
        include_str!("fixtures/spec_002/mask-1.hex"),
    ),
    (
        "CHALLENGE-MASK-2",
        include_str!("fixtures/spec_002/mask-2.hex"),
    ),
    (
        "CHALLENGE-MASK-3",
        include_str!("fixtures/spec_002/mask-3.hex"),
    ),
    (
        "CHALLENGE-MASK-4",
        include_str!("fixtures/spec_002/mask-4.hex"),
    ),
    (
        "CHALLENGE-MASK-5",
        include_str!("fixtures/spec_002/mask-5.hex"),
    ),
    (
        "CHALLENGE-MASK-6",
        include_str!("fixtures/spec_002/mask-6.hex"),
    ),
    (
        "CHALLENGE-MASK-7",
        include_str!("fixtures/spec_002/mask-7.hex"),
    ),
    (
        "L002-PARAMS-EMPTY",
        include_str!("fixtures/spec_002/params-empty.hex"),
    ),
    (
        "L002-PARAMS-MAX",
        include_str!("fixtures/spec_002/params-max.hex"),
    ),
    (
        "L002-PRIME-33",
        include_str!("fixtures/spec_002/prime-33.hex"),
    ),
    (
        "L002-SECURITY-UPPER",
        include_str!("fixtures/spec_002/security-upper.hex"),
    ),
    (
        "L002-SECURITY-ALL-UPPER",
        include_str!("fixtures/spec_002/security-all-upper.hex"),
    ),
    (
        "L002-AUTH-RAW",
        include_str!("fixtures/spec_002/auth-raw.hex"),
    ),
    (
        "L002-MATRIX-MIN",
        include_str!("fixtures/spec_002/matrix-min.hex"),
    ),
    (
        "L002-MATRIX-MAX",
        include_str!("fixtures/spec_002/matrix-max.hex"),
    ),
    (
        "CHALLENGE-FAIL-UNLOCKABLE",
        include_str!("fixtures/spec_002/fail-unlockable.hex"),
    ),
    (
        "CHALLENGE-FAIL-BUSY",
        include_str!("fixtures/spec_002/fail-busy.hex"),
    ),
    (
        "L002-FAILURE-FF",
        include_str!("fixtures/spec_002/failure-ff.hex"),
    ),
];

#[test]
fn every_strict_prefix_of_valid_fixtures_is_truncated() {
    let packets = PREFIX_FIXTURES;

    for (fixture_id, text) in packets {
        let bytes = fixture(text).unwrap();
        for prefix_length in 0..bytes.len() {
            assert!(
                matches!(
                    SmsgLogonChallengeReply::decode_packet(&bytes[..prefix_length]),
                    Err(LogonChallengeError::Read(ReadError::Truncated { .. }))
                ),
                "{fixture_id} prefix {prefix_length}"
            );
        }
        assert!(
            SmsgLogonChallengeReply::decode_packet(&bytes).is_ok(),
            "{fixture_id}"
        );
        let mut trailing_packet = bytes;
        trailing_packet.push(0xee);
        assert!(
            matches!(
                SmsgLogonChallengeReply::decode_packet(&trailing_packet),
                Err(LogonChallengeError::Read(ReadError::TrailingBytes {
                    remaining: 1,
                    ..
                }))
            ),
            "{fixture_id} trailing byte"
        );
    }

    let short_authenticator = fixture(include_str!("fixtures/spec_002/auth-short.hex")).unwrap();
    assert!(matches!(
        SmsgLogonChallengeReply::decode_packet(&short_authenticator),
        Err(LogonChallengeError::Read(ReadError::Truncated { .. }))
    ));
}

#[test]
fn counted_parameter_regions_must_leave_mandatory_suffix_before_copying() {
    let mut generator_overlong_for_input =
        fixture(include_str!("fixtures/spec_002/mask-0.hex")).unwrap();
    generator_overlong_for_input[35] = u8::MAX;
    assert!(matches!(
        SmsgLogonChallengeReply::decode_packet(&generator_overlong_for_input),
        Err(LogonChallengeError::Read(ReadError::Truncated {
            offset: 36,
            needed: 305,
            ..
        }))
    ));

    let mut prime_overlong_for_input =
        fixture(include_str!("fixtures/spec_002/mask-0.hex")).unwrap();
    prime_overlong_for_input[37] = u8::MAX;
    assert!(matches!(
        SmsgLogonChallengeReply::decode_packet(&prime_overlong_for_input),
        Err(LogonChallengeError::Read(ReadError::Truncated {
            offset: 38,
            needed: 304,
            ..
        }))
    ));
}

#[test]
fn constructors_preserve_invariants_and_reject_unrepresentable_counts() {
    let generator_error = LogonChallengeSuccess::try_new(
        [0; 32],
        vec![0; 256],
        Vec::new(),
        [0; 32],
        [0; 16],
        SecurityChallenge::try_new(None, None, None, 0).unwrap(),
    )
    .unwrap_err();
    assert!(matches!(
        generator_error,
        LogonChallengeError::ParameterTooLong {
            field: "generator",
            actual: 256,
            maximum: 255
        }
    ));

    let prime_error = LogonChallengeSuccess::try_new(
        [0; 32],
        Vec::new(),
        vec![0; 256],
        [0; 32],
        [0; 16],
        SecurityChallenge::try_new(None, None, None, 0).unwrap(),
    )
    .unwrap_err();
    assert!(matches!(
        prime_error,
        LogonChallengeError::ParameterTooLong {
            field: "large safe prime",
            actual: 256,
            maximum: 255
        }
    ));

    assert!(matches!(
        SecurityChallenge::try_new(None, None, None, 0x01),
        Err(LogonChallengeError::InvalidExtraSecurityBits { actual: 0x01 })
    ));
    let high_bits = SecurityChallenge::try_new(None, None, None, 0xf8).unwrap();
    assert_eq!(high_bits.raw_mask(), 0xf8);
    let combined = SecurityChallenge::try_new(
        Some(PinChallenge::new(0, [0; 16])),
        Some(MatrixChallenge::try_new(0, 0, 0, 1, 0).unwrap()),
        Some(0xfe),
        0xf8,
    )
    .unwrap();
    assert_eq!(combined.raw_mask(), 0xff);
}

#[test]
fn login_result_and_failure_values_preserve_unknown_bytes() {
    for value in [0, 1, 0x19, 0x21, 0x80, 0xff] {
        let result = LoginResult::from(value);
        assert_eq!(result.value(), value);
        assert_eq!(u8::from(result), value);
    }
    assert_eq!(LoginResult::FAIL_UNLOCKABLE_LOCK.value(), 0x19);
    assert!(matches!(
        LoginFailure::try_from(LoginResult::SUCCESS),
        Err(LoginResultError::NotFailure { actual: 0 })
    ));
    assert_eq!(
        LoginFailure::try_from(LoginResult::from(0xff))
            .unwrap()
            .value(),
        0xff
    );
}

#[test]
fn debug_output_redacts_challenge_arrays() {
    let success = standard_success(7).unwrap();
    let success_debug = format!("{success:?}");
    assert!(success_debug.contains("generator_count: 1"));
    assert!(success_debug.contains("prime_count: 32"));
    assert!(success_debug.contains("security_mask: 7"));
    assert!(!success_debug.contains("server_public_key"));
    assert!(!success_debug.contains("salt:"));

    let security_debug = format!("{:?}", success.security());
    assert!(security_debug.contains("raw_mask: 7"));
    assert!(security_debug.contains("pin_present: true"));
    let pin_debug = format!("{:?}", success.security().pin().unwrap());
    assert!(pin_debug.contains("[REDACTED]"));
    assert!(!pin_debug.contains("80, 81"));
}

proptest! {
    #[test]
    fn arbitrary_input_never_panics_and_successful_packets_reencode(
        bytes in proptest::collection::vec(any::<u8>(), 0..700)
    ) {
        if let Ok(reply) = SmsgLogonChallengeReply::decode_packet(&bytes) {
            let encoded = reply
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.len(), reply.encoded_packet_len());
            let decoded_again = SmsgLogonChallengeReply::decode_packet(&encoded)
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(decoded_again, reply);
        }
    }

    #[test]
    fn arbitrary_parameter_vectors_roundtrip_with_wire_counts(
        generator in proptest::collection::vec(any::<u8>(), 0..=255),
        prime in proptest::collection::vec(any::<u8>(), 0..=255),
        mask in 0_u8..=7
    ) {
        let success = LogonChallengeSuccess::try_new(
            [0x31; 32],
            generator.clone(),
            prime.clone(),
            [0x52; 32],
            [0x73; 16],
            standard_security(mask).unwrap(),
        ).unwrap();
        let packet = SmsgLogonChallengeReply::Success(success);
        let bytes = packet.encode_packet().unwrap();
        prop_assert_eq!(packet.encoded_packet_len(), bytes.len());
        let decoded = SmsgLogonChallengeReply::decode_packet(&bytes).unwrap();
        let SmsgLogonChallengeReply::Success(decoded_success) = decoded else {
            prop_assert!(false, "success packet decoded as failure");
            return Ok(());
        };
        prop_assert_eq!(decoded_success.generator(), generator.as_slice());
        prop_assert_eq!(decoded_success.large_safe_prime(), prime.as_slice());
        prop_assert_eq!(decoded_success.security().raw_mask(), mask);
        prop_assert_eq!(SmsgLogonChallengeReply::Success(decoded_success).encode_packet().unwrap(), bytes);
    }
}
