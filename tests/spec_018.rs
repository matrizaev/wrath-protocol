//! SPEC-018 independent shared-record bytes, boundaries and properties.

use proptest::{collection, prop_assert, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PrimitiveError, Vector4};
use wrath_protocol::world::movement::info::{
    ExtraMovementFlags, JumpMovement, MovementFlags, MovementInfo, MovementInfoError,
    MovementInfoFields, TransportMovement,
};

fn position() -> Vector4 {
    Vector4::new([0x8000_0000, 0x7fc1_2345, 0x7fa5_4321, 0xff80_0000].map(F32Bits::from_bits))
}

fn transport(guid: u64, time2: bool) -> TransportMovement {
    TransportMovement::new(
        Guid::new(guid),
        Vector4::new([0x3f80_0000, 0xc000_0000, 0x7fca_bcde, 0x8000_0000].map(F32Bits::from_bits)),
        0x5566_7788,
        0xff,
        time2.then_some(0x99aa_bbcc),
    )
}

fn jump() -> JumpMovement {
    JumpMovement::new(
        F32Bits::from_bits(0x40a0_0000),
        F32Bits::from_bits(0x3e80_0000),
        F32Bits::from_bits(0x3f40_0000),
        F32Bits::from_bits(0x40c0_0000),
    )
}

fn base() -> MovementInfoFields {
    MovementInfoFields {
        flags: MovementFlags::from_bits(0),
        extra_flags: ExtraMovementFlags::from_bits(0),
        timestamp: 0x1122_3344,
        position: position(),
        transport: None,
        pitch: None,
        fall_time: 0x0102_0304,
        jump: None,
        spline_elevation: None,
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture hex is validated by length and byte expectations"
)]
fn hex(text: &str) -> Vec<u8> {
    let compact: String = text.split_whitespace().collect();
    compact
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture-derived bounds and valid fixture conversions"
)]
fn boundaries(id: &str, bytes: &[u8]) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            matches!(
                MovementInfo::decode(prefix),
                Err(MovementInfoError::Read(ReadError::Truncated { .. })
                    | MovementInfoError::Primitive(PrimitiveError::Read(
                        ReadError::Truncated { .. }
                    )))
            ),
            "{id} prefix {end}"
        );
        assert!(
            MovementInfo::decode_prefix(prefix).is_err(),
            "{id} nested prefix {end}"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xee);
    assert!(
        matches!(MovementInfo::decode(&trailing), Err(MovementInfoError::Read(ReadError::TrailingBytes { offset, remaining: 1 })) if offset == bytes.len()),
        "{id} trailing"
    );
    let (value, consumed) = MovementInfo::decode_prefix(&trailing).unwrap();
    assert_eq!(consumed, bytes.len(), "{id} nested length");
    assert_eq!(value, MovementInfo::decode(bytes).unwrap());
}

#[test]
fn independent_every_conditional_shape_read_write_length_prefix_trail() {
    let mut count = 0;
    for row in include_str!("fixtures/spec_018/shapes.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let columns: Vec<_> = row.split('\t').collect();
        let id = columns[0];
        let bytes = hex(columns[10]);
        let expected = MovementInfoFields {
            flags: MovementFlags::from_bits(u32::from_str_radix(columns[1], 16).unwrap()),
            extra_flags: ExtraMovementFlags::from_bits(
                u16::from_str_radix(columns[2], 16).unwrap(),
            ),
            transport: (columns[4] == "1").then(|| {
                transport(
                    u64::from_str_radix(columns[3], 16).unwrap(),
                    columns[5] == "1",
                )
            }),
            pitch: (columns[6] == "1").then_some(F32Bits::from_bits(0x8000_0000)),
            jump: (columns[7] == "1").then(jump),
            spline_elevation: (columns[8] == "1").then_some(F32Bits::from_bits(0xffc0_1234)),
            ..base()
        };
        let built = MovementInfo::try_from(expected).unwrap();
        assert_eq!(
            MovementInfo::decode(&bytes).unwrap().fields(),
            &expected,
            "{id} read"
        );
        assert_eq!(built.encode().unwrap(), bytes, "{id} write");
        let length: usize = columns[9].parse().unwrap();
        assert_eq!(built.encoded_len(), length, "{id} size");
        assert_eq!(bytes.len(), length, "{id} literal size");
        boundaries(id, &bytes);
        count += 1;
    }
    assert_eq!(count, 130);
}

#[test]
fn fall_time_is_integer_and_jump_slots_are_ordered_not_trig_aliases() {
    for (source, a, b) in [
        (
            include_str!("fixtures/spec_018/unresolved/jump-ac-wpp-order.hex"),
            0x3e80_0000,
            0x3f40_0000,
        ),
        (
            include_str!("fixtures/spec_018/unresolved/jump-gtker-order.hex"),
            0x3f40_0000,
            0x3e80_0000,
        ),
    ] {
        let bytes = hex(source);
        let expected_jump = JumpMovement::new(
            F32Bits::from_bits(0x40a0_0000),
            F32Bits::from_bits(a),
            F32Bits::from_bits(b),
            F32Bits::from_bits(0x40c0_0000),
        );
        let expected = MovementInfo::try_from(MovementInfoFields {
            flags: MovementFlags::FALLING,
            position: Vector4::new(
                [0x3f80_0000, 0x4000_0000, 0x4040_0000, 0x4080_0000].map(F32Bits::from_bits),
            ),
            jump: Some(expected_jump),
            ..base()
        })
        .unwrap();
        let decoded = MovementInfo::decode(&bytes).unwrap();
        assert_eq!(decoded, expected);
        assert_eq!(decoded.fields().fall_time, 0x0102_0304);
        let j = decoded.fields().jump.unwrap();
        assert_eq!(
            (
                j.z_speed().bits(),
                j.slot_a().bits(),
                j.slot_b().bits(),
                j.xy_speed().bits()
            ),
            (0x40a0_0000, a, b, 0x40c0_0000)
        );
        assert_eq!(expected.encode().unwrap(), bytes);
        assert_eq!(expected.encoded_len(), 46);
        boundaries("S018-MI-JUMP-SLOTS", &bytes);
    }
}

#[test]
fn pitch_size_is_four_not_gtker_ten_and_interpolation_alone_has_no_tail() {
    for (flags, extra, len) in [
        (0, 0, 30),
        (0, 0x400, 30),
        (0x0020_0000, 0, 34),
        (0x0200_0000, 0, 34),
        (0, 0x20, 34),
        (0x0220_0000, 0x420, 34),
    ] {
        let value = MovementInfo::try_from(MovementInfoFields {
            flags: MovementFlags::from_bits(flags),
            extra_flags: ExtraMovementFlags::from_bits(extra),
            pitch: (len == 34).then_some(F32Bits::from_bits(0)),
            ..base()
        })
        .unwrap();
        assert_eq!(value.encoded_len(), len);
        assert_eq!(value.encode().unwrap().len(), len);
    }
}

#[test]
fn constructor_rejects_each_missing_or_unselected_field_with_raw_mask_context() {
    let cases = [
        ("transport", 0x200, 0, true),
        ("transport.time2", 0x200, 0x400, true),
        ("pitch", 0x0020_0000, 0, true),
        ("pitch", 0x0200_0000, 0, true),
        ("pitch", 0, 0x20, true),
        ("jump", 0x1000, 0, true),
        ("spline_elevation", 0x0400_0000, 0, true),
        ("transport", 0, 0, false),
        ("transport.time2", 0x200, 0, false),
        ("pitch", 0, 0, false),
        ("jump", 0x2000, 0, false),
        ("spline_elevation", 0, 0, false),
    ];
    for (field, flags, extra, expected) in cases {
        let flags = flags | 0x8000_0003;
        let extra = extra | 0x8000;
        let mut input = MovementInfoFields {
            flags: MovementFlags::from_bits(flags),
            extra_flags: ExtraMovementFlags::from_bits(extra),
            ..base()
        };
        match field {
            "transport" => input.transport = (!expected).then(|| transport(0, false)),
            "transport.time2" => input.transport = Some(transport(0, !expected)),
            "pitch" => input.pitch = (!expected).then_some(F32Bits::from_bits(0)),
            "jump" => input.jump = (!expected).then(jump),
            "spline_elevation" => {
                input.spline_elevation = (!expected).then_some(F32Bits::from_bits(0));
            }
            _ => unreachable!(),
        }
        assert!(
            matches!(MovementInfo::try_from(input), Err(MovementInfoError::ConditionalField { field: name, flags: f, extra_flags: e, expected: want, present }) if name == field && f == flags && e == extra && want == expected && present != expected),
            "{field} {expected}"
        );
    }
}

#[test]
fn transport_accessors_and_noncanonical_guid_consumption() {
    let t = transport(0xfe00_0000_0000_0001, true);
    assert_eq!(t.guid().value(), 0xfe00_0000_0000_0001);
    assert_eq!(t.position().components()[2].bits(), 0x7fca_bcde);
    assert_eq!(
        (t.time(), t.seat(), t.time2()),
        (0x5566_7788, 255, Some(0x99aa_bbcc))
    );
    // Transport GUID selects a present zero octet: accepted, canonicalized away.
    let bytes = hex(include_str!("fixtures/spec_018/noncanonical.hex"));
    let expected = MovementInfo::try_from(MovementInfoFields {
        flags: MovementFlags::ON_TRANSPORT,
        transport: Some(transport(0, false)),
        ..base()
    })
    .unwrap();
    let (decoded, consumed) = MovementInfo::decode_prefix(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(consumed, 53);
    assert_eq!(expected.encoded_len(), 52);
    let canonical = hex(include_str!("fixtures/spec_018/canonical.hex"));
    assert_eq!(expected.encode().unwrap(), canonical);
    boundaries("S018-MI-NONCANONICAL", &bytes);
}

#[test]
fn each_physical_mask_bit_and_maximum_words_survive_without_gameplay_sanitization() {
    let masks = (0..32)
        .map(|bit| (1_u32 << bit, 0_u16))
        .chain((0..16).map(|bit| (0_u32, 1_u16 << bit)))
        .chain([(0, 0), (u32::MAX, u16::MAX), (0x00c0_00ff, 0)]);
    for (flags, extra) in masks {
        let input = MovementInfoFields {
            flags: MovementFlags::from_bits(flags),
            extra_flags: ExtraMovementFlags::from_bits(extra),
            timestamp: u32::MAX,
            position: Vector4::new([F32Bits::from_bits(u32::MAX); 4]),
            transport: (flags & 0x200 != 0).then(|| {
                TransportMovement::new(
                    Guid::new(u64::MAX),
                    position(),
                    u32::MAX,
                    u8::MAX,
                    (extra & 0x400 != 0).then_some(u32::MAX),
                )
            }),
            pitch: (flags & 0x0220_0000 != 0 || extra & 0x20 != 0)
                .then_some(F32Bits::from_bits(u32::MAX)),
            fall_time: u32::MAX,
            jump: (flags & 0x1000 != 0).then(jump),
            spline_elevation: (flags & 0x0400_0000 != 0).then_some(F32Bits::from_bits(u32::MAX)),
        };
        let value = MovementInfo::try_from(input).unwrap();
        let bytes = value.encode().unwrap();
        assert_eq!(MovementInfo::decode(&bytes).unwrap().fields(), &input);
        assert!((30..=88).contains(&bytes.len()));
        boundaries("S018-MI-MASK-BOUNDARY", &bytes);
    }
    let minimum = MovementInfo::decode(&[0; 30]).unwrap();
    assert_eq!(minimum.encode().unwrap(), [0; 30]);
    let mut concatenated = [0; 60];
    concatenated[30..34].copy_from_slice(&0x8000_0003_u32.to_le_bytes());
    let (_, first) = MovementInfo::decode_prefix(&concatenated).unwrap();
    let (second, consumed) = MovementInfo::decode_prefix(&concatenated[first..]).unwrap();
    assert_eq!((first, consumed), (30, 30));
    assert_eq!(second.fields().flags.bits(), 0x8000_0003);
}

proptest! {
    #[test]
    fn arbitrary_bytes_never_panic_and_prefix_reports_actual_consumption(bytes in collection::vec(proptest::num::u8::ANY, 0..192)) {
        if let Ok((value, consumed)) = MovementInfo::decode_prefix(&bytes) {
            prop_assert!((30..=88).contains(&consumed));
            prop_assert!(consumed <= bytes.len());
            prop_assert_eq!(MovementInfo::decode(&bytes[..consumed]).unwrap(), value);
            let encoded = value.encode().unwrap();
            prop_assert_eq!(encoded.len(), value.encoded_len());
            prop_assert_eq!(MovementInfo::decode(&encoded).unwrap(), value);
            prop_assert_eq!(MovementInfo::decode(&bytes).is_ok(), consumed == bytes.len());
        }
    }

    #[test]
    fn structured_all_raw_masks_words_and_guid_boundaries(
        flags in proptest::num::u32::ANY,
        extra in proptest::num::u16::ANY,
        words in proptest::array::uniform4(proptest::num::u32::ANY),
        guid in proptest::num::u64::ANY,
        time in proptest::num::u32::ANY,
        seat in proptest::num::u8::ANY,
    ) {
        let fields = MovementInfoFields {
            flags: MovementFlags::from_bits(flags), extra_flags: ExtraMovementFlags::from_bits(extra),
            timestamp: time, position: Vector4::new(words.map(F32Bits::from_bits)),
            transport: (flags & 0x200 != 0).then(|| TransportMovement::new(Guid::new(guid), position(), time, seat, (extra & 0x400 != 0).then_some(time))),
            pitch: (flags & 0x0220_0000 != 0 || extra & 0x20 != 0).then_some(F32Bits::from_bits(words[0])),
            fall_time: time,
            jump: (flags & 0x1000 != 0).then(|| JumpMovement::new(F32Bits::from_bits(words[0]), F32Bits::from_bits(words[1]), F32Bits::from_bits(words[2]), F32Bits::from_bits(words[3]))),
            spline_elevation: (flags & 0x400_0000 != 0).then_some(F32Bits::from_bits(words[3])),
        };
        let value = MovementInfo::try_from(fields).unwrap();
        let bytes = value.encode().unwrap();
        prop_assert_eq!(bytes.len(), value.encoded_len());
        let decoded = MovementInfo::decode(&bytes).unwrap();
        prop_assert_eq!(decoded.fields(), &fields);
        for end in 0..bytes.len() { prop_assert!(MovementInfo::decode(&bytes[..end]).is_err()); }
    }
}
