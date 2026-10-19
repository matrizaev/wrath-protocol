//! Public byte-level acceptance tests for SPEC-005 realm-list packets.

use proptest::prelude::any;
use proptest::test_runner::TestCaseError;
use proptest::{prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::login::messages::{
    AdvertisedBuild, CmsgRealmListRequest, Realm, RealmFields, RealmListError, SmsgRealmListReply,
};
use wrath_protocol::types::{F32Bits, PrimitiveError, WireCString};

fn fixture(text: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16))
        .collect()
}

fn wire_string(bytes: &[u8]) -> Result<WireCString, PrimitiveError> {
    WireCString::try_from_bytes(bytes)
}

fn realm(
    kind: u8,
    locked: u8,
    extra_flags: u8,
    name: &[u8],
    address: &[u8],
    details: (u32, u8, u8, u8, Option<AdvertisedBuild>),
) -> Result<Realm, RealmListError> {
    let (population, character_count, category, id, build) = details;
    Realm::try_from(RealmFields {
        kind,
        locked,
        extra_flags,
        name: wire_string(name)?,
        address: wire_string(address)?,
        population: F32Bits::from_bits(population),
        character_count,
        category,
        id,
        build,
    })
}

fn assert_every_prefix_fails(packet: &[u8]) {
    for prefix_length in 0..packet.len() {
        let prefix = packet.get(..prefix_length);
        assert!(
            prefix.is_some_and(|bytes| SmsgRealmListReply::decode_packet(bytes).is_err()),
            "prefix {prefix_length} unexpectedly decoded"
        );
    }
}

fn assert_every_request_prefix_fails(packet: &[u8]) {
    for prefix_length in 0..packet.len() {
        let prefix = packet.get(..prefix_length);
        assert!(
            prefix.is_some_and(|bytes| CmsgRealmListRequest::decode_packet(bytes).is_err()),
            "prefix {prefix_length} unexpectedly decoded"
        );
    }
}

#[test]
fn client_realm_list_request_reads_writes_raw_word_and_exact_size()
-> Result<(), Box<dyn std::error::Error>> {
    let bytes = fixture(include_str!("fixtures/spec_005/request-raw.hex"))?;
    let expected = CmsgRealmListRequest {
        reserved: 0x1122_3344,
    };
    let decoded = CmsgRealmListRequest::decode_packet(&bytes)?;
    assert_eq!(decoded, expected);
    assert_eq!(decoded.reserved, 0x1122_3344);
    assert_eq!(decoded.opcode(), 0x10);
    assert_eq!(decoded.encoded_packet_len(), 5);
    assert_eq!(expected.encode_packet()?, bytes);
    assert_every_request_prefix_fails(&bytes);

    let zero_bytes = fixture(include_str!("fixtures/spec_005/request.hex"))?;
    let zero_request = CmsgRealmListRequest { reserved: 0 };
    assert_eq!(
        CmsgRealmListRequest::decode_packet(&zero_bytes)?,
        zero_request
    );
    assert_eq!(zero_request.encode_packet()?, zero_bytes);
    assert_every_request_prefix_fails(&zero_bytes);

    let mut trailing = bytes;
    trailing.push(0);
    assert!(matches!(
        CmsgRealmListRequest::decode_packet(&trailing),
        Err(RealmListError::Read(ReadError::TrailingBytes {
            offset: 5,
            remaining: 1,
        }))
    ));
    assert!(matches!(
        CmsgRealmListRequest::decode_packet(&[0x11, 0, 0, 0, 0]),
        Err(RealmListError::UnexpectedOpcode { actual: 0x11 })
    ));
    Ok(())
}

#[test]
fn same_opcode_keeps_request_and_reply_layouts_directional()
-> Result<(), Box<dyn std::error::Error>> {
    let request = fixture(include_str!("fixtures/spec_005/request.hex"))?;
    assert!(matches!(
        SmsgRealmListReply::decode_packet(&request),
        Err(RealmListError::InvalidBodyLength {
            actual: 0,
            minimum: 8,
        })
    ));

    let reply = fixture(include_str!("fixtures/spec_005/empty-zero.hex"))?;
    assert!(matches!(
        CmsgRealmListRequest::decode_packet(&reply),
        Err(RealmListError::Read(ReadError::TrailingBytes {
            offset: 5,
            remaining: 6,
        }))
    ));
    Ok(())
}

#[test]
fn server_empty_replies_preserve_both_footer_literals() -> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        (
            "REALM-EMPTY-ZERO",
            include_str!("fixtures/spec_005/empty-zero.hex"),
            0,
        ),
        (
            "REALM-EMPTY-AC",
            include_str!("fixtures/spec_005/empty-ac.hex"),
            0x10,
        ),
    ];
    for (label, text, footer) in cases {
        let bytes = fixture(text)?;
        let expected = SmsgRealmListReply::try_new(0, Vec::new(), footer)?;
        let decoded = SmsgRealmListReply::decode_packet(&bytes)?;
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.realms(), &[], "{label}");
        assert_eq!(decoded.header(), 0, "{label}");
        assert_eq!(decoded.footer(), footer, "{label}");
        assert_eq!(decoded.body_length(), 8, "{label}");
        assert_eq!(decoded.opcode(), 0x10, "{label}");
        assert_eq!(decoded.encoded_packet_len(), 11, "{label}");
        assert_eq!(expected.encode_packet()?, bytes, "{label}");
        assert_every_prefix_fails(&bytes);
    }
    Ok(())
}

#[test]
fn server_advertised_build_reply_matches_independent_literal()
-> Result<(), Box<dyn std::error::Error>> {
    let bytes = fixture(include_str!("fixtures/spec_005/advertised-build.hex"))?;
    let expected_realm = realm(
        0,
        1,
        0,
        b"A",
        b"1:2",
        (
            0x3f80_0000,
            2,
            1,
            7,
            Some(AdvertisedBuild::new([3, 3, 5], 12_340)),
        ),
    )?;
    let expected = SmsgRealmListReply::try_new(0, vec![expected_realm], 0x0010)?;
    let decoded = SmsgRealmListReply::decode_packet(&bytes)?;
    assert_eq!(decoded, expected);
    assert_eq!(decoded.body_length(), 29);
    assert_eq!(decoded.encoded_packet_len(), 32);
    let decoded_realm = decoded.realms().first().ok_or("missing realm")?;
    assert_eq!(decoded_realm.kind(), 0);
    assert_eq!(decoded_realm.locked(), 1);
    assert_eq!(decoded_realm.flags(), 0x04);
    assert_eq!(decoded_realm.name().as_bytes(), b"A");
    assert_eq!(decoded_realm.address().as_bytes(), b"1:2");
    assert_eq!(decoded_realm.population().bits(), 0x3f80_0000);
    assert_eq!(decoded_realm.character_count(), 2);
    assert_eq!(decoded_realm.category(), 1);
    assert_eq!(decoded_realm.id(), 7);
    let build = decoded_realm.build().ok_or("missing advertised build")?;
    assert_eq!(build.version(), [3, 3, 5]);
    assert_eq!(build.build(), 12_340);
    assert_eq!(expected.encode_packet()?, bytes);
    assert_every_prefix_fails(&bytes);
    Ok(())
}

#[test]
fn server_unequal_records_preserve_raw_fields_and_wire_order()
-> Result<(), Box<dyn std::error::Error>> {
    let bytes = fixture(include_str!("fixtures/spec_005/unequal-raw.hex"))?;
    let first = realm(
        0xfe,
        0xfe,
        0xfb,
        &[0xff, b'A'],
        &[b'1', 0xff],
        (0x7fc1_2345, 0xff, 0xfd, 0xfc, None),
    )?;
    let second = realm(
        0,
        1,
        0,
        b"A",
        b"1:2",
        (
            0x7f80_0000,
            1,
            2,
            3,
            Some(AdvertisedBuild::new([3, 3, 5], 12_340)),
        ),
    )?;
    let expected = SmsgRealmListReply::try_new(0x1122_3344, vec![first, second], 0xbeef)?;
    let decoded = SmsgRealmListReply::decode_packet(&bytes)?;
    assert_eq!(decoded, expected);
    assert_eq!(decoded.header(), 0x1122_3344);
    assert_eq!(decoded.footer(), 0xbeef);
    assert_eq!(decoded.realms().len(), 2);
    let first = decoded.realms().first().ok_or("missing first realm")?;
    assert_eq!(first.flags(), 0xfb);
    assert_eq!(first.name().as_bytes(), &[0xff, b'A']);
    assert_eq!(first.address().as_bytes(), &[b'1', 0xff]);
    assert_eq!(first.population().bits(), 0x7fc1_2345);
    assert_eq!(first.locked(), 0xfe);
    assert_eq!(first.category(), 0xfd);
    assert_eq!(expected.encode_packet()?, bytes);
    assert_every_prefix_fails(&bytes);
    Ok(())
}

#[test]
fn realm_strings_accept_native_maximum_and_reject_maximum_plus_one()
-> Result<(), Box<dyn std::error::Error>> {
    let maximum = fixture(include_str!("fixtures/spec_005/string-max.hex"))?;
    let expected_realm = realm(
        0,
        0,
        0,
        &vec![0x41; 255],
        &vec![0x42; 255],
        (0x3f80_0000, 0, 0, 0, None),
    )?;
    let expected = SmsgRealmListReply::try_new(0, vec![expected_realm], 0)?;
    let decoded = SmsgRealmListReply::decode_packet(&maximum)?;
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_packet_len(), 533);
    assert_eq!(expected.encode_packet()?, maximum);
    assert_every_prefix_fails(&maximum);

    let too_long = fixture(include_str!("fixtures/spec_005/string-too-long.hex"))?;
    assert!(matches!(
        SmsgRealmListReply::decode_packet(&too_long),
        Err(RealmListError::RealmStringTooLong {
            field: "name",
            actual: 256,
            maximum: 255,
        })
    ));
    assert!(matches!(
        realm(0, 0, 0, &vec![0x41; 256], b"", (0, 0, 0, 0, None)),
        Err(RealmListError::RealmStringTooLong {
            field: "name",
            actual: 256,
            maximum: 255,
        })
    ));
    assert!(matches!(
        realm(0, 0, 0, b"", &vec![0x42; 256], (0, 0, 0, 0, None)),
        Err(RealmListError::RealmStringTooLong {
            field: "address",
            actual: 256,
            maximum: 255,
        })
    ));
    Ok(())
}

#[test]
fn realm_reply_protects_footer_and_build_boundaries() -> Result<(), Box<dyn std::error::Error>> {
    let name_unterminated = fixture(include_str!("fixtures/spec_005/name-unterminated.hex"))?;
    assert!(matches!(
        SmsgRealmListReply::decode_packet(&name_unterminated),
        Err(RealmListError::Primitive(PrimitiveError::Read(
            ReadError::MissingTerminator { .. },
        )))
    ));
    let address_unterminated = fixture(include_str!("fixtures/spec_005/address-unterminated.hex"))?;
    assert!(matches!(
        SmsgRealmListReply::decode_packet(&address_unterminated),
        Err(RealmListError::Primitive(PrimitiveError::Read(
            ReadError::MissingTerminator { .. },
        )))
    ));
    let count_precedes_strings =
        fixture(include_str!("fixtures/spec_005/string-unterminated.hex"))?;
    assert!(matches!(
        SmsgRealmListReply::decode_packet(&count_precedes_strings),
        Err(RealmListError::InfeasibleCount {
            count: 1,
            minimum_bytes: 12,
            remaining: 6,
        })
    ));

    let build_short = fixture(include_str!("fixtures/spec_005/build-short.hex"))?;
    assert!(matches!(
        SmsgRealmListReply::decode_packet(&build_short),
        Err(RealmListError::Read(ReadError::Truncated {
            offset: 25,
            needed: 5,
            remaining: 4,
        }))
    ));
    Ok(())
}

#[test]
fn realm_count_feasibility_is_checked_before_allocation() -> Result<(), Box<dyn std::error::Error>>
{
    let impossible = fixture(include_str!("fixtures/spec_005/count-impossible.hex"))?;
    assert!(matches!(
        SmsgRealmListReply::decode_packet(&impossible),
        Err(RealmListError::InfeasibleCount {
            count: 65_535,
            minimum_bytes: 786_420,
            remaining: 0,
        })
    ));

    let over_feasible = fixture(include_str!("fixtures/spec_005/count-over-feasible.hex"))?;
    assert!(matches!(
        SmsgRealmListReply::decode_packet(&over_feasible),
        Err(RealmListError::InfeasibleCount {
            count: 5_461,
            minimum_bytes: 65_532,
            remaining: 65_520,
        })
    ));

    let unterminated = fixture(include_str!("fixtures/spec_005/string-unterminated.hex"))?;
    assert!(matches!(
        SmsgRealmListReply::decode_packet(&unterminated),
        Err(RealmListError::InfeasibleCount { count: 1, .. })
    ));
    Ok(())
}

#[test]
fn maximum_feasible_realm_count_reads_writes_and_sizes_exactly()
-> Result<(), Box<dyn std::error::Error>> {
    let bytes = fixture(include_str!("fixtures/spec_005/count-max.hex"))?;
    let decoded = SmsgRealmListReply::decode_packet(&bytes)?;
    assert_eq!(decoded.realms().len(), 5_460);
    assert_eq!(decoded.body_length(), 65_528);
    assert_eq!(decoded.encoded_packet_len(), 65_531);
    assert!(decoded.realms().iter().all(|record| {
        record.kind() == 0
            && record.locked() == 0
            && record.flags() == 0
            && record.name().as_bytes().is_empty()
            && record.address().as_bytes().is_empty()
            && record.population().bits() == 0
            && record.character_count() == 0
            && record.category() == 0
            && record.id() == 0
            && record.build().is_none()
    }));
    assert_eq!(decoded.encode_packet()?, bytes);
    assert_every_prefix_fails(&bytes);
    Ok(())
}

#[test]
fn maximum_body_and_aggregate_plus_one_are_checked() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = fixture(include_str!("fixtures/spec_005/body-max.hex"))?;
    let decoded = SmsgRealmListReply::decode_packet(&bytes)?;
    assert_eq!(decoded.realms().len(), 129);
    assert_eq!(decoded.body_length(), u16::MAX);
    assert_eq!(decoded.encoded_packet_len(), 65_538);
    assert_eq!(decoded.encode_packet()?, bytes);
    assert_every_prefix_fails(&bytes);

    let common = realm(
        0,
        0,
        0,
        &vec![0x41; 255],
        &vec![0x42; 241],
        (0x3f80_0000, 0, 0, 0, None),
    )?;
    let final_record = realm(
        0,
        0,
        0,
        &vec![0x41; 255],
        &vec![0x42; 236],
        (0x3f80_0000, 0, 0, 0, None),
    )?;
    let mut maximum_records = vec![common.clone(); 128];
    maximum_records.push(final_record);
    let maximum_reply = SmsgRealmListReply::try_new(0, maximum_records, 0x0010)?;
    assert_eq!(maximum_reply.body_length(), u16::MAX);

    let larger_final = realm(
        0,
        0,
        0,
        &vec![0x41; 255],
        &vec![0x42; 237],
        (0x3f80_0000, 0, 0, 0, None),
    )?;
    let mut oversized_records = vec![common; 128];
    oversized_records.push(larger_final);
    assert!(matches!(
        SmsgRealmListReply::try_new(0, oversized_records, 0),
        Err(RealmListError::BodyTooLong {
            actual: 65_536,
            maximum: 65_535,
        })
    ));

    let empty = realm(0, 0, 0, b"", b"", (0, 0, 0, 0, None))?;
    assert!(matches!(
        SmsgRealmListReply::try_new(0, vec![empty; 5_461], 0),
        Err(RealmListError::BodyTooLong {
            actual: 65_540,
            maximum: 65_535,
        })
    ));
    Ok(())
}

#[test]
fn realm_constructor_rejects_derived_flag_and_count_width_overflow()
-> Result<(), Box<dyn std::error::Error>> {
    let invalid_flags = realm(0, 0, 0x04, b"", b"", (0, 0, 0, 0, None));
    assert!(matches!(
        invalid_flags,
        Err(RealmListError::InvalidExtraFlags { actual: 0x04 })
    ));

    let record = realm(0, 0, 0, b"", b"", (0, 0, 0, 0, None))?;
    assert!(matches!(
        SmsgRealmListReply::try_new(0, vec![record; 65_536], 0),
        Err(RealmListError::TooManyRealms {
            actual: 65_536,
            maximum: 65_535,
        })
    ));
    Ok(())
}

#[test]
fn realm_packet_length_errors_and_wire_primitives_are_typed()
-> Result<(), Box<dyn std::error::Error>> {
    let too_small = fixture(include_str!("fixtures/spec_005/body-too-small.hex"))?;
    assert!(matches!(
        SmsgRealmListReply::decode_packet(&too_small),
        Err(RealmListError::InvalidBodyLength {
            actual: 7,
            minimum: 8,
        })
    ));

    let mut short_body = fixture(include_str!("fixtures/spec_005/empty-zero.hex"))?;
    short_body.pop();
    assert!(matches!(
        SmsgRealmListReply::decode_packet(&short_body),
        Err(RealmListError::Read(ReadError::Truncated {
            offset: 3,
            needed: 8,
            remaining: 7,
        }))
    ));

    let mut trailing = fixture(include_str!("fixtures/spec_005/empty-zero.hex"))?;
    trailing.push(0);
    assert!(matches!(
        SmsgRealmListReply::decode_packet(&trailing),
        Err(RealmListError::Read(ReadError::TrailingBytes {
            offset: 11,
            remaining: 1,
        }))
    ));
    assert!(matches!(
        WireCString::try_from(vec![b'A', 0, b'B']),
        Err(PrimitiveError::InteriorNul { offset: 1 })
    ));

    let signed_zero = fixture(include_str!("fixtures/spec_005/signed-zero.hex"))?;
    let signed_zero_reply = SmsgRealmListReply::decode_packet(&signed_zero)?;
    let signed_zero_realm = signed_zero_reply.realms().first().ok_or("missing realm")?;
    assert_eq!(signed_zero_realm.population().bits(), 0x8000_0000);
    assert_eq!(signed_zero_reply.encode_packet()?, signed_zero);
    assert_every_prefix_fails(&signed_zero);

    let negative_zero = F32Bits::from_f32(-0.0);
    assert_eq!(negative_zero.bits(), 0x8000_0000);
    assert_eq!(negative_zero, F32Bits::from_bits(0x8000_0000));
    assert_ne!(negative_zero, F32Bits::from_bits(0));
    assert_eq!(
        F32Bits::from_bits(0x7fc1_2345).as_f32().to_bits(),
        0x7fc1_2345
    );
    Ok(())
}

proptest! {
    #[test]
    fn realm_list_arbitrary_packets_never_panic(input in proptest::collection::vec(any::<u8>(), 0..2048)) {
        if let Ok(request) = CmsgRealmListRequest::decode_packet(&input) {
            let encoded = request
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.as_slice(), input.as_slice());
        }
        if let Ok(reply) = SmsgRealmListReply::decode_packet(&input) {
            let encoded = reply
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded.as_slice(), input.as_slice());
        }
    }

    #[test]
    fn realm_list_structured_length_and_count_mutations_are_rejected(
        body_length in any::<u16>(),
        count in any::<u16>(),
    ) {
        let mut packet = fixture(include_str!("fixtures/spec_005/empty-zero.hex"))
            .map_err(|error| TestCaseError::fail(error.to_string()))?;
        if let Some(length) = packet.get_mut(1..3) {
            length.copy_from_slice(&body_length.to_le_bytes());
        }
        if let Some(count_bytes) = packet.get_mut(7..9) {
            count_bytes.copy_from_slice(&count.to_le_bytes());
        }
        if let Ok(decoded) = SmsgRealmListReply::decode_packet(&packet) {
            let encoded = decoded
                .encode_packet()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(encoded, packet);
        }
    }
}
