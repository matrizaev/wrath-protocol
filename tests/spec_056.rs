//! SPEC-056 provisional SPEC-070 client-settings and account-data body tests.

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::compression::{CompressionError, ZlibCompressionLevel};
use wrath_protocol::types::Guid;
use wrath_protocol::world::envelope::EnvelopeError;
use wrath_protocol::world::messages::client_settings::{
    AccountDataCacheMask, ClientSettingsError, CmsgReadyForAccountDataTimes,
    CmsgRequestAccountData, CmsgSetSelection, CmsgUpdateAccountData, SmsgAccountDataTimes,
    SmsgTutorialFlags, SmsgUpdateAccountData, SmsgUpdateAccountDataComplete,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

fn prefix(bytes: &[u8], end: usize) -> &[u8] {
    bytes.get(..end).unwrap_or_default()
}

fn assert_fixed_prefixes<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, ClientSettingsError>) {
    for end in 0..bytes.len() {
        assert!(decode(prefix(bytes, end)).is_err(), "prefix {end}");
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(ClientSettingsError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn tutorial_words_and_selection_guid_match_independent_literals() {
    let tutorial_bytes = fixture(include_str!(
        "fixtures/spec_056/tutorial-flags-eight-words.hex"
    ));
    let tutorial = SmsgTutorialFlags::new([
        0x0102_0304,
        0x1122_3344,
        0x5566_7788,
        0x99AA_BBCC,
        u32::MAX,
        0x8000_0000,
        0x7F00_0001,
        0,
    ]);
    let decoded = SmsgTutorialFlags::decode_body(&tutorial_bytes).unwrap();
    assert_eq!(decoded, tutorial);
    assert_eq!(decoded.encoded_body_len().unwrap(), 32);
    assert_eq!(decoded.encode_body().unwrap(), tutorial_bytes);
    assert_fixed_prefixes(&tutorial_bytes, SmsgTutorialFlags::decode_body);

    let selection_bytes = fixture(include_str!("fixtures/spec_056/selection-full-guid.hex"));
    let selection = CmsgSetSelection::new(Guid::new(0x8877_6655_4433_2211));
    let decoded = CmsgSetSelection::decode_body(&selection_bytes).unwrap();
    assert_eq!(decoded, selection);
    assert_eq!(decoded.target().value(), 0x8877_6655_4433_2211);
    assert_eq!(decoded.encoded_body_len().unwrap(), 8);
    assert_eq!(decoded.encode_body().unwrap(), selection_bytes);
    assert_fixed_prefixes(&selection_bytes, CmsgSetSelection::decode_body);
}

type AccountTimesCase<'a> = (&'a str, &'a str, u32, u8, u32, &'a [u32]);

#[test]
fn account_times_count_only_low_eight_mask_bits_and_preserve_raw_mask() {
    let cases: [AccountTimesCase<'_>; 5] = [
        (
            "times-zero-mask.hex",
            include_str!("fixtures/spec_056/times-zero-mask.hex"),
            0x0102_0304,
            0x7F,
            0,
            &[],
        ),
        (
            "times-one.hex",
            include_str!("fixtures/spec_056/times-one.hex"),
            u32::MAX,
            0x02,
            1,
            &[0xA1B2_C3D4],
        ),
        (
            "times-mixed-89.hex",
            include_str!("fixtures/spec_056/times-mixed-89.hex"),
            0x1020_3040,
            0xA5,
            0x89,
            &[0x0102_0304, 0x1122_3344, 0xDEAD_BEEF],
        ),
        (
            "times-high-mask-one-timestamp.hex",
            include_str!("fixtures/spec_056/times-high-mask-one-timestamp.hex"),
            0x1234_5678,
            0xFF,
            0x8000_0001,
            &[0xCAFE_BABE],
        ),
        (
            "times-all-eight.hex",
            include_str!("fixtures/spec_056/times-all-eight.hex"),
            0,
            1,
            0xFF,
            &[0, 1, 2, 3, 4, 5, 6, 7],
        ),
    ];

    for (name, text, unix_time, unknown, mask, timestamps) in cases {
        let bytes = fixture(text);
        let expected = SmsgAccountDataTimes::new(
            unix_time,
            unknown,
            AccountDataCacheMask::new(mask),
            timestamps.to_vec(),
        )
        .unwrap();
        let decoded = SmsgAccountDataTimes::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "{name}");
        assert_eq!(decoded.unix_time(), unix_time, "{name}");
        assert_eq!(decoded.unknown(), unknown, "{name}");
        assert_eq!(decoded.mask().raw_bits(), mask, "{name}");
        assert_eq!(decoded.timestamps(), timestamps, "{name}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{name}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{name}");
        assert_fixed_prefixes(&bytes, SmsgAccountDataTimes::decode_body);
    }

    let invalid_count =
        SmsgAccountDataTimes::new(0, 0, AccountDataCacheMask::new(0x8000_0001), Vec::new());
    assert!(matches!(
        invalid_count,
        Err(ClientSettingsError::CacheTimestampCountMismatch {
            expected: 1,
            actual: 0,
            ..
        })
    ));
}

#[test]
fn account_data_request_and_complete_messages_preserve_raw_words() {
    let request_bytes = fixture(include_str!("fixtures/spec_056/request-type-raw.hex"));
    let request = CmsgRequestAccountData::new(0xDEAD_BEEF);
    let decoded = CmsgRequestAccountData::decode_body(&request_bytes).unwrap();
    assert_eq!(decoded, request);
    assert_eq!(decoded.data_type(), 0xDEAD_BEEF);
    assert_eq!(decoded.encoded_body_len().unwrap(), 4);
    assert_eq!(decoded.encode_body().unwrap(), request_bytes);
    assert_fixed_prefixes(&request_bytes, CmsgRequestAccountData::decode_body);

    let complete_bytes = fixture(include_str!("fixtures/spec_056/update-complete-raw.hex"));
    let complete = SmsgUpdateAccountDataComplete::new(0xDEAD_BEEF, 0x1020_3040);
    let decoded = SmsgUpdateAccountDataComplete::decode_body(&complete_bytes).unwrap();
    assert_eq!(decoded, complete);
    assert_eq!(decoded.unknown(), 0x1020_3040);
    assert_eq!(decoded.encoded_body_len().unwrap(), 8);
    assert_eq!(decoded.encode_body().unwrap(), complete_bytes);
    assert_fixed_prefixes(&complete_bytes, SmsgUpdateAccountDataComplete::decode_body);

    let ready_bytes = fixture(include_str!("fixtures/spec_056/ready-empty.hex"));
    let ready = CmsgReadyForAccountDataTimes;
    assert_eq!(
        CmsgReadyForAccountDataTimes::decode_body(&ready_bytes).unwrap(),
        ready
    );
    assert_eq!(ready.encoded_body_len().unwrap(), 0);
    assert_eq!(ready.encode_body().unwrap(), ready_bytes);
    assert!(matches!(
        CmsgReadyForAccountDataTimes::decode_body(&[0xEE]),
        Err(ClientSettingsError::Read(ReadError::TrailingBytes {
            remaining: 1,
            ..
        }))
    ));
}

#[test]
fn client_update_compression_branches_and_limits_are_checked() {
    let bytes = fixture(include_str!("fixtures/spec_056/upload-abc.hex"));
    let expected = CmsgUpdateAccountData::from_data(6, 0x1234_5678, b"abc").unwrap();
    assert_eq!(
        expected
            .prepare_body(ZlibCompressionLevel::None)
            .unwrap()
            .as_bytes(),
        bytes
    );
    let decoded = CmsgUpdateAccountData::decode_body(&bytes, 3).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.data_type(), 6);
    assert_eq!(decoded.update_time(), 0x1234_5678);
    assert_eq!(decoded.decompressed_size(), 3);
    assert_eq!(decoded.data(), b"abc");
    let prepared = decoded.prepare_body(ZlibCompressionLevel::None).unwrap();
    assert_eq!(prepared.encoded_body_len(), bytes.len());
    assert_eq!(prepared.as_bytes(), bytes);
    assert_eq!(prepared.into_bytes(), bytes);
    for end in 0..bytes.len() {
        assert!(CmsgUpdateAccountData::decode_body(prefix(&bytes, end), 3).is_err());
    }
    assert!(matches!(
        CmsgUpdateAccountData::decode_body(&bytes, 2),
        Err(ClientSettingsError::OutputLimitExceeded {
            declared: 3,
            limit: 2
        })
    ));

    let zero_bytes = fixture(include_str!("fixtures/spec_056/upload-zero-empty.hex"));
    let zero = CmsgUpdateAccountData::from_data(u32::MAX, 0x0102_0304, &[]).unwrap();
    let decoded = CmsgUpdateAccountData::decode_body(&zero_bytes, 0).unwrap();
    assert_eq!(decoded, zero);
    assert_eq!(decoded.data(), b"");
    assert_eq!(
        decoded
            .prepare_body(ZlibCompressionLevel::None)
            .unwrap()
            .as_bytes(),
        zero_bytes
    );
    for end in 0..zero_bytes.len() {
        assert!(CmsgUpdateAccountData::decode_body(prefix(&zero_bytes, end), 0).is_err());
    }
    let zero_with_tail = [zero_bytes.as_slice(), &[0xEE]].concat();
    assert_eq!(
        CmsgUpdateAccountData::decode_body(&zero_with_tail, 0)
            .unwrap()
            .opaque_zero_remainder(),
        &[0xEE]
    );

    let opaque_zero = fixture(include_str!(
        "fixtures/spec_056/upload-zero-opaque-tail.hex"
    ));
    let decoded = CmsgUpdateAccountData::decode_body(&opaque_zero, 0).unwrap();
    assert_eq!(decoded.opaque_zero_remainder(), &[0xDE, 0xAD, 0xBE, 0xEF]);
    assert_eq!(
        decoded
            .prepare_body(ZlibCompressionLevel::None)
            .unwrap()
            .as_bytes(),
        opaque_zero
    );
    for end in 0..opaque_zero.len() {
        let succeeds = CmsgUpdateAccountData::decode_body(prefix(&opaque_zero, end), 0).is_ok();
        assert_eq!(succeeds, end >= 12, "zero-size prefix {end}");
    }

    let truncated = fixture(include_str!("fixtures/spec_056/upload-zlib-truncated.hex"));
    assert!(matches!(
        CmsgUpdateAccountData::decode_body(&truncated, 3),
        Err(ClientSettingsError::Envelope(EnvelopeError::Compression(
            CompressionError::IncompleteStream
        )))
    ));
    let trailing = fixture(include_str!("fixtures/spec_056/upload-zlib-trailing.hex"));
    assert!(matches!(
        CmsgUpdateAccountData::decode_body(&trailing, 3),
        Err(ClientSettingsError::Envelope(EnvelopeError::Compression(
            CompressionError::TrailingInput { trailing_bytes: 1 }
        )))
    ));
    let too_small = fixture(include_str!(
        "fixtures/spec_056/upload-declared-too-small.hex"
    ));
    assert!(matches!(
        CmsgUpdateAccountData::decode_body(&too_small, 3),
        Err(ClientSettingsError::Envelope(EnvelopeError::Compression(
            CompressionError::OutputLimitExceeded { limit: 2 }
        )))
    ));
    let too_large = fixture(include_str!(
        "fixtures/spec_056/upload-declared-too-large.hex"
    ));
    assert!(matches!(
        CmsgUpdateAccountData::decode_body(&too_large, 4),
        Err(ClientSettingsError::DecompressedSizeMismatch {
            declared: 4,
            actual: 3
        })
    ));
}

#[test]
fn server_update_full_guid_compressed_data_and_zero_remainder_match_literals() {
    let bytes = fixture(include_str!("fixtures/spec_056/update-response-abc.hex"));
    let expected =
        SmsgUpdateAccountData::from_data(Guid::new(0x8877_6655_4433_2211), 7, 0x0102_0304, b"abc")
            .unwrap();
    assert_eq!(
        expected
            .prepare_body(ZlibCompressionLevel::None)
            .unwrap()
            .as_bytes(),
        bytes
    );
    let decoded = SmsgUpdateAccountData::decode_body(&bytes, 3).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.owner(), Guid::new(0x8877_6655_4433_2211));
    assert_eq!(decoded.data(), b"abc");
    let prepared = decoded.prepare_body(ZlibCompressionLevel::None).unwrap();
    assert_eq!(prepared.encoded_body_len(), bytes.len());
    assert_eq!(prepared.as_bytes(), bytes);
    for end in 0..bytes.len() {
        assert!(SmsgUpdateAccountData::decode_body(prefix(&bytes, end), 3).is_err());
    }
    assert!(matches!(
        SmsgUpdateAccountData::decode_body(&bytes, 2),
        Err(ClientSettingsError::OutputLimitExceeded {
            declared: 3,
            limit: 2
        })
    ));
    let trailing_stream = [bytes.as_slice(), &[0xEE]].concat();
    assert!(matches!(
        SmsgUpdateAccountData::decode_body(&trailing_stream, 3),
        Err(ClientSettingsError::Envelope(EnvelopeError::Compression(
            CompressionError::TrailingInput { trailing_bytes: 1 }
        )))
    ));

    let zero_bytes = fixture(include_str!(
        "fixtures/spec_056/update-response-zero-opaque-tail.hex"
    ));
    let decoded = SmsgUpdateAccountData::decode_body(&zero_bytes, 0).unwrap();
    assert_eq!(decoded.owner(), Guid::new(0));
    assert_eq!(decoded.data_type(), u32::MAX);
    assert_eq!(decoded.opaque_zero_remainder(), &[0x00, 0xFF, 0x7E]);
    assert_eq!(decoded.data(), b"");
    assert_eq!(
        decoded
            .prepare_body(ZlibCompressionLevel::None)
            .unwrap()
            .as_bytes(),
        zero_bytes
    );
    for end in 0..zero_bytes.len() {
        let succeeds = SmsgUpdateAccountData::decode_body(prefix(&zero_bytes, end), 0).is_ok();
        assert_eq!(succeeds, end >= 20, "zero-size prefix {end}");
    }
}

proptest! {
    #[test]
    fn arbitrary_client_settings_bodies_remain_bounded(input in collection::vec(any::<u8>(), 0..256)) {
        drop(SmsgTutorialFlags::decode_body(&input));
        drop(CmsgSetSelection::decode_body(&input));
        drop(SmsgAccountDataTimes::decode_body(&input));
        drop(CmsgRequestAccountData::decode_body(&input));
        drop(CmsgUpdateAccountData::decode_body(&input, 128));
        drop(SmsgUpdateAccountData::decode_body(&input, 128));
        drop(SmsgUpdateAccountDataComplete::decode_body(&input));
        drop(CmsgReadyForAccountDataTimes::decode_body(&input));
        prop_assert!(input.len() <= 255);
    }
}
