//! Public codec acceptance tests for SPEC-003 login proofs and survey reports.

use proptest::prelude::any;
use proptest::test_runner::TestCaseError;
use proptest::{prop_assert, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::login::messages::LoginResult;
use wrath_protocol::login::messages::logon_proof::{
    CmsgLogonProof, LoginProofFailure, LogonProofError, LogonProofSuccess, PinProof, SecurityProof,
    SmsgLogonProofReply, TelemetryKey,
};
use wrath_protocol::login::messages::survey::{CmsgSurveyResult, SurveyResultError};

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

fn proof_for_mask(mask: u8) -> Option<CmsgLogonProof> {
    let pin = (mask & 0x01 != 0).then(|| PinProof::new(sequence(0x60), sequence(0x80)));
    let matrix = (mask & 0x02 != 0).then(|| sequence(0xa0));
    let token = (mask & 0x04 != 0).then(|| vec![0x41, 0x00, 0xff]);
    let security = SecurityProof::try_new(pin, matrix, token, 0).ok()?;
    CmsgLogonProof::try_new(
        sequence(0),
        sequence(0x20),
        sequence(0x40),
        telemetry_keys(),
        security,
    )
    .ok()
}

fn assert_proof_fields(proof: &CmsgLogonProof, mask: u8) -> Option<()> {
    assert_eq!(proof.client_public_key(), &sequence::<32>(0));
    assert_eq!(proof.client_proof(), &sequence::<20>(0x20));
    assert_eq!(proof.integrity_hash(), &sequence::<20>(0x40));
    assert_eq!(proof.telemetry_count(), 2);
    assert_eq!(proof.telemetry_keys().len(), 2);
    let keys = proof.telemetry_keys();
    let first = keys.first()?;
    let second = keys.get(1)?;
    assert_eq!(first.key_id(), 0x1122);
    assert_eq!(first.seed(), 0x3344_5566);
    assert_eq!(first.unknown(), &[0xa0, 0xa1, 0xa2, 0xa3]);
    assert_eq!(first.proof(), &sequence::<20>(0x80));
    assert_eq!(second.key_id(), 0xbeef);
    assert_eq!(second.seed(), 0x0102_0304);
    assert_eq!(second.unknown(), &[0xd0, 0xd1, 0xd2, 0xd3]);
    assert_eq!(second.proof(), &sequence::<20>(0xa0));

    let security = proof.security();
    assert_eq!(security.raw_mask(), mask);
    assert_eq!(security.pin().is_some(), mask & 0x01 != 0);
    assert_eq!(security.matrix().is_some(), mask & 0x02 != 0);
    assert_eq!(security.token().is_some(), mask & 0x04 != 0);
    if let Some(pin) = security.pin() {
        assert_eq!(pin.salt(), &sequence::<16>(0x60));
        assert_eq!(pin.hash(), &sequence::<20>(0x80));
    }
    if let Some(matrix) = security.matrix() {
        assert_eq!(matrix, &sequence::<20>(0xa0));
    }
    if let Some(token) = security.token() {
        assert_eq!(token, [0x41, 0x00, 0xff]);
    }
    Some(())
}

#[test]
fn all_eight_security_masks_match_independent_exact_packets()
-> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        (
            "L003-PROOF-MASK-0",
            include_str!("fixtures/spec_003/proof-mask-0.hex"),
        ),
        (
            "L003-PROOF-MASK-1",
            include_str!("fixtures/spec_003/proof-mask-1.hex"),
        ),
        (
            "L003-PROOF-MASK-2",
            include_str!("fixtures/spec_003/proof-mask-2.hex"),
        ),
        (
            "L003-PROOF-MASK-3",
            include_str!("fixtures/spec_003/proof-mask-3.hex"),
        ),
        (
            "L003-PROOF-MASK-4",
            include_str!("fixtures/spec_003/proof-mask-4.hex"),
        ),
        (
            "L003-PROOF-MASK-5",
            include_str!("fixtures/spec_003/proof-mask-5.hex"),
        ),
        (
            "L003-PROOF-MASK-6",
            include_str!("fixtures/spec_003/proof-mask-6.hex"),
        ),
        (
            "L003-PROOF-MASK-7",
            include_str!("fixtures/spec_003/proof-mask-7.hex"),
        ),
    ];
    for (mask, (fixture_id, text)) in cases.into_iter().enumerate() {
        let expected = fixture(text)?;
        let independently_built = proof_for_mask(u8::try_from(mask)?).unwrap();
        let decoded = CmsgLogonProof::decode_packet(&expected)?;
        assert_eq!(decoded, independently_built, "{fixture_id}");
        assert!(
            assert_proof_fields(&decoded, u8::try_from(mask)?).is_some(),
            "{fixture_id}"
        );
        assert_eq!(
            independently_built.encode_packet()?,
            expected,
            "{fixture_id}"
        );
        assert_eq!(
            independently_built.encoded_packet_len(),
            expected.len(),
            "{fixture_id}"
        );
    }
    Ok(())
}

#[test]
fn minimum_upper_bits_and_binary_token_packets_match_exact_bytes()
-> Result<(), Box<dyn std::error::Error>> {
    let minimum_bytes = fixture(include_str!("fixtures/spec_003/proof-min.hex"))?;
    let minimum = CmsgLogonProof::try_new(
        sequence(0),
        sequence(0x20),
        sequence(0x40),
        Vec::new(),
        SecurityProof::try_new(None, None, None, 0).unwrap(),
    )?;
    assert_eq!(minimum.encoded_packet_len(), 75);
    assert_eq!(minimum.encode_packet()?, minimum_bytes);
    assert_eq!(CmsgLogonProof::decode_packet(&minimum_bytes)?, minimum);

    let upper_bytes = fixture(include_str!("fixtures/spec_003/proof-upper.hex"))?;
    let upper = CmsgLogonProof::try_new(
        sequence(0),
        sequence(0x20),
        sequence(0x40),
        Vec::new(),
        SecurityProof::try_new(None, None, None, 0xe0).unwrap(),
    )?;
    assert_eq!(upper.security().raw_mask(), 0xe0);
    assert_eq!(upper.encode_packet()?, upper_bytes);
    assert_eq!(CmsgLogonProof::decode_packet(&upper_bytes)?, upper);

    let all_upper_bytes = fixture(include_str!("fixtures/spec_003/proof-all-upper.hex"))?;
    let all_upper = CmsgLogonProof::try_new(
        sequence(0),
        sequence(0x20),
        sequence(0x40),
        Vec::new(),
        SecurityProof::try_new(None, None, None, 0xf8).unwrap(),
    )?;
    assert_eq!(all_upper.security().raw_mask(), 0xf8);
    assert_eq!(all_upper.encode_packet()?, all_upper_bytes);
    assert_eq!(CmsgLogonProof::decode_packet(&all_upper_bytes)?, all_upper);

    let token_cases = [
        ("token-empty.hex", Vec::new()),
        ("token-utf8.hex", vec![0xc3, 0x89, 0x41]),
    ];
    for (name, token) in token_cases {
        let expected = match name {
            "token-empty.hex" => fixture(include_str!("fixtures/spec_003/token-empty.hex"))?,
            _ => fixture(include_str!("fixtures/spec_003/token-utf8.hex"))?,
        };
        let security = SecurityProof::try_new(None, None, Some(token), 0).unwrap();
        let proof = CmsgLogonProof::try_new(
            sequence(0),
            sequence(0x20),
            sequence(0x40),
            Vec::new(),
            security,
        )?;
        assert_eq!(proof.encode_packet()?, expected, "{name}");
        assert_eq!(CmsgLogonProof::decode_packet(&expected)?, proof, "{name}");
        assert_eq!(proof.encoded_packet_len(), expected.len(), "{name}");
    }
    Ok(())
}

#[test]
fn maximum_telemetry_and_security_counts_match_8037_byte_packet()
-> Result<(), Box<dyn std::error::Error>> {
    let expected = fixture(include_str!("fixtures/spec_003/proof-max.hex"))?;
    let first_key = telemetry_keys()[0];
    let keys = vec![first_key; usize::from(u8::MAX)];
    let security = SecurityProof::try_new(
        Some(PinProof::new(sequence(0x60), sequence(0x80))),
        Some(sequence(0xa0)),
        Some(vec![0xff; usize::from(u8::MAX)]),
        0,
    )?;
    let proof =
        CmsgLogonProof::try_new(sequence(0), sequence(0x20), sequence(0x40), keys, security)?;
    assert_eq!(proof.telemetry_count(), u8::MAX);
    assert_eq!(proof.security().token().map(<[u8]>::len), Some(255));
    assert_eq!(proof.encoded_packet_len(), 8037);
    assert_eq!(proof.encode_packet()?, expected);
    assert_eq!(CmsgLogonProof::decode_packet(&expected)?, proof);
    Ok(())
}

#[test]
fn client_proof_rejects_overflow_and_infeasible_conditional_data()
-> Result<(), Box<dyn std::error::Error>> {
    let key = telemetry_keys()[0];
    let security = SecurityProof::try_new(None, None, None, 0)?;
    let too_many_keys = CmsgLogonProof::try_new(
        sequence(0),
        sequence(0x20),
        sequence(0x40),
        vec![key; 256],
        security,
    );
    assert!(matches!(
        too_many_keys,
        Err(LogonProofError::CountTooLarge {
            field: "telemetry keys",
            actual: 256,
            maximum: 255,
        })
    ));

    let too_long_token = SecurityProof::try_new(None, None, Some(vec![0; 256]), 0);
    assert!(matches!(
        too_long_token,
        Err(LogonProofError::CountTooLarge {
            field: "authenticator token",
            actual: 256,
            maximum: 255,
        })
    ));
    assert!(matches!(
        SecurityProof::try_new(None, None, None, 0x01),
        Err(LogonProofError::InvalidExtraSecurityBits { actual: 0x01 })
    ));

    let keys_short = fixture(include_str!("fixtures/spec_003/keys-short.hex"))?;
    assert!(matches!(
        CmsgLogonProof::decode_packet(&keys_short),
        Err(LogonProofError::Read(ReadError::Truncated {
            offset: 74,
            needed: 61,
            remaining: 30,
        }))
    ));
    let token_short = fixture(include_str!("fixtures/spec_003/token-short.hex"))?;
    assert!(matches!(
        CmsgLogonProof::decode_packet(&token_short),
        Err(LogonProofError::Read(ReadError::Truncated {
            offset: 76,
            needed: 3,
            remaining: 1,
        }))
    ));
    Ok(())
}

#[test]
fn every_client_proof_fixture_truncation_and_trailing_byte_is_rejected()
-> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        include_str!("fixtures/spec_003/proof-mask-0.hex"),
        include_str!("fixtures/spec_003/proof-mask-1.hex"),
        include_str!("fixtures/spec_003/proof-mask-2.hex"),
        include_str!("fixtures/spec_003/proof-mask-3.hex"),
        include_str!("fixtures/spec_003/proof-mask-4.hex"),
        include_str!("fixtures/spec_003/proof-mask-5.hex"),
        include_str!("fixtures/spec_003/proof-mask-6.hex"),
        include_str!("fixtures/spec_003/proof-mask-7.hex"),
        include_str!("fixtures/spec_003/proof-min.hex"),
        include_str!("fixtures/spec_003/proof-max.hex"),
        include_str!("fixtures/spec_003/proof-upper.hex"),
        include_str!("fixtures/spec_003/proof-all-upper.hex"),
        include_str!("fixtures/spec_003/token-empty.hex"),
        include_str!("fixtures/spec_003/token-utf8.hex"),
    ];
    for text in cases {
        let bytes = fixture(text)?;
        for end in 0..bytes.len() {
            assert!(CmsgLogonProof::decode_packet(&bytes[..end]).is_err());
        }
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert!(matches!(
            CmsgLogonProof::decode_packet(&trailing),
            Err(LogonProofError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
    assert!(matches!(
        CmsgLogonProof::decode_packet(&[0]),
        Err(LogonProofError::UnexpectedOpcode { actual: 0 })
    ));
    Ok(())
}

#[test]
fn server_success_and_result_four_match_independent_fixtures()
-> Result<(), Box<dyn std::error::Error>> {
    let success_bytes = fixture(include_str!("fixtures/spec_003/server-success.hex"))?;
    let success = SmsgLogonProofReply::Success(LogonProofSuccess::new(
        sequence(0x20),
        0x1122_3344,
        0x5566_7788,
        0x99aa,
    ));
    assert_eq!(success.result(), LoginResult::SUCCESS);
    assert_eq!(success.encoded_packet_len(), 32);
    assert_eq!(success.encode_packet()?, success_bytes);
    assert_eq!(SmsgLogonProofReply::decode_packet(&success_bytes)?, success);

    let unknown_bytes = fixture(include_str!("fixtures/spec_003/server-fail-04.hex"))?;
    let unknown = SmsgLogonProofReply::UnknownAccount { flags: 0x1234 };
    assert_eq!(unknown.result().value(), 4);
    assert_eq!(unknown.encoded_packet_len(), 4);
    assert_eq!(unknown.encode_packet()?, unknown_bytes);
    assert_eq!(SmsgLogonProofReply::decode_packet(&unknown_bytes)?, unknown);
    Ok(())
}

#[test]
fn every_nonzero_result_has_fixed_native_shape_and_prefix_boundary()
-> Result<(), Box<dyn std::error::Error>> {
    for result in 1..=u8::MAX {
        if result == 4 {
            continue;
        }
        let failure = LoginProofFailure::try_from(LoginResult::new(result))?;
        let message = SmsgLogonProofReply::Failure(failure);
        let expected = match result {
            1 => fixture(include_str!("fixtures/spec_003/server-fail-01.hex"))?,
            3 => fixture(include_str!("fixtures/spec_003/server-fail-03.hex"))?,
            5 => fixture(include_str!("fixtures/spec_003/server-fail-05.hex"))?,
            8 => fixture(include_str!("fixtures/spec_003/server-fail-08.hex"))?,
            9 => fixture(include_str!("fixtures/spec_003/server-fail-09.hex"))?,
            0x19 => fixture(include_str!("fixtures/spec_003/server-fail-19.hex"))?,
            0x20 => fixture(include_str!("fixtures/spec_003/server-fail-20.hex"))?,
            0x21 => fixture(include_str!("fixtures/spec_003/server-fail-21.hex"))?,
            0xff => fixture(include_str!("fixtures/spec_003/server-fail-ff.hex"))?,
            _ => vec![0x01, result],
        };
        assert_eq!(message.result().value(), result);
        assert_eq!(message.encoded_packet_len(), 2);
        assert_eq!(message.encode_packet()?, expected);
        assert_eq!(SmsgLogonProofReply::decode_packet(&expected)?, message);
        let (prefix_message, consumed) = SmsgLogonProofReply::decode_prefix(&expected)?;
        assert_eq!(prefix_message, message);
        assert_eq!(consumed, 2);
    }
    assert!(matches!(
        LoginProofFailure::try_from(LoginResult::SUCCESS),
        Err(LogonProofError::InvalidFailureResult { actual: 0 })
    ));
    assert!(matches!(
        LoginProofFailure::try_from(LoginResult::new(4)),
        Err(LogonProofError::InvalidFailureResult { actual: 4 })
    ));

    let native_version_failure =
        fixture(include_str!("fixtures/spec_003/version-fail-native.hex"))?;
    let padded_reference = fixture(include_str!("fixtures/spec_003/version-fail-padded.hex"))?;
    let (failure, consumed) = SmsgLogonProofReply::decode_prefix(&padded_reference)?;
    assert_eq!(
        failure,
        SmsgLogonProofReply::Failure(LoginProofFailure::try_from(LoginResult::new(9))?)
    );
    assert_eq!(consumed, 2);
    assert_eq!(&padded_reference[consumed..], [0, 0]);
    assert_eq!(
        SmsgLogonProofReply::decode_packet(&native_version_failure)?,
        failure
    );
    assert!(matches!(
        SmsgLogonProofReply::decode_packet(&padded_reference),
        Err(LogonProofError::Read(ReadError::TrailingBytes {
            offset: 2,
            remaining: 2,
        }))
    ));

    let short_four = fixture(include_str!("fixtures/spec_003/server-four-short.hex"))?;
    assert!(matches!(
        SmsgLogonProofReply::decode_packet(&short_four),
        Err(LogonProofError::Read(ReadError::Truncated {
            offset: 2,
            needed: 2,
            remaining: 0,
        }))
    ));
    let concatenated = [0x01, 0x04, 0x34, 0x12, 0x01, 0x09];
    let (unknown, consumed) = SmsgLogonProofReply::decode_prefix(&concatenated)?;
    assert_eq!(
        unknown,
        SmsgLogonProofReply::UnknownAccount { flags: 0x1234 }
    );
    assert_eq!(consumed, 4);
    let (failure, consumed) = SmsgLogonProofReply::decode_prefix(&concatenated[consumed..])?;
    assert_eq!(failure.result().value(), 9);
    assert_eq!(consumed, 2);
    Ok(())
}

#[test]
fn all_server_reply_fixture_truncations_and_exact_boundaries()
-> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        include_str!("fixtures/spec_003/server-success.hex"),
        include_str!("fixtures/spec_003/server-fail-01.hex"),
        include_str!("fixtures/spec_003/server-fail-03.hex"),
        include_str!("fixtures/spec_003/server-fail-04.hex"),
        include_str!("fixtures/spec_003/server-fail-05.hex"),
        include_str!("fixtures/spec_003/server-fail-08.hex"),
        include_str!("fixtures/spec_003/server-fail-09.hex"),
        include_str!("fixtures/spec_003/server-fail-19.hex"),
        include_str!("fixtures/spec_003/server-fail-20.hex"),
        include_str!("fixtures/spec_003/server-fail-21.hex"),
        include_str!("fixtures/spec_003/server-fail-ff.hex"),
    ];
    for text in cases {
        let bytes = fixture(text)?;
        for end in 0..bytes.len() {
            assert!(matches!(
                SmsgLogonProofReply::decode_packet(&bytes[..end]),
                Err(LogonProofError::Read(ReadError::Truncated { .. }))
            ));
            assert!(matches!(
                SmsgLogonProofReply::decode_prefix(&bytes[..end]),
                Err(LogonProofError::Read(ReadError::Truncated { .. }))
            ));
        }
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert!(matches!(
            SmsgLogonProofReply::decode_packet(&trailing),
            Err(LogonProofError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
    assert!(matches!(
        SmsgLogonProofReply::decode_packet(&[0]),
        Err(LogonProofError::UnexpectedOpcode { actual: 0 })
    ));
    assert!(matches!(
        SmsgLogonProofReply::decode_prefix(&[0]),
        Err(LogonProofError::UnexpectedOpcode { actual: 0 })
    ));
    Ok(())
}

#[test]
fn server_prefix_consumes_exact_shape_and_preserves_following_packet()
-> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        (include_str!("fixtures/spec_003/server-success.hex"), 32),
        (include_str!("fixtures/spec_003/server-fail-04.hex"), 4),
        (include_str!("fixtures/spec_003/server-fail-09.hex"), 2),
    ];
    let following = fixture(include_str!("fixtures/spec_003/server-fail-ff.hex"))?;

    for (text, expected_length) in cases {
        let packet = fixture(text)?;
        assert_eq!(packet.len(), expected_length);
        let mut concatenated = packet.clone();
        concatenated.extend_from_slice(&following);

        let (decoded, consumed) = SmsgLogonProofReply::decode_prefix(&concatenated)?;
        assert_eq!(consumed, expected_length);
        assert_eq!(decoded, SmsgLogonProofReply::decode_packet(&packet)?);
        assert_eq!(concatenated.get(consumed..), Some(following.as_slice()));
    }
    Ok(())
}

#[test]
fn survey_reports_preserve_raw_errors_and_exact_binary_regions()
-> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        (
            "data",
            0,
            vec![0x00, 0xff, 0x41, 0x00],
            include_str!("fixtures/spec_003/survey-data.hex"),
        ),
        (
            "failed",
            1,
            Vec::new(),
            include_str!("fixtures/spec_003/survey-failed.hex"),
        ),
        (
            "raw",
            0xfe,
            vec![0xc3, 0x89],
            include_str!("fixtures/spec_003/survey-raw.hex"),
        ),
    ];
    for (name, error, report, text) in cases {
        let expected = fixture(text)?;
        let survey = CmsgSurveyResult::try_new(0x1122_3344, error, report)?;
        let decoded = CmsgSurveyResult::decode_packet(&expected)?;
        assert_eq!(decoded.survey_id(), 0x1122_3344, "{name}");
        assert_eq!(decoded.error(), error, "{name}");
        assert_eq!(decoded.report(), survey.report(), "{name}");
        assert_eq!(decoded, survey, "{name}");
        assert_eq!(survey.encode_packet()?, expected, "{name}");
        assert_eq!(survey.encoded_packet_len(), expected.len(), "{name}");
    }

    let maximum_bytes = fixture(include_str!("fixtures/spec_003/survey-max.hex"))?;
    let maximum = CmsgSurveyResult::try_new(0x1122_3344, 0, vec![0xa5; 65_535])?;
    assert_eq!(maximum.report_length(), u16::MAX);
    assert_eq!(maximum.encoded_packet_len(), 65_543);
    assert_eq!(maximum.encode_packet()?, maximum_bytes);
    assert_eq!(CmsgSurveyResult::decode_packet(&maximum_bytes)?, maximum);
    assert!(matches!(
        CmsgSurveyResult::try_new(0, 0, vec![0; 65_536]),
        Err(SurveyResultError::ReportTooLong {
            actual: 65_536,
            maximum: 65_535,
        })
    ));
    Ok(())
}

#[test]
fn survey_truncations_trailing_and_wrong_opcode_are_rejected()
-> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        include_str!("fixtures/spec_003/survey-data.hex"),
        include_str!("fixtures/spec_003/survey-failed.hex"),
        include_str!("fixtures/spec_003/survey-raw.hex"),
        include_str!("fixtures/spec_003/survey-max.hex"),
    ];
    for text in cases {
        let bytes = fixture(text)?;
        for end in 0..bytes.len() {
            assert!(CmsgSurveyResult::decode_packet(&bytes[..end]).is_err());
        }
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert!(matches!(
            CmsgSurveyResult::decode_packet(&trailing),
            Err(SurveyResultError::Read(ReadError::TrailingBytes { .. }))
        ));
    }
    let short = fixture(include_str!("fixtures/spec_003/survey-short.hex"))?;
    assert!(matches!(
        CmsgSurveyResult::decode_packet(&short),
        Err(SurveyResultError::Read(ReadError::Truncated {
            offset: 8,
            needed: 2,
            remaining: 1,
        }))
    ));
    assert!(matches!(
        CmsgSurveyResult::decode_packet(&[0x01]),
        Err(SurveyResultError::UnexpectedOpcode { actual: 1 })
    ));
    Ok(())
}

#[test]
fn proof_and_token_debug_output_is_redacted() {
    let proof = proof_for_mask(0x07).unwrap();
    let proof_debug = format!("{proof:?}");
    assert!(proof_debug.contains("[REDACTED]"));
    assert!(!proof_debug.contains("65, 0, 255"));
    assert!(!format!("{:?}", proof.security()).contains("65, 0, 255"));
    assert!(!format!("{:?}", proof.security().pin()).contains("salt: [96"));
}

proptest! {
    #[test]
    fn arbitrary_decoded_packets_reencode_exactly(
        bytes in proptest::collection::vec(any::<u8>(), 0..=65_543)
    ) {
        if let Ok(proof) = CmsgLogonProof::decode_packet(&bytes) {
            let encoded = proof
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.len(), proof.encoded_packet_len());
            prop_assert_eq!(&encoded, &bytes);
            let decoded_again = CmsgLogonProof::decode_packet(&encoded)
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(decoded_again, proof);
        }

        if let Ok(reply) = SmsgLogonProofReply::decode_packet(&bytes) {
            let encoded = reply
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.len(), reply.encoded_packet_len());
            prop_assert_eq!(&encoded, &bytes);
            let decoded_again = SmsgLogonProofReply::decode_packet(&encoded)
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(decoded_again, reply);
        }

        if let Ok((reply, consumed)) = SmsgLogonProofReply::decode_prefix(&bytes) {
            prop_assert!(consumed > 0 && consumed <= bytes.len());
            let prefix = bytes
                .get(..consumed)
                .ok_or_else(|| TestCaseError::fail("decoded prefix exceeds input"))?;
            let encoded = reply
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.len(), consumed);
            prop_assert_eq!(&encoded, prefix);
            prop_assert_eq!(SmsgLogonProofReply::decode_packet(prefix).ok(), Some(reply));
        }

        if let Ok(survey) = CmsgSurveyResult::decode_packet(&bytes) {
            let encoded = survey
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.len(), survey.encoded_packet_len());
            prop_assert_eq!(&encoded, &bytes);
            let decoded_again = CmsgSurveyResult::decode_packet(&encoded)
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(decoded_again, survey);
        }
    }
}

#[test]
fn structured_security_masks_do_not_panic() {
    let mut mask_packet = fixture(include_str!("fixtures/spec_003/proof-min.hex")).unwrap();
    for mask in 0..=u8::MAX {
        mask_packet[74] = mask;
        if let Ok(proof) = CmsgLogonProof::decode_packet(&mask_packet) {
            assert_eq!(proof.encoded_packet_len(), mask_packet.len());
            assert_eq!(proof.security().raw_mask(), mask);
            assert_eq!(proof.encode_packet().unwrap(), mask_packet);
        }
    }
}
