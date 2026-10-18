//! Independent build-12340 monster/spline body fixtures and boundaries.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, Vector3, Vector4};
use wrath_protocol::world::framing::{
    PreparedClientFrame, PreparedServerFrame, decode_client_frame, decode_server_frame,
};
use wrath_protocol::world::messages::monster_movement::{
    CmsgMoveSplineDone, MonsterMoveMode, MonsterMovementError, SmsgFlightSplineSync,
    SmsgMonsterMove, SmsgMonsterMoveTransport, SplineRate, SplineRateKind, SplineState,
    SplineStateKind,
};
use wrath_protocol::world::movement::info::{
    ExtraMovementFlags, JumpMovement, MovementFlags, MovementInfo, MovementInfoFields,
    TransportMovement,
};
use wrath_protocol::world::movement::spline::{
    MovingSpline, PackedOffset, SplineAnimation, SplineError, SplineParabolic, SplinePath,
};
use wrath_protocol::world::opcode::{
    ClientOpcode, ServerOpcode, resolve_client_opcode, resolve_server_opcode,
};

const RATES: [(u16, SplineRateKind); 9] = [
    (0x2FE, SplineRateKind::Run),
    (0x2FF, SplineRateKind::RunBack),
    (0x300, SplineRateKind::Swim),
    (0x301, SplineRateKind::Walk),
    (0x302, SplineRateKind::SwimBack),
    (0x303, SplineRateKind::Turn),
    (0x385, SplineRateKind::Flight),
    (0x386, SplineRateKind::FlightBack),
    (0x45E, SplineRateKind::Pitch),
];
const STATES: [(u16, SplineStateKind); 16] = [
    (0x304, SplineStateKind::Unroot),
    (0x305, SplineStateKind::FeatherFall),
    (0x306, SplineStateKind::NormalFall),
    (0x307, SplineStateKind::SetHover),
    (0x308, SplineStateKind::UnsetHover),
    (0x309, SplineStateKind::WaterWalk),
    (0x30A, SplineStateKind::LandWalk),
    (0x30B, SplineStateKind::StartSwim),
    (0x30C, SplineStateKind::StopSwim),
    (0x30D, SplineStateKind::Run),
    (0x30E, SplineStateKind::Walk),
    (0x31A, SplineStateKind::Root),
    (0x422, SplineStateKind::SetFlying),
    (0x423, SplineStateKind::UnsetFlying),
    (0x4D3, SplineStateKind::GravityDisable),
    (0x4D4, SplineStateKind::GravityEnable),
];

#[expect(clippy::unwrap_used, reason = "trusted independent fixture hex")]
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
fn vector(words: [u32; 3]) -> Vector3 {
    Vector3::new(words.map(F32Bits::from_bits))
}
fn start() -> Vector3 {
    vector([0x4120_0000, 0x4130_0000, 0x4140_0000])
}
fn destination() -> Vector3 {
    vector([0x4160_0000, 0x4170_0000, 0x4180_0000])
}
fn nodes() -> (Vector3, Vector3) {
    (
        vector([0x3FA0_0000, 0xC020_0000, 0x4070_0000]),
        vector([0xC080_0000, 0x40B0_0000, 0xC0C8_0000]),
    )
}
fn common(mode: MonsterMoveMode) -> SmsgMonsterMove {
    SmsgMonsterMove::new(Guid::new(0), 0x5a, start(), 0x1122_3344, mode)
}
#[expect(
    clippy::unwrap_used,
    reason = "trusted bounds for complete independent body fixtures"
)]
fn monster_boundaries(bytes: &[u8], transport: bool) {
    for end in 0..bytes.len() {
        if transport {
            assert!(
                SmsgMonsterMoveTransport::decode_body(bytes.get(..end).unwrap()).is_err(),
                "02AE prefix {end}"
            );
        } else {
            assert!(
                SmsgMonsterMove::decode_body(bytes.get(..end).unwrap()).is_err(),
                "00DD prefix {end}"
            );
        }
    }
    let mut tail = bytes.to_vec();
    tail.push(0xee);
    let result = if transport {
        SmsgMonsterMoveTransport::decode_body(&tail).map(|_| ())
    } else {
        SmsgMonsterMove::decode_body(&tail).map(|_| ())
    };
    assert!(
        matches!(result,Err(MonsterMovementError::Read(ReadError::TrailingBytes { offset, remaining:1 })) if offset==bytes.len())
    );
}

#[test]
fn stop_ends_at_selector_transport_signed_seat_and_missing_moving_tail_regression() {
    let stop = SmsgMonsterMove::new(
        Guid::new(0),
        0x5a,
        vector([0x3f80_0000, 0x4000_0000, 0x4040_0000]),
        0x1122_3344,
        MonsterMoveMode::Stop,
    );
    let bytes = hex(include_str!("fixtures/spec_021/stop.hex"));
    assert_eq!(SmsgMonsterMove::decode_body(&bytes).unwrap(), stop);
    assert_eq!(stop.encode_body().unwrap(), bytes);
    assert_eq!(stop.encoded_body_len().unwrap(), 19);
    monster_boundaries(&bytes, false);
    let transport = SmsgMonsterMoveTransport::new(stop, Guid::new(0), -2);
    let t = hex(include_str!("fixtures/spec_021/transport-stop.hex"));
    assert_eq!(
        SmsgMonsterMoveTransport::decode_body(&t).unwrap(),
        transport
    );
    assert_eq!(transport.encode_body().unwrap(), t);
    assert_eq!(transport.seat(), -2);
    assert_eq!(transport.encoded_body_len().unwrap(), 21);
    monster_boundaries(&t, true);
    for selector in [0, 2, 3, 4] {
        let mut missing = bytes.clone();
        missing[18] = selector;
        assert!(SmsgMonsterMove::decode_body(&missing).is_err());
        let mut missing = t.clone();
        missing[20] = selector;
        assert!(SmsgMonsterMoveTransport::decode_body(&missing).is_err());
    }
    for selector in 5..=255 {
        let mut invalid = bytes.clone();
        invalid[18] = selector;
        assert!(
            matches!(SmsgMonsterMove::decode_body(&invalid),Err(MonsterMovementError::Selector {selector:s}) if s==selector)
        );
        let mut invalid_transport = t.clone();
        invalid_transport[20] = selector;
        assert!(
            matches!(SmsgMonsterMoveTransport::decode_body(&invalid_transport),Err(MonsterMovementError::Selector {selector:s}) if s==selector)
        );
    }
}

#[test]
fn independent_known_bug_literals_have_separate_write_expectations() {
    for (id, text, flags, offsets, animation) in [
        (
            "MM-LINEAR-SIGNED",
            include_str!("fixtures/spec_021/linear-signed.hex"),
            0,
            true,
            None,
        ),
        (
            "MM-ENTER-CYCLE",
            include_str!("fixtures/spec_021/enter-cycle.hex"),
            0x0010_0000,
            false,
            None,
        ),
        (
            "MM-ANIMATION",
            include_str!("fixtures/spec_021/animation.hex"),
            0x0020_0000,
            false,
            Some(SplineAnimation {
                id: 0x6b,
                start_time_bits: 0x1122_3344,
            }),
        ),
    ] {
        let path = SplinePath::packed(
            destination(),
            if offsets {
                vec![PackedOffset::from_quantized([-1, 6, -512]).unwrap()]
            } else {
                vec![]
            },
        )
        .unwrap();
        let movement = MovingSpline::try_new(flags, animation, 0x0102_0304, None, path).unwrap();
        let built = common(MonsterMoveMode::Normal(movement));
        let bytes = hex(text);
        assert_eq!(
            SmsgMonsterMove::decode_body(&bytes).unwrap(),
            built,
            "{id} READ"
        );
        assert_eq!(built.encode_body().unwrap(), bytes, "{id} WRITE");
        assert_eq!(
            built.encoded_body_len().unwrap(),
            bytes.len(),
            "{id} LENGTH"
        );
        monster_boundaries(&bytes, false);
    }
    let (first, last) = nodes();
    let movement = MovingSpline::try_new(
        0x2000,
        None,
        0x0102_0304,
        None,
        SplinePath::full(first, vec![last]).unwrap(),
    )
    .unwrap();
    let built = common(MonsterMoveMode::Normal(movement));
    let bytes = hex(include_str!("fixtures/spec_021/full.hex"));
    assert_eq!(SmsgMonsterMove::decode_body(&bytes).unwrap(), built);
    assert_eq!(built.encode_body().unwrap(), bytes);
    assert_eq!(built.encoded_body_len().unwrap(), 55);
    monster_boundaries(&bytes, false);
}

#[test]
fn both_zero_count_modes_keep_mandatory_vector_and_count_one_boundaries() {
    for (text, full) in [
        (
            include_str!("fixtures/spec_021/linear-zero-count.hex"),
            false,
        ),
        (
            include_str!("fixtures/spec_021/catmull-zero-count-one-vector.hex"),
            true,
        ),
    ] {
        let bytes = hex(text);
        let decoded = SmsgMonsterMove::decode_body(&bytes).unwrap();
        let MonsterMoveMode::Normal(movement) = decoded.mode() else {
            panic!("normal fixture");
        };
        assert_eq!(movement.path().count(), 0);
        assert_eq!(movement.path().is_full(), full);
        assert_eq!(movement.path().encoded_len(), 16);
        // Literal fixture has a different starting point/destination from MM-FULL.
        let zero = vector([0x4080_0000, 0x40A0_0000, 0x40C0_0000]);
        let path = if full {
            SplinePath::full_zero(zero)
        } else {
            SplinePath::packed_zero(zero)
        };
        let built = SmsgMonsterMove::new(
            Guid::new(0),
            0x5a,
            vector([0x3f80_0000, 0x4000_0000, 0x4040_0000]),
            0x1122_3344,
            MonsterMoveMode::Normal(
                MovingSpline::try_new(
                    if full { 0x40000 } else { 0 },
                    None,
                    0x0102_0304,
                    None,
                    path,
                )
                .unwrap(),
            ),
        );
        assert_eq!(built, decoded);
        assert_eq!(built.encode_body().unwrap(), bytes);
        monster_boundaries(&bytes, false);
        let mut transported_bytes = bytes.clone();
        transported_bytes.splice(1..1, [0, 0xfe]);
        let transported = SmsgMonsterMoveTransport::new(built, Guid::new(0), -2);
        assert_eq!(
            SmsgMonsterMoveTransport::decode_body(&transported_bytes).unwrap(),
            transported
        );
        assert_eq!(transported.encode_body().unwrap(), transported_bytes);
        monster_boundaries(&transported_bytes, true);
        // Independent count-one variants retain exactly the same single vector.
        for flags in if full {
            vec![0x2000, 0x40000, 0x42000]
        } else {
            vec![0]
        } {
            let mut one = bytes.clone();
            one[19..23].copy_from_slice(&u32::to_le_bytes(flags));
            one[27..31].copy_from_slice(&[1, 0, 0, 0]);
            let path = if full {
                SplinePath::full(zero, vec![]).unwrap()
            } else {
                SplinePath::packed(zero, vec![]).unwrap()
            };
            let built = SmsgMonsterMove::new(
                Guid::new(0),
                0x5a,
                vector([0x3f80_0000, 0x4000_0000, 0x4040_0000]),
                0x1122_3344,
                MonsterMoveMode::Normal(
                    MovingSpline::try_new(flags, None, 0x0102_0304, None, path).unwrap(),
                ),
            );
            assert_eq!(SmsgMonsterMove::decode_body(&one).unwrap(), built);
            assert_eq!(built.encode_body().unwrap(), one);
            assert_eq!(built.encoded_body_len().unwrap(), 43);
            monster_boundaries(&one, false);
        }
    }
}

#[test]
fn cyclic_fake_point_orders_have_independent_read_and_write_expectations() {
    for (text, flying) in [
        (
            include_str!("fixtures/spec_021/catmull-cyclic-ground.hex"),
            false,
        ),
        (
            include_str!("fixtures/spec_021/catmull-cyclic-flying.hex"),
            true,
        ),
    ] {
        let bytes = hex(text);
        let decoded = SmsgMonsterMove::decode_body(&bytes).unwrap();
        let MonsterMoveMode::Normal(movement) = decoded.mode() else {
            panic!("normal fixture");
        };
        assert_eq!(movement.path().count(), 3);
        let (first, rest) = movement.path().full_nodes().unwrap();
        if flying {
            assert_eq!(*first, vector([0x3f80_0000, 0x4000_0000, 0x4040_0000]));
        } else {
            assert_eq!(rest.last(), Some(&vector([0, 0, 0])));
        }
        let (a, b) = nodes();
        let path = if flying {
            SplinePath::full(vector([0x3f80_0000, 0x4000_0000, 0x4040_0000]), vec![a, b]).unwrap()
        } else {
            SplinePath::full(a, vec![b, vector([0, 0, 0])]).unwrap()
        };
        let built = SmsgMonsterMove::new(
            Guid::new(0),
            0x5a,
            vector([0x3f80_0000, 0x4000_0000, 0x4040_0000]),
            0x1122_3344,
            MonsterMoveMode::Normal(
                MovingSpline::try_new(
                    if flying { 0x000c_2000 } else { 0x000c_0000 },
                    None,
                    0x0102_0304,
                    None,
                    path,
                )
                .unwrap(),
            ),
        );
        assert_eq!(built, decoded);
        assert_eq!(built.encode_body().unwrap(), bytes);
        assert_eq!(built.encoded_body_len().unwrap(), 67);
        monster_boundaries(&bytes, false);
    }
}

#[test]
fn facing_animation_parabolic_smooth_bits_and_transport_complete_branch_matrix() {
    for smooth in [0, 0x2000, 0x40000, 0x42000] {
        for effects in [0, 0x0020_0000, 0x800, 0x0020_0800] {
            for facing in 0..=4 {
                if facing == 1 {
                    continue;
                }
                let flags = smooth | effects | 0x8010_0101;
                let (first, last) = nodes();
                let path = if smooth == 0 {
                    SplinePath::packed(
                        destination(),
                        vec![
                            PackedOffset::from_quantized([-1, 6, -512]).unwrap(),
                            PackedOffset::from_quantized([1023, -1024, 511]).unwrap(),
                        ],
                    )
                    .unwrap()
                } else {
                    SplinePath::full(first, vec![last]).unwrap()
                };
                let animation = (effects & 0x0020_0000 != 0).then_some(SplineAnimation {
                    id: 0xfe,
                    start_time_bits: 0x9122_3344,
                });
                let parabolic = (effects & 0x800 != 0).then_some(SplineParabolic {
                    acceleration: F32Bits::from_bits(0x7fa1_2345),
                    start_time_bits: 0xf122_3344,
                });
                let movement =
                    MovingSpline::try_new(flags, animation, 0x0102_0304, parabolic, path).unwrap();
                let mode = match facing {
                    0 => MonsterMoveMode::Normal(movement),
                    2 => MonsterMoveMode::FacingSpot {
                        position: vector([0x8000_0000, 0x7fc1_2345, 0xff80_0000]),
                        movement,
                    },
                    3 => MonsterMoveMode::FacingTarget {
                        target: Guid::new(0x8877_6655_4433_2211),
                        movement,
                    },
                    4 => MonsterMoveMode::FacingAngle {
                        angle: F32Bits::from_bits(0x8000_0000),
                        movement,
                    },
                    _ => unreachable!(),
                };
                // Independent literal segments, not serialized production fields.
                let mut expected =
                    hex("81 11 88 5a 00 00 20 41 00 00 30 41 00 00 40 41 44 33 22 11");
                expected.push(facing);
                expected.extend(hex(match facing {
                    2 => "00 00 00 80 45 23 c1 7f 00 00 80 ff",
                    3 => "11 22 33 44 55 66 77 88",
                    4 => "00 00 00 80",
                    _ => "",
                }));
                expected.extend(flags.to_le_bytes());
                if animation.is_some() {
                    expected.extend(hex("fe 44 33 22 91"));
                }
                expected.extend(hex("04 03 02 01"));
                if parabolic.is_some() {
                    expected.extend(hex("45 23 a1 7f 44 33 22 f1"));
                }
                expected.extend(hex(if smooth==0 { "03 00 00 00 00 00 60 41 00 00 70 41 00 00 80 41 ff 37 00 80 ff 03 e0 7f" }
                    else { "02 00 00 00 00 00 a0 3f 00 00 20 c0 00 00 70 40 00 00 80 c0 00 00 b0 40 00 00 c8 c0" }));
                let built = SmsgMonsterMove::new(
                    Guid::new(0x8800_0000_0000_0011),
                    0x5a,
                    start(),
                    0x1122_3344,
                    mode,
                );
                assert_eq!(
                    SmsgMonsterMove::decode_body(&expected).unwrap(),
                    built,
                    "{flags:08x}/{facing} READ"
                );
                assert_eq!(
                    built.encode_body().unwrap(),
                    expected,
                    "{flags:08x}/{facing} WRITE"
                );
                assert_eq!(built.encoded_body_len().unwrap(), expected.len());
                monster_boundaries(&expected, false);
                let mut t = expected.clone();
                t.splice(3..3, hex("42 22 77 80"));
                let transported =
                    SmsgMonsterMoveTransport::new(built, Guid::new(0x0077_0000_0000_2200), i8::MIN);
                assert_eq!(
                    SmsgMonsterMoveTransport::decode_body(&t).unwrap(),
                    transported
                );
                assert_eq!(transported.encode_body().unwrap(), t);
                assert_eq!(transported.encoded_body_len().unwrap(), t.len());
                assert_eq!(transported.seat(), i8::MIN);
                monster_boundaries(&t, true);
            }
        }
    }
}

#[test]
fn packed_offsets_sign_boundaries_quantization_and_raw_words() {
    assert_eq!(
        PackedOffset::from_bits(0x8000_37ff).quantized_components(),
        [-1, 6, -512]
    );
    for parts in [
        [-1024, -1024, -512],
        [1023, 1023, 511],
        [0, 0, 0],
        [-1, 1, -1],
    ] {
        let built = PackedOffset::from_quantized(parts).unwrap();
        assert_eq!(built.quantized_components(), parts);
        let floats = parts.map(|q| F32Bits::from_bits((f32::from(q) * 0.25).to_bits()));
        assert_eq!(PackedOffset::try_from_offsets(floats).unwrap(), built);
    }
    let f = |v: f32| F32Bits::from_bits(v.to_bits());
    assert_eq!(
        PackedOffset::try_from_offsets([f(-0.49), f(1.74), f(-128.24)])
            .unwrap()
            .quantized_components(),
        [-1, 6, -512]
    );
    for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 256.0, -256.25] {
        assert!(matches!(
            PackedOffset::try_from_offsets([f(invalid), f(0.0), f(0.0)]),
            Err(SplineError::Offset { component: "x", .. })
        ));
    }
    for invalid in [128.0, -128.25] {
        assert!(PackedOffset::try_from_offsets([f(0.0), f(0.0), f(invalid)]).is_err());
    }
    for parts in [
        [-1025, 0, 0],
        [1024, 0, 0],
        [0, -1025, 0],
        [0, 1024, 0],
        [0, 0, -513],
        [0, 0, 512],
    ] {
        assert!(PackedOffset::from_quantized(parts).is_err());
    }
}

#[test]
fn constructor_couplings_and_host_width_count_errors_before_allocation_regression() {
    for flags in [
        MovingSpline::ANIMATION,
        MovingSpline::PARABOLIC,
        MovingSpline::FLYING,
        MovingSpline::CATMULLROM,
    ] {
        assert!(matches!(
            MovingSpline::try_new(flags, None, 0, None, SplinePath::packed_zero(destination())),
            Err(SplineError::Presence { .. })
        ));
    }
    assert!(
        MovingSpline::try_new(
            0,
            Some(SplineAnimation {
                id: 0,
                start_time_bits: 0
            }),
            0,
            None,
            SplinePath::packed_zero(destination())
        )
        .is_err()
    );
    assert!(
        MovingSpline::try_new(
            0,
            None,
            0,
            Some(SplineParabolic {
                acceleration: F32Bits::from_bits(0),
                start_time_bits: 0
            }),
            SplinePath::packed_zero(destination())
        )
        .is_err()
    );
    assert!(
        SmsgMonsterMove::decode_body(&hex(include_str!(
            "fixtures/spec_021/unresolved/catmull-zero-count-no-nodes.hex"
        )))
        .is_err()
    );
    for flags in [0, 0x2000, 0x40000, 0x42000] {
        let mut bytes = hex(include_str!("fixtures/spec_021/linear-signed.hex"));
        bytes[19..23].copy_from_slice(&u32::to_le_bytes(flags));
        for count in [3, 0x4000_0000, u32::MAX] {
            bytes[27..31].copy_from_slice(&count.to_le_bytes());
            // Mandatory vector + remaining nodes/offsets + count word. Include
            // count word in checked size: overflow precedes byte feasibility.
            let path_len = usize::try_from(count.saturating_sub(1))
                .ok()
                .and_then(|rest| rest.checked_mul(if flags == 0 { 4 } else { 12 }))
                .and_then(|rest_bytes| rest_bytes.checked_add(16));
            let result = SmsgMonsterMove::decode_body(&bytes);
            match path_len {
                Some(length) => assert!(
                    matches!(
                        result,
                        Err(MonsterMovementError::Spline(SplineError::InfeasibleCount {
                            count: actual_count,
                            needed,
                            remaining,
                        })) if actual_count == count
                            && Some(needed) == length.checked_sub(4)
                            && Some(remaining) == bytes.len().checked_sub(31)
                    ),
                    "flags={flags:#x}, count={count:#x}: {result:?}"
                ),
                None => assert!(
                    matches!(
                        result,
                        Err(MonsterMovementError::Spline(SplineError::CountOverflow))
                    ),
                    "flags={flags:#x}, count={count:#x}: {result:?}"
                ),
            }
        }
    }
}

#[test]
fn every_server_notification_opcode_literal_width_direction_and_bounds() {
    for (opcode, kind) in RATES {
        assert_eq!(kind.opcode(), opcode);
        for (guid, raw) in [
            (0, "00"),
            (0x8800_0000_0033_0011, "85 11 33 88"),
            (0x8877_6655_4433_2211, "ff 11 22 33 44 55 66 77 88"),
        ] {
            let mut bytes = hex(raw);
            bytes.extend(hex("45 23 a1 7f"));
            let built = SplineRate::new(kind, Guid::new(guid), F32Bits::from_bits(0x7fa1_2345));
            assert_eq!(SplineRate::decode_body(kind, &bytes).unwrap(), built);
            assert_eq!(built.encode_body().unwrap(), bytes);
            assert_eq!(built.encoded_body_len().unwrap(), bytes.len());
            for end in 0..bytes.len() {
                assert!(SplineRate::decode_body(kind, &bytes[..end]).is_err());
            }
            bytes.push(0);
            assert!(SplineRate::decode_body(kind, &bytes).is_err());
            server_frame(opcode, &built.encode_body().unwrap());
        }
    }
    for (opcode, kind) in STATES {
        assert_eq!(kind.opcode(), opcode);
        for (guid, raw) in [
            (0, "00"),
            (0x8800_0000_0033_0011, "85 11 33 88"),
            (0x8877_6655_4433_2211, "ff 11 22 33 44 55 66 77 88"),
        ] {
            let mut bytes = hex(raw);
            let built = SplineState::new(kind, Guid::new(guid));
            assert_eq!(SplineState::decode_body(kind, &bytes).unwrap(), built);
            assert_eq!(built.encode_body().unwrap(), bytes);
            assert_eq!(built.encoded_body_len().unwrap(), bytes.len());
            for end in 0..bytes.len() {
                assert!(SplineState::decode_body(kind, &bytes[..end]).is_err());
            }
            bytes.push(0);
            assert!(SplineState::decode_body(kind, &bytes).is_err());
            server_frame(opcode, &built.encode_body().unwrap());
        }
    }
}
#[expect(clippy::unwrap_used, reason = "valid independent fixture framing")]
fn server_frame(opcode: u16, body: &[u8]) {
    assert!(resolve_server_opcode(ServerOpcode::new(opcode)).is_ok());
    assert!(resolve_client_opcode(ClientOpcode::new(u32::from(opcode))).is_err());
    let frame = PreparedServerFrame::new(ServerOpcode::new(opcode), body).unwrap();
    assert_eq!(decode_server_frame(frame.as_bytes()).unwrap().body(), body);
}

#[test]
fn root_is_packed_pitch_native_admitted_and_sync_float_precedes_guid() {
    assert_eq!(
        SplineState::new(SplineStateKind::Root, Guid::new(0x0033_0011))
            .encode_body()
            .unwrap(),
        hex("05 11 33")
    );
    let pitch = SplineRate::new(
        SplineRateKind::Pitch,
        Guid::new(0x0033_0011),
        F32Bits::from_bits(0x3fc0_0000),
    );
    assert_eq!(
        pitch.encode_body().unwrap(),
        hex(include_str!("fixtures/spec_021/pitch-rate.hex"))
    );
    let sync = SmsgFlightSplineSync::new(
        F32Bits::from_bits(0xffc1_2345),
        Guid::new(0x8800_0000_0033_0011),
    );
    let mut bytes = hex("45 23 c1 ff 85 11 33 88");
    assert_eq!(SmsgFlightSplineSync::decode_body(&bytes).unwrap(), sync);
    assert_eq!(sync.encode_body().unwrap(), bytes);
    assert_eq!(sync.encoded_body_len().unwrap(), 8);
    for end in 0..bytes.len() {
        assert!(SmsgFlightSplineSync::decode_body(&bytes[..end]).is_err());
    }
    bytes.push(0);
    assert!(SmsgFlightSplineSync::decode_body(&bytes).is_err());
    server_frame(SmsgFlightSplineSync::OPCODE, &sync.encode_body().unwrap());
    server_frame(
        SmsgMonsterMove::OPCODE,
        &common(MonsterMoveMode::Stop).encode_body().unwrap(),
    );
    server_frame(
        SmsgMonsterMoveTransport::OPCODE,
        &SmsgMonsterMoveTransport::new(common(MonsterMoveMode::Stop), Guid::new(0), -1)
            .encode_body()
            .unwrap(),
    );
}

#[test]
fn spline_done_outer_packed_guid_then_all_130_nested_shapes_then_counter_regression() {
    for row in include_str!("fixtures/spec_018/shapes.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let c: Vec<_> = row.split('\t').collect();
        let info = MovementInfo::try_from(MovementInfoFields {
            flags: MovementFlags::from_bits(u32::from_str_radix(c[1], 16).unwrap()),
            extra_flags: ExtraMovementFlags::from_bits(u16::from_str_radix(c[2], 16).unwrap()),
            timestamp: 0x1122_3344,
            position: Vector4::new(
                [0x8000_0000, 0x7fc1_2345, 0x7fa5_4321, 0xff80_0000].map(F32Bits::from_bits),
            ),
            transport: (c[4] == "1").then(|| {
                TransportMovement::new(
                    Guid::new(u64::from_str_radix(c[3], 16).unwrap()),
                    Vector4::new(
                        [0x3f80_0000, 0xc000_0000, 0x7fca_bcde, 0x8000_0000]
                            .map(F32Bits::from_bits),
                    ),
                    0x5566_7788,
                    0xff,
                    (c[5] == "1").then_some(0x99aa_bbcc),
                )
            }),
            pitch: (c[6] == "1").then_some(F32Bits::from_bits(0x8000_0000)),
            fall_time: 0x0102_0304,
            jump: (c[7] == "1").then_some(JumpMovement::new(
                F32Bits::from_bits(0x40a0_0000),
                F32Bits::from_bits(0x3e80_0000),
                F32Bits::from_bits(0x3f40_0000),
                F32Bits::from_bits(0x40c0_0000),
            )),
            spline_elevation: (c[8] == "1").then_some(F32Bits::from_bits(0xffc0_1234)),
        })
        .unwrap();
        for (guid, prefix) in [
            (0, "00"),
            (0x8800_0000_0033_0011, "85 11 33 88"),
            (0x8877_6655_4433_2211, "ff 11 22 33 44 55 66 77 88"),
        ] {
            let built = CmsgMoveSplineDone::new(Guid::new(guid), info, 0x9122_3344);
            let mut bytes = hex(prefix);
            bytes.extend(hex(c[10]));
            bytes.extend(hex("44 33 22 91"));
            assert_eq!(
                CmsgMoveSplineDone::decode_body(&bytes).unwrap(),
                built,
                "{} READ",
                c[0]
            );
            assert_eq!(built.encode_body().unwrap(), bytes, "{} WRITE", c[0]);
            assert_eq!(built.encoded_body_len().unwrap(), bytes.len());
            for end in 0..bytes.len() {
                assert!(CmsgMoveSplineDone::decode_body(&bytes[..end]).is_err());
            }
            bytes.push(0);
            assert!(CmsgMoveSplineDone::decode_body(&bytes).is_err());
            let frame = PreparedClientFrame::new(
                ClientOpcode::new(CmsgMoveSplineDone::OPCODE),
                &built.encode_body().unwrap(),
            )
            .unwrap();
            assert_eq!(
                decode_client_frame(frame.as_bytes()).unwrap().body(),
                built.encode_body().unwrap()
            );
        }
    }
    assert_eq!(CmsgMoveSplineDone::OPCODE, 0x2c9);
    assert!(resolve_client_opcode(ClientOpcode::new(0x2c9)).is_ok());
    assert!(resolve_server_opcode(ServerOpcode::new(0x2c9)).is_err());
}

#[test]
fn nonminimal_guid_masks_canonicalize_without_dropping_meaning() {
    for (_, kind) in STATES {
        let value = SplineState::decode_body(kind, &hex("81 00 88")).unwrap();
        assert_eq!(value.guid(), Guid::new(0x8800_0000_0000_0000));
        assert_eq!(value.encode_body().unwrap(), hex("80 88"));
    }
    for (_, kind) in RATES {
        let value = SplineRate::decode_body(kind, &hex("81 00 88 00 00 00 80")).unwrap();
        assert_eq!(value.encode_body().unwrap(), hex("80 88 00 00 00 80"));
        assert_eq!(value.rate().bits(), 0x8000_0000);
    }
    for byte in [0, 1, 0x80, 0xff] {
        let value = SmsgMonsterMoveTransport::new(
            SmsgMonsterMove::new(
                Guid::new(u64::MAX),
                byte,
                start(),
                u32::MAX,
                MonsterMoveMode::Stop,
            ),
            Guid::new(u64::MAX),
            i8::from_le_bytes([byte]),
        );
        let bytes = value.encode_body().unwrap();
        assert_eq!(bytes.len(), 37);
        assert_eq!(
            SmsgMonsterMoveTransport::decode_body(&bytes).unwrap(),
            value
        );
    }
}

proptest! {
    #[test]
    fn structured_notifications_raw_rates_and_guid_masks(guid in proptest::num::u64::ANY, word in proptest::num::u32::ANY) {
        for (_,kind) in RATES {
            let value=SplineRate::new(kind,Guid::new(guid),F32Bits::from_bits(word));
            let bytes=value.encode_body().unwrap();
            prop_assert_eq!(bytes.len(),value.encoded_body_len().unwrap());
            prop_assert_eq!(SplineRate::decode_body(kind,&bytes).unwrap(),value);
        }
        for (_,kind) in STATES {
            let value=SplineState::new(kind,Guid::new(guid));
            let bytes=value.encode_body().unwrap();
            prop_assert_eq!(bytes.len(),value.encoded_body_len().unwrap());
            prop_assert_eq!(SplineState::decode_body(kind,&bytes).unwrap(),value);
        }
        let value=SmsgFlightSplineSync::new(F32Bits::from_bits(word),Guid::new(guid));
        let bytes=value.encode_body().unwrap();
        prop_assert_eq!(bytes.len(),value.encoded_body_len().unwrap());
        prop_assert_eq!(SmsgFlightSplineSync::decode_body(&bytes).unwrap(),value);
    }
    #[test]
    fn arbitrary_input_all_decoder_surfaces(bytes in collection::vec(proptest::num::u8::ANY,0..600)) {
        if let Ok(value)=SmsgMonsterMove::decode_body(&bytes) { prop_assert_eq!(value.encode_body().unwrap().len(),value.encoded_body_len().unwrap()); }
        if let Ok(value)=SmsgMonsterMoveTransport::decode_body(&bytes) { prop_assert_eq!(value.encode_body().unwrap().len(),value.encoded_body_len().unwrap()); }
        if let Ok(value)=CmsgMoveSplineDone::decode_body(&bytes) { prop_assert_eq!(value.encode_body().unwrap().len(),value.encoded_body_len().unwrap()); }
        if let Ok(value)=SmsgFlightSplineSync::decode_body(&bytes) { prop_assert_eq!(value.encode_body().unwrap().len(),value.encoded_body_len().unwrap()); }
        for (_,kind) in RATES { if let Ok(value)=SplineRate::decode_body(kind,&bytes) { prop_assert_eq!(value.encode_body().unwrap().len(),value.encoded_body_len().unwrap()); } }
        for (_,kind) in STATES { if let Ok(value)=SplineState::decode_body(kind,&bytes) { prop_assert_eq!(value.encode_body().unwrap().len(),value.encoded_body_len().unwrap()); } }
    }
    #[test]
    fn structured_paths_packed_words_and_float_bits(guid in proptest::num::u64::ANY, flags in proptest::num::u32::ANY, words in collection::vec(proptest::num::u32::ANY,0..20), xyz in proptest::array::uniform3(proptest::num::u32::ANY), seat in proptest::num::i8::ANY) {
        let full=flags&0x42000!=0;
        let first=vector(xyz);
        let path=if full { SplinePath::full(first,words.iter().map(|w|vector([*w,w.rotate_left(7),w.rotate_right(9)])).collect()).unwrap() }
        else { SplinePath::packed(first,words.iter().copied().map(PackedOffset::from_bits).collect()).unwrap() };
        let movement=MovingSpline::try_new(flags,(flags&0x0020_0000!=0).then_some(SplineAnimation{id:0xfe,start_time_bits:u32::MAX}),u32::MAX,(flags&0x800!=0).then_some(SplineParabolic{acceleration:F32Bits::from_bits(xyz[0]),start_time_bits:0x8000_0000}),path).unwrap();
        let value=SmsgMonsterMoveTransport::new(SmsgMonsterMove::new(Guid::new(guid),0xfe,first,0x1122_3344,MonsterMoveMode::FacingTarget{target:Guid::new(!guid),movement}),Guid::new(!guid),seat);
        let bytes=value.encode_body().unwrap();
        prop_assert_eq!(bytes.len(),value.encoded_body_len().unwrap());
        prop_assert_eq!(SmsgMonsterMoveTransport::decode_body(&bytes).unwrap(),value);
        for word in words { let value=PackedOffset::from_bits(word); prop_assert_eq!(PackedOffset::from_quantized(value.quantized_components()).unwrap(),value); }
    }
}
