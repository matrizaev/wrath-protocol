//! Public wire-primitive acceptance tests for SPEC-009.

use proptest::prelude::*;
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{
    F32Bits, Guid, PackedCalendarTime, PackedRotation, PackedVector3, PrimitiveError, U48, Vector2,
    Vector3, Vector4, WireCString, WireSizedNul,
};

#[expect(
    clippy::unwrap_used,
    reason = "checked-in primitive fixtures contain valid hexadecimal"
)]
fn parse_hex_fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "prefixes are sliced only at lengths within the fixture boundary"
)]
fn assert_fixed_prefixes_truncate<T>(
    bytes: &[u8],
    decode: impl Fn(&[u8]) -> Result<T, PrimitiveError>,
    fixture_id: &str,
) {
    for length in 0..bytes.len() {
        let prefix = bytes.get(..length).unwrap();
        assert!(
            matches!(
                decode(prefix),
                Err(PrimitiveError::Read(ReadError::Truncated { .. }))
            ),
            "{fixture_id} prefix length {length}"
        );
    }
    let mut with_trailing = bytes.to_vec();
    with_trailing.push(0);
    assert!(
        matches!(
            decode(&with_trailing),
            Err(PrimitiveError::Read(ReadError::TrailingBytes {
                offset,
                remaining: 1,
            })) if offset == bytes.len()
        ),
        "{fixture_id} trailing byte"
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture table supplies valid bytes and canonical GUID encodings"
)]
fn assert_guid_fixture(text: &str, expected: Guid, canonical_text: &str, fixture_id: &str) {
    let bytes = parse_hex_fixture(text);
    let canonical = parse_hex_fixture(canonical_text);
    let decoded = Guid::decode_packed(&bytes).unwrap();
    assert_eq!(decoded, expected, "{fixture_id} read");
    assert_eq!(
        expected.encode_packed().unwrap(),
        canonical,
        "{fixture_id} write"
    );
    assert_eq!(
        expected.encoded_packed_len(),
        canonical.len(),
        "{fixture_id} length"
    );
    assert_fixed_prefixes_truncate(&bytes, Guid::decode_packed, fixture_id);
}

#[test]
fn guid_full_and_all_packed_fixture_bytes_match_wire_contract() {
    assert_guid_fixture(
        include_str!("fixtures/spec_009/guid-zero.hex"),
        Guid::new(0),
        include_str!("fixtures/spec_009/guid-zero.hex"),
        "P009-GUID-ZERO",
    );
    assert_guid_fixture(
        include_str!("fixtures/spec_009/guid-high.hex"),
        Guid::new(0x0100_0000_0000_0000),
        include_str!("fixtures/spec_009/guid-high.hex"),
        "P009-GUID-HIGH",
    );
    assert_guid_fixture(
        include_str!("fixtures/spec_009/guid-mixed.hex"),
        Guid::new(0x0100_0000_0000_0008),
        include_str!("fixtures/spec_009/guid-mixed.hex"),
        "P009-GUID-MIXED",
    );
    assert_guid_fixture(
        include_str!("fixtures/spec_009/guid-full.hex"),
        Guid::new(0x0807_0605_0403_0201),
        include_str!("fixtures/spec_009/guid-full.hex"),
        "P009-GUID-FULL",
    );
    assert_guid_fixture(
        include_str!("fixtures/spec_009/guid-present-zero.hex"),
        Guid::new(0),
        include_str!("fixtures/spec_009/guid-zero.hex"),
        "P009-GUID-PRESENT-ZERO",
    );
    assert_guid_fixture(
        include_str!("fixtures/spec_009/guid-high-present-zero.hex"),
        Guid::new(0x0100_0000_0000_0000),
        include_str!("fixtures/spec_009/guid-high.hex"),
        "P009-GUID-HIGH-PRESENT-ZERO",
    );

    let full = parse_hex_fixture(include_str!("fixtures/spec_009/guid-full-le.hex"));
    let expected = Guid::new(0x0807_0605_0403_0201);
    assert_eq!(Guid::decode_full(&full).unwrap(), expected);
    assert_eq!(expected.to_full_bytes().as_slice(), full.as_slice());
    assert_fixed_prefixes_truncate(&full, Guid::decode_full, "P009-GUID-FULL-LE");

    let short = parse_hex_fixture(include_str!("fixtures/spec_009/guid-short.hex"));
    assert!(matches!(
        Guid::decode_packed(&short),
        Err(PrimitiveError::Read(ReadError::Truncated {
            offset: 1,
            needed: 1,
            remaining: 0,
        }))
    ));
    let trailing = parse_hex_fixture(include_str!("fixtures/spec_009/guid-trailing.hex"));
    assert!(matches!(
        Guid::decode_packed(&trailing),
        Err(PrimitiveError::Read(ReadError::TrailingBytes {
            offset: 1,
            remaining: 1,
        }))
    ));
}

#[test]
fn packed_guid_decodes_every_mask_with_independent_octet_values() {
    for mask in 0_u8..=u8::MAX {
        let mut encoded = vec![mask];
        let mut full_bytes = [0_u8; 8];
        let octets = [0x11, 0x23, 0x35, 0x47, 0x59, 0x6B, 0x7D, 0x8F];

        for (index, slot) in full_bytes.iter_mut().enumerate() {
            if mask & (1_u8 << index) != 0 {
                let octet = *octets.get(index).unwrap();
                *slot = octet;
                encoded.push(octet);
            }
        }

        let expected = Guid::from_full_bytes(full_bytes);
        let decoded = Guid::decode_packed(&encoded).unwrap();
        assert_eq!(decoded, expected, "mask {mask:02x} read");
        assert_eq!(
            expected.encode_packed().unwrap(),
            encoded,
            "mask {mask:02x} write"
        );
        assert_eq!(
            expected.encoded_packed_len(),
            encoded.len(),
            "mask {mask:02x} length"
        );
    }
}

#[test]
fn f32_bits_preserve_raw_ieee_words_and_exact_little_endian_bytes() {
    let cases = [
        (
            include_str!("fixtures/spec_009/f32-positive-zero.hex"),
            0x0000_0000,
        ),
        (
            include_str!("fixtures/spec_009/f32-negative-zero.hex"),
            0x8000_0000,
        ),
        (
            include_str!("fixtures/spec_009/f32-positive-inf.hex"),
            0x7F80_0000,
        ),
        (
            include_str!("fixtures/spec_009/f32-negative-inf.hex"),
            0xFF80_0000,
        ),
        (include_str!("fixtures/spec_009/f32-qnan.hex"), 0x7FC1_2345),
        (include_str!("fixtures/spec_009/f32-snan.hex"), 0x7F80_0001),
    ];

    for (text, bits) in cases {
        let bytes = parse_hex_fixture(text);
        let value = F32Bits::decode_le(&bytes).unwrap();
        assert_eq!(value.bits(), bits);
        assert_eq!(value.to_le_bytes().as_slice(), bytes.as_slice());
        assert_eq!(
            F32Bits::from_bits(bits).to_le_bytes().as_slice(),
            bytes.as_slice()
        );
        assert_fixed_prefixes_truncate(&bytes, F32Bits::decode_le, "P009-F32");
    }

    assert_ne!(F32Bits::from_bits(0), F32Bits::from_bits(0x8000_0000));
    assert_ne!(
        F32Bits::from_bits(0x7FC1_2345),
        F32Bits::from_bits(0x7FC1_2346)
    );
}

#[test]
fn u48_preserves_six_little_endian_bytes_and_rejects_width_overflow() {
    let cases = [
        (include_str!("fixtures/spec_009/u48-zero.hex"), 0),
        (include_str!("fixtures/spec_009/u48-max.hex"), U48::MAX),
        (
            include_str!("fixtures/spec_009/u48-mixed.hex"),
            0x0000_0605_0403_0201,
        ),
    ];

    for (text, expected) in cases {
        let bytes = parse_hex_fixture(text);
        let value = U48::decode_le(&bytes).unwrap();
        assert_eq!(value.value(), expected);
        assert_eq!(value.to_le_bytes().as_slice(), bytes.as_slice());
        assert_eq!(
            U48::try_from(expected).unwrap().to_le_bytes().as_slice(),
            bytes.as_slice()
        );
        assert_fixed_prefixes_truncate(&bytes, U48::decode_le, "P009-U48");
    }

    assert!(matches!(
        U48::try_from(0x0001_0000_0000_0000),
        Err(PrimitiveError::WidthOverflow {
            field: "U48",
            actual,
            maximum,
        }) if actual == 0x0001_0000_0000_0000 && maximum == U48::MAX
    ));
}

#[test]
fn wire_cstring_distinguishes_terminator_truncation_and_trailing_data() {
    let cases = [
        (
            include_str!("fixtures/spec_009/cstr-empty.hex"),
            Vec::new(),
            "P009-CSTR-EMPTY",
        ),
        (
            include_str!("fixtures/spec_009/cstr-binary.hex"),
            vec![0xFF, 0x41],
            "P009-CSTR-BINARY",
        ),
    ];

    for (text, expected, fixture_id) in cases {
        let bytes = parse_hex_fixture(text);
        let value = WireCString::decode_nul(&bytes).unwrap();
        assert_eq!(value.as_bytes(), expected, "{fixture_id} read");
        let constructed = WireCString::try_from(expected.clone()).unwrap();
        assert_eq!(
            constructed.encode_nul().unwrap(),
            bytes,
            "{fixture_id} independent write"
        );
        assert_eq!(
            value.encoded_nul_len().unwrap(),
            bytes.len(),
            "{fixture_id} length"
        );
        assert_eq!(
            value.encoded_len().unwrap(),
            bytes.len(),
            "{fixture_id} legacy length"
        );
        for length in 0..bytes.len() {
            let prefix = bytes.get(..length).unwrap();
            assert!(matches!(
                WireCString::decode_nul(prefix),
                Err(PrimitiveError::Read(ReadError::MissingTerminator { .. }))
            ));
        }
    }

    let missing = parse_hex_fixture(include_str!("fixtures/spec_009/cstr-missing.hex"));
    assert!(matches!(
        WireCString::decode_nul(&missing),
        Err(PrimitiveError::Read(ReadError::MissingTerminator {
            offset: 0
        }))
    ));
    let trailing = parse_hex_fixture(include_str!("fixtures/spec_009/cstr-trailing.hex"));
    assert!(matches!(
        WireCString::decode_nul(&trailing),
        Err(PrimitiveError::Read(ReadError::TrailingBytes {
            offset: 1,
            remaining: 1,
        }))
    ));
    assert!(matches!(
        WireCString::try_from(vec![b'A', 0, b'B']),
        Err(PrimitiveError::InteriorNul { offset: 1 })
    ));
    let long_value = WireCString::try_from(vec![b'A'; 257]).unwrap();
    let long_wire = long_value.encode_nul().unwrap();
    assert_eq!(long_wire.len(), 258);
    assert_eq!(WireCString::decode_nul(&long_wire).unwrap(), long_value);
}

#[test]
fn wire_sized_nul_checks_count_before_copy_and_preserves_binary_content() {
    let cases = [
        (
            include_str!("fixtures/spec_009/sized-empty.hex"),
            Vec::new(),
            "P009-SIZED-EMPTY",
        ),
        (
            include_str!("fixtures/spec_009/sized-binary.hex"),
            vec![0x41, 0x00, 0xFF],
            "P009-SIZED-BINARY",
        ),
    ];

    for (text, expected, fixture_id) in cases {
        let bytes = parse_hex_fixture(text);
        let value = WireSizedNul::decode_u32_nul(&bytes).unwrap();
        assert_eq!(value.as_bytes(), expected, "{fixture_id} read");
        assert_eq!(value.encode_u32_nul().unwrap(), bytes, "{fixture_id} write");
        assert_eq!(
            value.encoded_u32_nul_len(),
            bytes.len(),
            "{fixture_id} length"
        );
        let constructed = WireSizedNul::try_from(expected.clone()).unwrap();
        assert_eq!(constructed, value, "{fixture_id} independent construction");
        assert_eq!(
            constructed.encode_u32_nul().unwrap(),
            bytes,
            "{fixture_id} constructed write"
        );
        assert_fixed_prefixes_truncate(&bytes, WireSizedNul::decode_u32_nul, fixture_id);
    }

    let zero = parse_hex_fixture(include_str!("fixtures/spec_009/sized-zero.hex"));
    assert!(matches!(
        WireSizedNul::decode_u32_nul(&zero),
        Err(PrimitiveError::InvalidSizedNulLength { actual: 0 })
    ));
    let short = parse_hex_fixture(include_str!("fixtures/spec_009/sized-short.hex"));
    assert!(matches!(
        WireSizedNul::decode_u32_nul(&short),
        Err(PrimitiveError::Read(ReadError::Truncated {
            offset: 4,
            needed: 3,
            remaining: 1,
        }))
    ));
    let bad_end = parse_hex_fixture(include_str!("fixtures/spec_009/sized-bad-end.hex"));
    assert!(matches!(
        WireSizedNul::decode_u32_nul(&bad_end),
        Err(PrimitiveError::InvalidTerminator {
            offset: 4,
            actual: 1,
        })
    ));
    let trailing = parse_hex_fixture(include_str!("fixtures/spec_009/sized-trailing.hex"));
    assert!(matches!(
        WireSizedNul::decode_u32_nul(&trailing),
        Err(PrimitiveError::Read(ReadError::TrailingBytes {
            offset: 5,
            remaining: 1,
        }))
    ));
}

#[test]
fn wire_sized_nul_u32_max_count_is_bounded_on_all_host_widths() {
    let huge = parse_hex_fixture(include_str!("fixtures/spec_009/sized-huge.hex"));
    let huge_error = WireSizedNul::decode_u32_nul(&huge).unwrap_err();
    assert!(matches!(
        huge_error,
        PrimitiveError::Read(ReadError::Truncated { .. } | ReadError::LengthOverflow { .. })
            | PrimitiveError::LengthOverflow { .. }
    ));
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one fixture matrix keeps all independent calendar field masks auditable together"
)]
fn packed_calendar_preserves_all_bits_and_maps_only_component_sentinels() {
    let all_some = [Some(0); 7];
    let all_none = [None; 7];
    let cases = [
        (
            include_str!("fixtures/spec_009/calendar-zero.hex"),
            0x0000_0000,
            all_some,
            0,
            "P009-CALENDAR-ZERO",
        ),
        (
            include_str!("fixtures/spec_009/calendar-unspecified.hex"),
            0xFFFF_FFFF,
            all_none,
            1,
            "P009-CALENDAR-UNSPECIFIED",
        ),
        (
            include_str!("fixtures/spec_009/calendar-high-bit.hex"),
            0x8000_0000,
            all_some,
            1,
            "P009-CALENDAR-HIGH-BIT",
        ),
        (
            include_str!("fixtures/spec_009/calendar-unknown-none.hex"),
            0x6000_0000,
            [Some(0), Some(0), Some(0), Some(0), Some(0), Some(0), None],
            0,
            "P009-CALENDAR-UNKNOWN-NONE",
        ),
        (
            include_str!("fixtures/spec_009/calendar-live.hex"),
            0x1673_320A,
            [
                Some(10),
                Some(8),
                Some(6),
                Some(12),
                Some(7),
                Some(22),
                Some(0),
            ],
            0,
            "P009-CALENDAR-LIVE",
        ),
        (
            include_str!("fixtures/spec_009/calendar-minute-none.hex"),
            0x0000_003F,
            [None, Some(0), Some(0), Some(0), Some(0), Some(0), Some(0)],
            0,
            "P009-CALENDAR-MINUTE-NONE",
        ),
        (
            include_str!("fixtures/spec_009/calendar-hour-none.hex"),
            0x0000_07C0,
            [Some(0), None, Some(0), Some(0), Some(0), Some(0), Some(0)],
            0,
            "P009-CALENDAR-HOUR-NONE",
        ),
        (
            include_str!("fixtures/spec_009/calendar-weekday-none.hex"),
            0x0000_3800,
            [Some(0), Some(0), None, Some(0), Some(0), Some(0), Some(0)],
            0,
            "P009-CALENDAR-WEEKDAY-NONE",
        ),
        (
            include_str!("fixtures/spec_009/calendar-day-none.hex"),
            0x000F_C000,
            [Some(0), Some(0), Some(0), None, Some(0), Some(0), Some(0)],
            0,
            "P009-CALENDAR-DAY-NONE",
        ),
        (
            include_str!("fixtures/spec_009/calendar-month-none.hex"),
            0x00F0_0000,
            [Some(0), Some(0), Some(0), Some(0), None, Some(0), Some(0)],
            0,
            "P009-CALENDAR-MONTH-NONE",
        ),
        (
            include_str!("fixtures/spec_009/calendar-year-none.hex"),
            0x1F00_0000,
            [Some(0), Some(0), Some(0), Some(0), Some(0), None, Some(0)],
            0,
            "P009-CALENDAR-YEAR-NONE",
        ),
    ];

    for (text, bits, expected, high_bit, fixture_id) in cases {
        let bytes = parse_hex_fixture(text);
        let value = PackedCalendarTime::decode_le(&bytes).unwrap();
        assert_eq!(
            value,
            PackedCalendarTime::from_bits(bits),
            "{fixture_id} read"
        );
        assert_eq!(
            PackedCalendarTime::from_bits(bits).to_le_bytes().as_slice(),
            bytes.as_slice(),
            "{fixture_id} independent write"
        );
        assert_eq!(value.bits() >> 31, high_bit, "{fixture_id} high bit");
        assert_eq!(
            [
                value.minutes(),
                value.hours(),
                value.weekday(),
                value.day_index(),
                value.month_index(),
                value.year_offset(),
                value.unknown_component(),
            ],
            expected,
            "{fixture_id} components"
        );
        assert_fixed_prefixes_truncate(&bytes, PackedCalendarTime::decode_le, fixture_id);
    }
}

#[test]
fn vectors_preserve_asymmetric_float_words_and_orientation() {
    let vector2_bytes = parse_hex_fixture(include_str!("fixtures/spec_009/vector2.hex"));
    let vector2 = Vector2::decode_le(&vector2_bytes).unwrap();
    assert_eq!(
        vector2.components(),
        &[
            F32Bits::from_bits(0x3F80_0000),
            F32Bits::from_bits(0xC000_0000)
        ]
    );
    let vector2_value = Vector2::new([
        F32Bits::from_bits(0x3F80_0000),
        F32Bits::from_bits(0xC000_0000),
    ]);
    assert_eq!(
        vector2_value.encode_le().as_slice(),
        vector2_bytes.as_slice()
    );
    assert_eq!(Vector2::ENCODED_LEN, 8);
    assert_fixed_prefixes_truncate(&vector2_bytes, Vector2::decode_le, "P009-VECTOR2");

    let vector3_bytes = parse_hex_fixture(include_str!("fixtures/spec_009/vector3.hex"));
    let vector3 = Vector3::decode_le(&vector3_bytes).unwrap();
    assert_eq!(
        vector3.components(),
        &[
            F32Bits::from_bits(0x8000_0000),
            F32Bits::from_bits(0x7FC1_2345),
            F32Bits::from_bits(0x7F80_0000),
        ]
    );
    let vector3_value = Vector3::new([
        F32Bits::from_bits(0x8000_0000),
        F32Bits::from_bits(0x7FC1_2345),
        F32Bits::from_bits(0x7F80_0000),
    ]);
    assert_eq!(
        vector3_value.encode_le().as_slice(),
        vector3_bytes.as_slice()
    );
    assert_eq!(Vector3::ENCODED_LEN, 12);
    assert_fixed_prefixes_truncate(&vector3_bytes, Vector3::decode_le, "P009-VECTOR3");

    let vector4_bytes = parse_hex_fixture(include_str!("fixtures/spec_009/vector4.hex"));
    let vector4 = Vector4::decode_le(&vector4_bytes).unwrap();
    assert_eq!(
        vector4.components(),
        &[
            F32Bits::from_bits(0x3F80_0000),
            F32Bits::from_bits(0x4000_0000),
            F32Bits::from_bits(0x4040_0000),
            F32Bits::from_bits(0x4080_0000),
        ]
    );
    let vector4_value = Vector4::new([
        F32Bits::from_bits(0x3F80_0000),
        F32Bits::from_bits(0x4000_0000),
        F32Bits::from_bits(0x4040_0000),
        F32Bits::from_bits(0x4080_0000),
    ]);
    assert_eq!(
        vector4_value.encode_le().as_slice(),
        vector4_bytes.as_slice()
    );
    assert_eq!(Vector4::ENCODED_LEN, 16);
    assert_fixed_prefixes_truncate(&vector4_bytes, Vector4::decode_le, "P009-VECTOR4");
}

#[test]
fn packed_vector_uses_signed_component_boundaries_without_wrapping() {
    let cases = [
        (
            include_str!("fixtures/spec_009/packed-vector-signed.hex"),
            0x8000_37FF,
            [-1, 6, -512],
            "P009-PACKED-VECTOR-SIGNED",
        ),
        (
            include_str!("fixtures/spec_009/packed-vector-min.hex"),
            0x8020_0400,
            [-1024, -1024, -512],
            "P009-PACKED-VECTOR-MIN",
        ),
        (
            include_str!("fixtures/spec_009/packed-vector-max.hex"),
            0x7FDF_FBFF,
            [1023, 1023, 511],
            "P009-PACKED-VECTOR-MAX",
        ),
    ];

    for (text, bits, components, fixture_id) in cases {
        let bytes = parse_hex_fixture(text);
        let value = PackedVector3::decode_le(&bytes).unwrap();
        assert_eq!(value, PackedVector3::from_bits(bits), "{fixture_id} read");
        assert_eq!(
            value.quantized_components(),
            components,
            "{fixture_id} components"
        );
        assert_eq!(
            PackedVector3::from_quantized(components)
                .unwrap()
                .to_le_bytes()
                .as_slice(),
            bytes.as_slice(),
            "{fixture_id} independent write"
        );
        assert_fixed_prefixes_truncate(&bytes, PackedVector3::decode_le, fixture_id);
        assert_eq!(
            PackedVector3::from_quantized(components).unwrap(),
            value,
            "{fixture_id} independent construction"
        );
    }

    let out_of_range = [
        ([1024, 0, 0], "x", 1024, -1024, 1023),
        ([-1025, 0, 0], "x", -1025, -1024, 1023),
        ([0, 1024, 0], "y", 1024, -1024, 1023),
        ([0, -1025, 0], "y", -1025, -1024, 1023),
        ([0, 0, 512], "z", 512, -512, 511),
        ([0, 0, -513], "z", -513, -512, 511),
    ];
    for (components, component, actual, min, max) in out_of_range {
        assert!(matches!(
            PackedVector3::from_quantized(components),
            Err(PrimitiveError::ComponentOutOfRange {
                component: found,
                actual: found_actual,
                min: found_min,
                max: found_max,
            }) if found == component && found_actual == actual && found_min == min && found_max == max
        ));
    }
}

#[test]
fn packed_rotation_exposes_raw_masks_and_never_normalizes() {
    let cases = [
        (
            include_str!("fixtures/spec_009/rotation-zero.hex"),
            0,
            0,
            0,
            0,
            "P009-ROTATION-ZERO",
        ),
        (
            include_str!("fixtures/spec_009/rotation-max.hex"),
            u64::MAX,
            0x3F_FFFF,
            0x1F_FFFF,
            0x1F_FFFF,
            "P009-ROTATION-MAX",
        ),
        (
            include_str!("fixtures/spec_009/rotation-components.hex"),
            0x2000_0300_000C_0000,
            0x0008_0000,
            0x0018_0000,
            0x000C_0000,
            "P009-ROTATION-COMPONENTS",
        ),
    ];

    for (text, bits, x, y, z, fixture_id) in cases {
        let bytes = parse_hex_fixture(text);
        let rotation = PackedRotation::decode_le(&bytes).unwrap();
        assert_eq!(
            rotation,
            PackedRotation::from_bits(bits),
            "{fixture_id} read"
        );
        assert_eq!(
            PackedRotation::from_bits(bits).to_le_bytes().as_slice(),
            bytes.as_slice(),
            "{fixture_id} independent write"
        );
        assert_eq!(rotation.x_bits(), x, "{fixture_id} x");
        assert_eq!(rotation.y_bits(), y, "{fixture_id} y");
        assert_eq!(rotation.z_bits(), z, "{fixture_id} z");
        assert_fixed_prefixes_truncate(&bytes, PackedRotation::decode_le, fixture_id);
    }
}

proptest! {
    #[test]
    fn arbitrary_bytes_never_panic_in_public_primitive_decoders(bytes in prop::collection::vec(any::<u8>(), 0..128)) {
        let _results = (
            Guid::decode_full(&bytes),
            Guid::decode_packed(&bytes),
            F32Bits::decode_le(&bytes),
            U48::decode_le(&bytes),
            WireCString::decode_nul(&bytes),
            WireSizedNul::decode_u32_nul(&bytes),
            PackedCalendarTime::decode_le(&bytes),
            Vector2::decode_le(&bytes),
            Vector3::decode_le(&bytes),
            Vector4::decode_le(&bytes),
            PackedVector3::decode_le(&bytes),
            PackedRotation::decode_le(&bytes),
        );
    }

    #[test]
    fn structured_guid_values_round_trip_full_and_canonical_packed(bits in any::<u64>()) {
        let guid = Guid::new(bits);
        let full = guid.to_full_bytes();
        prop_assert_eq!(Guid::decode_full(&full).unwrap(), guid);
        let packed = guid.encode_packed().unwrap();
        prop_assert_eq!(packed.len(), guid.encoded_packed_len());
        prop_assert_eq!(Guid::decode_packed(&packed).unwrap(), guid);
    }

    #[test]
    fn structured_float_words_round_trip_without_normalization(bits in any::<u32>()) {
        let value = F32Bits::from_bits(bits);
        let bytes = value.to_le_bytes();
        prop_assert_eq!(F32Bits::decode_le(&bytes).unwrap(), value);
    }

    #[test]
    fn structured_u48_values_round_trip(value in 0_u64..=U48::MAX) {
        let wire_value = U48::try_from(value).unwrap();
        let bytes = wire_value.to_le_bytes();
        prop_assert_eq!(U48::decode_le(&bytes).unwrap(), wire_value);
    }

    #[test]
    fn structured_packed_vector_components_round_trip(
        x in -1024_i16..=1023,
        y in -1024_i16..=1023,
        z in -512_i16..=511,
    ) {
        let value = PackedVector3::from_quantized([x, y, z]).unwrap();
        let bytes = value.to_le_bytes();
        prop_assert_eq!(PackedVector3::decode_le(&bytes).unwrap(), value);
        prop_assert_eq!(value.quantized_components(), [x, y, z]);
    }
}
