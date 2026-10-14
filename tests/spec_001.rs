//! Public codec acceptance tests for SPEC-001 challenge request packets.

use std::error::Error;
use std::net::Ipv4Addr;

use proptest::prelude::any;
use proptest::{prop_assert, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::login::messages::challenge::{
    ChallengeData, ChallengeError, ChallengeMetadata, ChallengeRequest,
};

const LOGON_A: [u8; 38] = [
    0x00, 0x08, 0x22, 0x00, 0x57, 0x6f, 0x57, 0x00, 0x03, 0x03, 0x05, 0x34, 0x30, 0x36, 0x38, 0x78,
    0x00, 0x6e, 0x69, 0x57, 0x00, 0x53, 0x55, 0x6e, 0x65, 0xd4, 0xfe, 0xff, 0xff, 0xc0, 0x00, 0x02,
    0x0a, 0x04, 0x54, 0x45, 0x53, 0x54,
];

const RECONNECT_B: [u8; 37] = [
    0x02, 0x08, 0x21, 0x00, 0x57, 0x6f, 0x57, 0x00, 0x03, 0x03, 0x05, 0x34, 0x30, 0x43, 0x50, 0x50,
    0x00, 0x58, 0x53, 0x4f, 0x00, 0x55, 0x52, 0x75, 0x72, 0xb4, 0x00, 0x00, 0x00, 0xcb, 0x00, 0x71,
    0x07, 0x03, 0xc3, 0x89, 0x41,
];

fn parse_hex_fixture(text: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16))
        .collect()
}

fn checked_fixture(text: &str, expected: &[u8]) -> Result<Vec<u8>, std::num::ParseIntError> {
    let parsed = parse_hex_fixture(text)?;
    assert_eq!(parsed, expected);
    Ok(parsed)
}

fn logon_metadata() -> ChallengeMetadata {
    ChallengeMetadata {
        platform: [0x36, 0x38, 0x78, 0x00],
        operating_system: [0x6e, 0x69, 0x57, 0x00],
        locale: [0x53, 0x55, 0x6e, 0x65],
        utc_offset_minutes: -300,
        claimed_ip: Ipv4Addr::new(192, 0, 2, 10),
    }
}

fn reconnect_metadata() -> ChallengeMetadata {
    ChallengeMetadata {
        platform: [0x43, 0x50, 0x50, 0x00],
        operating_system: [0x58, 0x53, 0x4f, 0x00],
        locale: [0x55, 0x52, 0x75, 0x72],
        utc_offset_minutes: 180,
        claimed_ip: Ipv4Addr::new(203, 0, 113, 7),
    }
}

fn assert_request_data(
    request: &ChallengeRequest,
    expected_metadata: &ChallengeMetadata,
    expected_name: &str,
    expected_len: usize,
) {
    assert_eq!(request.data().metadata(), expected_metadata);
    assert_eq!(request.data().account_name(), expected_name);
    assert_eq!(
        usize::from(request.data().account_byte_len()),
        expected_name.len()
    );
    assert_eq!(request.encoded_packet_len(), expected_len);
}

#[test]
fn logon_fixture_read_write_and_length_are_independent_exact_bytes() {
    let fixture = checked_fixture(include_str!("fixtures/spec_001/logon-a.hex"), &LOGON_A).unwrap();
    let decoded = ChallengeRequest::decode_packet(&fixture).unwrap();
    assert!(matches!(decoded, ChallengeRequest::Logon(_)));
    assert_eq!(decoded.opcode(), 0x00);
    assert_request_data(&decoded, &logon_metadata(), "TEST", 38);

    let constructed = ChallengeRequest::logon(logon_metadata(), "TEST".to_owned()).unwrap();
    assert!(matches!(constructed, ChallengeRequest::Logon(_)));
    assert_eq!(constructed.encoded_packet_len(), LOGON_A.len());
    assert_eq!(constructed.encode_packet().unwrap(), LOGON_A);
}

#[test]
fn reconnect_fixture_read_write_and_length_are_independent_exact_bytes() {
    let fixture = checked_fixture(
        include_str!("fixtures/spec_001/reconnect-b.hex"),
        &RECONNECT_B,
    )
    .unwrap();
    let decoded = ChallengeRequest::decode_packet(&fixture).unwrap();
    assert!(matches!(decoded, ChallengeRequest::Reconnect(_)));
    assert_eq!(decoded.opcode(), 0x02);
    assert_request_data(&decoded, &reconnect_metadata(), "ÉA", 37);

    let constructed = ChallengeRequest::reconnect(reconnect_metadata(), "ÉA".to_owned()).unwrap();
    assert!(matches!(constructed, ChallengeRequest::Reconnect(_)));
    assert_eq!(constructed.encoded_packet_len(), RECONNECT_B.len());
    assert_eq!(constructed.encode_packet().unwrap(), RECONNECT_B);
}

#[test]
fn logon_fixture_opcode_alone_selects_reconnect_variant() {
    let mut expected = LOGON_A;
    expected[0] = 0x02;
    let decoded = ChallengeRequest::decode_packet(&expected).unwrap();
    assert!(matches!(decoded, ChallengeRequest::Reconnect(_)));
    assert_eq!(decoded.data().metadata(), &logon_metadata());
    assert_eq!(decoded.data().account_name(), "TEST");
    assert_eq!(decoded.encoded_packet_len(), expected.len());
    assert_eq!(decoded.encode_packet().unwrap(), expected);
}

#[test]
fn every_strict_fixture_prefix_is_truncated() {
    for (fixture_id, bytes) in [
        ("S001-LOGON-A", &LOGON_A[..]),
        ("S001-RECONNECT-B", &RECONNECT_B[..]),
    ] {
        for prefix_length in 0..bytes.len() {
            let result = ChallengeRequest::decode_packet(&bytes[..prefix_length]);
            assert!(
                matches!(
                    result,
                    Err(ChallengeError::Read(ReadError::Truncated { .. }))
                ),
                "{fixture_id} prefix length {prefix_length}: {result:?}"
            );
        }
    }
    assert!(ChallengeRequest::decode_packet(&LOGON_A).is_ok());
    assert!(ChallengeRequest::decode_packet(&RECONNECT_B).is_ok());
}

#[test]
fn saved_error_fixtures_keep_typed_values_and_absolute_offsets() {
    let bad_protocol =
        parse_hex_fixture(include_str!("fixtures/spec_001/bad-protocol.hex")).unwrap();
    assert!(matches!(
        ChallengeRequest::decode_packet(&bad_protocol),
        Err(ChallengeError::UnsupportedProtocol { actual: 7 })
    ));

    let bad_name_length =
        parse_hex_fixture(include_str!("fixtures/spec_001/bad-name-length.hex")).unwrap();
    assert!(matches!(
        ChallengeRequest::decode_packet(&bad_name_length),
        Err(ChallengeError::InconsistentNameLength {
            body_length: 34,
            name_bytes: 3
        })
    ));

    let bad_utf8 = parse_hex_fixture(include_str!("fixtures/spec_001/bad-utf8.hex")).unwrap();
    let utf8_error = ChallengeRequest::decode_packet(&bad_utf8).unwrap_err();
    assert!(matches!(
        utf8_error,
        ChallengeError::InvalidAccountUtf8 { offset: 34, .. }
    ));
    assert!(
        Error::source(&utf8_error)
            .and_then(|source| source.downcast_ref::<std::str::Utf8Error>())
            .is_some()
    );

    let trailing = parse_hex_fixture(include_str!("fixtures/spec_001/trailing.hex")).unwrap();
    let trailing_error = ChallengeRequest::decode_packet(&trailing).unwrap_err();
    assert!(matches!(
        Error::source(&trailing_error).and_then(|source| source.downcast_ref::<ReadError>()),
        Some(ReadError::TrailingBytes {
            offset: 38,
            remaining: 1
        })
    ));
}

#[test]
fn both_variants_cover_account_byte_length_boundaries() {
    for (name, expected_name_len) in [
        ("empty", 0_usize),
        ("one", 1),
        ("sixteen", 16),
        ("maximum", 255),
    ] {
        let account_name = "A".repeat(expected_name_len);
        for reconnect in [false, true] {
            let request = if reconnect {
                ChallengeRequest::reconnect(logon_metadata(), account_name.clone()).unwrap()
            } else {
                ChallengeRequest::logon(logon_metadata(), account_name.clone()).unwrap()
            };
            let packet = request.encode_packet().unwrap();
            let expected_body = 30 + expected_name_len;
            let expected_packet = 34 + expected_name_len;
            assert_eq!(
                request.data().account_byte_len(),
                u8::try_from(expected_name_len).unwrap(),
                "{name}"
            );
            assert_eq!(request.encoded_packet_len(), expected_packet, "{name}");
            assert_eq!(packet.len(), expected_packet, "{name}");
            assert_eq!(
                u16::from_le_bytes(packet[2..4].try_into().unwrap()),
                u16::try_from(expected_body).unwrap(),
                "{name}"
            );
            assert_eq!(
                packet[33],
                u8::try_from(expected_name_len).unwrap(),
                "{name}"
            );
            let decoded = ChallengeRequest::decode_packet(&packet).unwrap();
            assert_eq!(decoded.data().account_name(), account_name, "{name}");
            assert_eq!(decoded.opcode(), if reconnect { 0x02 } else { 0x00 });
        }
    }

    let long_unicode = "é".repeat(9);
    assert!(long_unicode.len() > 16);
    let unicode_request = ChallengeRequest::logon(logon_metadata(), long_unicode.clone()).unwrap();
    assert_eq!(unicode_request.data().account_byte_len(), 18);
    assert_eq!(
        ChallengeRequest::decode_packet(&unicode_request.encode_packet().unwrap())
            .unwrap()
            .data()
            .account_name(),
        long_unicode
    );

    for reconnect in [false, true] {
        let error = if reconnect {
            ChallengeRequest::reconnect(logon_metadata(), "A".repeat(256)).unwrap_err()
        } else {
            ChallengeRequest::logon(logon_metadata(), "A".repeat(256)).unwrap_err()
        };
        assert!(matches!(
            error,
            ChallengeError::AccountNameTooLong {
                actual: 256,
                maximum: 255
            }
        ));
    }
}

#[test]
fn saved_literal_empty_embedded_nul_and_maximum_name_cases_read_and_write() {
    let cases = [
        (
            "L001-LOGON-EMPTY",
            include_str!("fixtures/spec_001/logon-empty.hex"),
            String::new(),
            false,
            34,
        ),
        (
            "L001-RECONNECT-NUL",
            include_str!("fixtures/spec_001/reconnect-nul.hex"),
            "A\0B".to_owned(),
            true,
            37,
        ),
        (
            "L001-LOGON-MAX",
            include_str!("fixtures/spec_001/logon-max.hex"),
            "A".repeat(255),
            false,
            289,
        ),
    ];
    for (fixture_id, fixture_text, account_name, reconnect, expected_len) in cases {
        let packet = parse_hex_fixture(fixture_text).unwrap();
        assert_eq!(packet.len(), expected_len, "{fixture_id}");
        let decoded = ChallengeRequest::decode_packet(&packet).unwrap();
        assert_eq!(
            decoded.opcode(),
            if reconnect { 0x02 } else { 0x00 },
            "{fixture_id}"
        );
        assert_eq!(decoded.data().metadata(), &logon_metadata(), "{fixture_id}");
        assert_eq!(decoded.data().account_name(), account_name, "{fixture_id}");
        let constructed = if reconnect {
            ChallengeRequest::reconnect(logon_metadata(), account_name)
        } else {
            ChallengeRequest::logon(logon_metadata(), account_name)
        }
        .unwrap();
        assert_eq!(constructed.encode_packet().unwrap(), packet, "{fixture_id}");
        assert_eq!(
            constructed.encoded_packet_len(),
            expected_len,
            "{fixture_id}"
        );
    }
}

#[test]
fn invalid_declared_body_lengths_fail_before_body_reads() {
    for (label, body_length) in [
        ("zero", 0),
        ("below minimum", 29),
        ("above maximum", 286),
        ("u16 max", u16::MAX),
    ] {
        let packet = [
            0x00,
            0x08,
            body_length.to_le_bytes()[0],
            body_length.to_le_bytes()[1],
        ];
        assert!(
            matches!(
                ChallengeRequest::decode_packet(&packet),
                Err(ChallengeError::InvalidBodyLength { actual, .. }) if actual == body_length
            ),
            "{label}"
        );
    }
}

#[test]
fn off_by_one_and_contradictory_name_lengths_are_rejected() {
    for (label, declared_body, append_byte) in
        [("one short", 33_u16, false), ("one long", 35, true)]
    {
        let mut packet = LOGON_A.to_vec();
        if append_byte {
            packet.push(0);
        } else {
            packet.truncate(37);
        }
        packet[2..4].copy_from_slice(&declared_body.to_le_bytes());
        assert!(
            matches!(
                ChallengeRequest::decode_packet(&packet),
                Err(ChallengeError::InconsistentNameLength {
                    body_length,
                    name_bytes: 4
                }) if body_length == declared_body
            ),
            "{label}"
        );
    }

    for name_bytes in [3_u8, 5, u8::MAX] {
        let mut packet = LOGON_A;
        packet[33] = name_bytes;
        assert!(matches!(
            ChallengeRequest::decode_packet(&packet),
            Err(ChallengeError::InconsistentNameLength {
                body_length: 34,
                name_bytes: actual
            }) if actual == name_bytes
        ));
    }

    let mut minimum_body = LOGON_A;
    minimum_body[2..4].copy_from_slice(&30_u16.to_le_bytes());
    assert!(matches!(
        ChallengeRequest::decode_packet(&minimum_body),
        Err(ChallengeError::InconsistentNameLength {
            body_length: 30,
            name_bytes: 4
        })
    ));
}

#[test]
fn opcode_protocol_client_tuple_and_game_tag_mutations_are_typed() {
    for opcode in [0x01, 0x03, 0x10, 0xff] {
        let mut packet = LOGON_A;
        packet[0] = opcode;
        assert!(matches!(
            ChallengeRequest::decode_packet(&packet),
            Err(ChallengeError::UnexpectedOpcode { actual }) if actual == opcode
        ));
    }

    let mut unsupported_protocol = LOGON_A;
    unsupported_protocol[1] = 7;
    assert!(matches!(
        ChallengeRequest::decode_packet(&unsupported_protocol),
        Err(ChallengeError::UnsupportedProtocol { actual: 7 })
    ));

    for (version_offset, expected_version) in
        [(8_usize, [4, 3, 5]), (9, [3, 4, 5]), (10, [3, 3, 6])]
    {
        let mut packet = LOGON_A;
        packet[version_offset] = expected_version[version_offset - 8];
        assert!(matches!(
            ChallengeRequest::decode_packet(&packet),
            Err(ChallengeError::UnsupportedClient {
                version,
                build: 12_340
            }) if version == expected_version
        ));
    }

    let mut unsupported_build = LOGON_A;
    unsupported_build[11..13].copy_from_slice(&12_341_u16.to_le_bytes());
    assert!(matches!(
        ChallengeRequest::decode_packet(&unsupported_build),
        Err(ChallengeError::UnsupportedClient {
            version: [3, 3, 5],
            build: 12_341
        })
    ));

    for game_offset in 4..8 {
        let mut packet = LOGON_A;
        packet[game_offset] ^= 0x01;
        let mut expected_tag = *b"WoW\0";
        expected_tag[game_offset - 4] ^= 0x01;
        assert!(matches!(
            ChallengeRequest::decode_packet(&packet),
            Err(ChallengeError::InvalidGameTag { actual }) if actual == expected_tag
        ));
    }
}

#[test]
fn names_preserve_case_unicode_and_embedded_nul_without_normalization() {
    for account_name in ["lower", "MiXeD", "é界", "A\0B"] {
        let request =
            ChallengeRequest::reconnect(logon_metadata(), account_name.to_owned()).unwrap();
        let packet = request.encode_packet().unwrap();
        let decoded = ChallengeRequest::decode_packet(&packet).unwrap();
        assert_eq!(decoded.data().account_name(), account_name);
        assert_eq!(
            decoded.data().account_byte_len(),
            u8::try_from(account_name.len()).unwrap()
        );
        assert_eq!(decoded.encode_packet().unwrap(), packet);
    }
}

#[test]
fn invalid_utf8_is_rejected_with_precise_account_byte_offset() {
    let mut packet = LOGON_A;
    packet[34] = 0xff;
    assert!(matches!(
        ChallengeRequest::decode_packet(&packet),
        Err(ChallengeError::InvalidAccountUtf8 { offset: 34, .. })
    ));
}

#[test]
fn signed_timezone_and_network_order_ipv4_bytes_are_exact() {
    for (utc_offset_minutes, expected_timezone) in [
        (0, [0x00, 0x00, 0x00, 0x00]),
        (180, [0xb4, 0x00, 0x00, 0x00]),
        (-300, [0xd4, 0xfe, 0xff, 0xff]),
        (i32::MIN, [0x00, 0x00, 0x00, 0x80]),
        (i32::MAX, [0xff, 0xff, 0xff, 0x7f]),
    ] {
        let metadata = ChallengeMetadata {
            platform: [1, 2, 3, 4],
            operating_system: [5, 6, 7, 8],
            locale: [9, 10, 11, 12],
            utc_offset_minutes,
            claimed_ip: Ipv4Addr::new(203, 0, 113, 7),
        };
        let request = ChallengeRequest::logon(metadata, "Z".to_owned()).unwrap();
        let packet = request.encode_packet().unwrap();
        assert_eq!(&packet[25..29], &expected_timezone);
        assert_eq!(&packet[29..33], &[203, 0, 113, 7]);
        assert_eq!(
            ChallengeRequest::decode_packet(&packet)
                .unwrap()
                .data()
                .metadata(),
            &metadata
        );
    }
}

#[test]
fn unknown_platform_os_and_locale_tags_round_trip_without_loss() {
    let known = logon_metadata();
    for (tag_field, offset) in [
        ("platform", 13..17),
        ("operating_system", 17..21),
        ("locale", 21..25),
    ] {
        let mut metadata = known;
        let unknown = [0xf1, 0xa2, 0x3c, 0x4d];
        match tag_field {
            "platform" => metadata.platform = unknown,
            "operating_system" => metadata.operating_system = unknown,
            "locale" => metadata.locale = unknown,
            _ => unreachable!(),
        }
        let request = ChallengeRequest::logon(metadata, "Tag".to_owned()).unwrap();
        let packet = request.encode_packet().unwrap();
        assert_eq!(&packet[offset], &unknown, "{tag_field}");
        let decoded = ChallengeRequest::decode_packet(&packet).unwrap();
        assert_eq!(decoded.data().metadata(), &metadata, "{tag_field}");
        assert_eq!(decoded.encode_packet().unwrap(), packet, "{tag_field}");
    }
}

#[test]
fn arbitrary_bytes_never_panic_and_successful_packets_reencode_exactly() {
    proptest!(|(input in proptest::collection::vec(any::<u8>(), 0..=320))| {
        if let Ok(decoded) = ChallengeRequest::decode_packet(&input) {
            let encoded = decoded.encode_packet().unwrap();
            prop_assert_eq!(&encoded, &input);
            prop_assert_eq!(decoded.encoded_packet_len(), encoded.len());
        }
    });
}

#[test]
fn structured_metadata_and_utf8_names_preserve_all_representable_values() {
    proptest!(|(platform in any::<[u8; 4]>(),
                operating_system in any::<[u8; 4]>(),
                locale in any::<[u8; 4]>(),
                utc_offset_minutes in any::<i32>(),
                ip_octets in any::<[u8; 4]>(),
                reconnect in any::<bool>(),
                characters in proptest::collection::vec(any::<char>(), 0..=150))| {
            let account_name: String = characters.into_iter().collect();
            let metadata = ChallengeMetadata {
                platform,
                operating_system,
                locale,
                utc_offset_minutes,
                claimed_ip: Ipv4Addr::from(ip_octets),
            };
            if account_name.len() > usize::from(u8::MAX) {
                let result = if reconnect {
                    ChallengeRequest::reconnect(metadata, account_name.clone())
                } else {
                    ChallengeRequest::logon(metadata, account_name.clone())
                };
                let Err(ChallengeError::AccountNameTooLong { actual, maximum }) = result else {
                    prop_assert!(false);
                    return Ok(());
                };
                prop_assert_eq!(actual, account_name.len());
                prop_assert_eq!(maximum, 255);
            } else {
                let request = if reconnect {
                    ChallengeRequest::reconnect(metadata, account_name.clone())
                } else {
                    ChallengeRequest::logon(metadata, account_name.clone())
                }.unwrap();
                let packet = request.encode_packet().unwrap();
                prop_assert_eq!(request.data().metadata(), &metadata);
                prop_assert_eq!(request.data().account_name(), account_name.as_str());
                prop_assert_eq!(
                    usize::from(request.data().account_byte_len()),
                    account_name.len()
                );
                prop_assert_eq!(
                    request.encoded_packet_len(),
                    34_usize.saturating_add(account_name.len())
                );
                let decoded = ChallengeRequest::decode_packet(&packet).unwrap();
                prop_assert_eq!(&decoded, &request);
                prop_assert_eq!(decoded.encode_packet().unwrap(), packet);
            }
    });
}

#[test]
fn structured_all_u8_name_lengths_produce_exact_complete_packets() {
    proptest!(|(name_bytes in any::<u8>())| {
        let mut packet = LOGON_A.to_vec();
        packet[33] = name_bytes;
        let expected_packet_len = 34_usize.saturating_add(usize::from(name_bytes));
        packet.resize(expected_packet_len, 0);
        let body_length = 30_u16.saturating_add(u16::from(name_bytes));
        packet[2..4].copy_from_slice(&body_length.to_le_bytes());
        let decoded = ChallengeRequest::decode_packet(&packet).unwrap();
        prop_assert_eq!(decoded.data().account_byte_len(), name_bytes);
        prop_assert_eq!(decoded.encoded_packet_len(), expected_packet_len);
        prop_assert_eq!(decoded.encode_packet().unwrap(), packet);
    });
}

#[test]
fn shared_errors_remain_accessible_through_public_error_sources() {
    let mut trailing = LOGON_A.to_vec();
    trailing.push(0);
    let error = ChallengeRequest::decode_packet(&trailing).unwrap_err();
    let source = Error::source(&error).unwrap();
    assert!(source.downcast_ref::<ReadError>().is_some());
    assert!(!error.to_string().contains("TEST"));
}

#[test]
fn public_challenge_data_has_no_unchecked_constructor_surface() {
    fn assert_data_type(_: &ChallengeData) {}
    let request = ChallengeRequest::logon(logon_metadata(), "safe".to_owned()).unwrap();
    assert_data_type(request.data());
}
