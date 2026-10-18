//! SPEC-030 provisional native-direction body regressions.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PrimitiveError, Vector3, Vector4};
use wrath_protocol::world::messages::spell_cast::{
    CastFailureTail, CastMovementUpdate, CastTrajectory, CmsgCancelCast, CmsgCastSpell,
    MissileAdjustment, MsgChannelStart, MsgChannelUpdate, RuneCooldowns, SmsgCastFailed,
    SmsgSpellFailedOther, SmsgSpellFailure, SmsgSpellGo, SmsgSpellGoFields, SmsgSpellStart,
    SmsgSpellStartFields, SpellAmmo, SpellCastError, SpellCastTargets, SpellId, SpellMiss,
    SpellTargetFlags, SpellTargetString, TargetLocation,
};
use wrath_protocol::world::movement::info::{
    ExtraMovementFlags, MovementFlags, MovementInfo, MovementInfoError, MovementInfoFields,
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

fn is_truncated(error: &SpellCastError) -> bool {
    matches!(
        error,
        SpellCastError::Read(ReadError::Truncated { .. })
            | SpellCastError::Primitive(PrimitiveError::Read(ReadError::Truncated { .. }))
            | SpellCastError::MovementInfo(MovementInfoError::Read(ReadError::Truncated { .. }))
    )
}

#[expect(
    clippy::unwrap_used,
    reason = "test prefix bounds are derived from each checked-in fixture"
)]
fn assert_boundaries<T>(bytes: &[u8], decode: impl Fn(&[u8]) -> Result<T, SpellCastError>) {
    for end in 0..bytes.len() {
        assert!(
            decode(bytes.get(..end).unwrap()).is_err_and(|error| is_truncated(&error)),
            "prefix {end}"
        );
    }

    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(SpellCastError::Read(ReadError::TrailingBytes {
            offset,
            remaining: 1
        })) if offset == bytes.len()
    ));
}

#[expect(
    clippy::unwrap_used,
    reason = "test prefixes and expected raw words come from checked-in literals"
)]
fn assert_cast_failed_boundaries(bytes: &[u8]) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        match end {
            6 if bytes.len() > 6 => {
                let decoded = SmsgCastFailed::decode_body(prefix).unwrap();
                assert_eq!(decoded.tail(), CastFailureTail::None);
            }
            10 if bytes.len() > 10 => {
                let decoded = SmsgCastFailed::decode_body(prefix).unwrap();
                let first = u32::from_le_bytes(bytes.get(6..10).unwrap().try_into().unwrap());
                assert_eq!(decoded.tail(), CastFailureTail::One(first));
            }
            _ => assert!(
                SmsgCastFailed::decode_body(prefix).is_err_and(|error| is_truncated(&error)),
                "prefix {end}"
            ),
        }
    }

    if bytes.len() == 14 {
        let mut trailing = bytes.to_vec();
        trailing.push(0xEE);
        assert!(matches!(
            SmsgCastFailed::decode_body(&trailing),
            Err(SpellCastError::Read(ReadError::TrailingBytes {
                offset: 14,
                remaining: 1
            }))
        ));
    }
}

#[test]
fn selected_spell_opcodes_keep_directional_wire_values() {
    assert_eq!(CmsgCancelCast::OPCODE, 0x012F);
    assert_eq!(CmsgCastSpell::OPCODE, 0x012E);
    assert_eq!(SmsgCastFailed::OPCODE, 0x0130);
    assert_eq!(SmsgSpellStart::OPCODE, 0x0131);
    assert_eq!(SmsgSpellGo::OPCODE, 0x0132);
    assert_eq!(SmsgSpellFailure::OPCODE, 0x0133);
    assert_eq!(MsgChannelStart::OPCODE, 0x0139);
    assert_eq!(MsgChannelUpdate::OPCODE, 0x013A);
    assert_eq!(SmsgSpellFailedOther::OPCODE, 0x02A6);
}

#[test]
fn cancel_cast_preserves_raw_counter_and_spell_word() {
    let bytes = fixture(include_str!("fixtures/spec_030/cancel-cast.hex"));
    let value = CmsgCancelCast::new(0xFE, SpellId::new(0x1122_3344));
    let decoded = CmsgCancelCast::decode_body(&bytes).unwrap();
    assert_eq!(decoded, value);
    assert_eq!(decoded.cancel_count(), 0xFE);
    assert_eq!(decoded.spell_id().value(), 0x1122_3344);
    assert_eq!(decoded.encoded_body_len(), 5);
    assert_eq!(bytes.len(), 5);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_boundaries(&bytes, CmsgCancelCast::decode_body);
}

#[test]
fn spell_failure_uses_packed_guid_and_retains_raw_result() {
    let bytes = fixture(include_str!("fixtures/spec_030/spell-failure.hex"));
    let value = SmsgSpellFailure::new(
        Guid::new(0x1122_3344_5566_7788),
        0xFE,
        SpellId::new(0xAABB_CCDD),
        0x7F,
    );
    let decoded = SmsgSpellFailure::decode_body(&bytes).unwrap();
    assert_eq!(decoded, value);
    assert_eq!(decoded.caster().value(), 0x1122_3344_5566_7788);
    assert_eq!(decoded.extra_casts(), 0xFE);
    assert_eq!(decoded.spell_id().value(), 0xAABB_CCDD);
    assert_eq!(decoded.result(), 0x7F);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_boundaries(&bytes, SmsgSpellFailure::decode_body);
}

#[test]
fn spell_failed_other_accepts_sparse_packed_guid_and_unknown_octets() {
    let bytes = fixture(include_str!("fixtures/spec_030/spell-failed-other.hex"));
    let value = SmsgSpellFailedOther::new(
        Guid::new(0x0100_0000_0000_0000),
        0x02,
        SpellId::new(0x1122_3344),
        0xFE,
    );
    let decoded = SmsgSpellFailedOther::decode_body(&bytes).unwrap();
    assert_eq!(decoded, value);
    assert_eq!(decoded.caster().value(), 0x0100_0000_0000_0000);
    assert_eq!(decoded.extra_casts(), 0x02);
    assert_eq!(decoded.result(), 0xFE);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_boundaries(&bytes, SmsgSpellFailedOther::decode_body);
}

#[test]
fn channel_start_preserves_order_and_independent_words() {
    let bytes = fixture(include_str!("fixtures/spec_030/channel-start.hex"));
    let value = MsgChannelStart::new(
        Guid::new(0x0102_0304_0506_0708),
        SpellId::new(0x1122_3344),
        0x5566_7788,
    );
    let decoded = MsgChannelStart::decode_body(&bytes).unwrap();
    assert_eq!(decoded, value);
    assert_eq!(decoded.spell_id().value(), 0x1122_3344);
    assert_eq!(decoded.duration_ms(), 0x5566_7788);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_boundaries(&bytes, MsgChannelStart::decode_body);
}

#[test]
fn cast_failed_preserves_raw_results_and_remainder_selected_tail_shapes() {
    let bodies = include_str!("fixtures/spec_030/cast-failed-details.hex")
        .lines()
        .map(fixture)
        .collect::<Vec<_>>();
    let cases = [
        (0x66, CastFailureTail::One(0x5566_7788)),
        (0x65, CastFailureTail::One(0x5566_7788)),
        (
            0x83,
            CastFailureTail::Two {
                first: 0x5566_7788,
                second: 0xA1B2_C3D4,
            },
        ),
        (
            0x82,
            CastFailureTail::Two {
                first: 0x5566_7788,
                second: 0xA1B2_C3D4,
            },
        ),
        (
            0x1D,
            CastFailureTail::Two {
                first: 0x5566_7788,
                second: 0xA1B2_C3D4,
            },
        ),
        (
            0x1E,
            CastFailureTail::Two {
                first: 0x5566_7788,
                second: 0xA1B2_C3D4,
            },
        ),
        (
            0x1F,
            CastFailureTail::Two {
                first: 0x5566_7788,
                second: 0xA1B2_C3D4,
            },
        ),
        (0x81, CastFailureTail::One(0x5566_7788)),
        (0xAC, CastFailureTail::One(0x5566_7788)),
        (0x64, CastFailureTail::One(0x5566_7788)),
        (0x93, CastFailureTail::One(0x5566_7788)),
        (0x36, CastFailureTail::One(0x5566_7788)),
        (
            0x37,
            CastFailureTail::Two {
                first: 0x5566_7788,
                second: 0xA1B2_C3D4,
            },
        ),
        (
            0x96,
            CastFailureTail::Two {
                first: 0x5566_7788,
                second: 0xA1B2_C3D4,
            },
        ),
        (0xB5, CastFailureTail::One(0x5566_7788)),
        (0xFE, CastFailureTail::None),
        (0x66, CastFailureTail::None),
        (0xFE, CastFailureTail::One(0x5566_7788)),
        (
            0xFE,
            CastFailureTail::Two {
                first: 0x5566_7788,
                second: 0xA1B2_C3D4,
            },
        ),
    ];

    assert_eq!(bodies.len(), cases.len());
    for (index, (result, tail)) in cases.into_iter().enumerate() {
        let bytes = bodies.get(index).unwrap();
        let decoded = SmsgCastFailed::decode_body(bytes).unwrap();
        let value = SmsgCastFailed::new(0xFE, SpellId::new(0x1122_3344), result, tail);
        assert_eq!(decoded, value, "result {result:#04x}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
        assert_eq!(decoded.encode_body().unwrap(), *bytes);
        assert_cast_failed_boundaries(bytes);
    }
}

#[test]
fn channel_update_preserves_sparse_guid_and_raw_time() {
    let bytes = fixture(include_str!("fixtures/spec_030/channel-update.hex"));
    let value = MsgChannelUpdate::new(Guid::new(0x0000_0000_0000_AA00), 0xFEDC_BA98);
    let decoded = MsgChannelUpdate::decode_body(&bytes).unwrap();
    assert_eq!(decoded, value);
    assert_eq!(decoded.caster().value(), 0x0000_0000_0000_AA00);
    assert_eq!(decoded.remaining_ms(), 0xFEDC_BA98);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_boundaries(&bytes, MsgChannelUpdate::decode_body);
}

#[expect(
    clippy::unwrap_used,
    reason = "test-owned movement fields satisfy checked movement invariants"
)]
fn movement_info_value() -> MovementInfo {
    MovementInfo::try_from(MovementInfoFields {
        flags: MovementFlags::from_bits(0),
        extra_flags: ExtraMovementFlags::from_bits(0),
        timestamp: 0x1234_5678,
        position: Vector4::new([
            F32Bits::from_bits(0x3F80_0000),
            F32Bits::from_bits(0xC000_0000),
            F32Bits::from_bits(0x4120_0000),
            F32Bits::from_bits(0x8000_0000),
        ]),
        transport: None,
        pitch: None,
        fall_time: 0x0102_0304,
        jump: None,
        spline_elevation: None,
    })
    .unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "test fixture index is bounded to the 128-byte target array"
)]
fn target_bytes() -> SpellTargetString {
    let mut bytes = [0_u8; SpellTargetString::LEN];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::try_from(index).unwrap();
    }
    SpellTargetString::new(bytes)
}

#[expect(
    clippy::unwrap_used,
    reason = "independent target fixture fields match their explicit raw mask"
)]
fn start_targets() -> SpellCastTargets {
    SpellCastTargets::try_new(
        SpellTargetFlags::from_bits(0x8000_2072),
        Some(Guid::new(0x0100_0000_0000_0000)),
        Some(Guid::new(0x0000_0000_0000_AB00)),
        Some(TargetLocation::new(
            Guid::new(0x1100_0000_0000_0000),
            Vector3::new([
                F32Bits::from_bits(0x3F80_0000),
                F32Bits::from_bits(0xC000_0000),
                F32Bits::from_bits(0x7FC0_1234),
            ]),
        )),
        Some(TargetLocation::new(
            Guid::new(0),
            Vector3::new([
                F32Bits::from_bits(0xBF80_0000),
                F32Bits::from_bits(0x3F00_0000),
                F32Bits::from_bits(0x8000_0000),
            ]),
        )),
        Some(target_bytes()),
    )
    .unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "independent target fixture fields match their explicit raw mask"
)]
fn go_targets() -> SpellCastTargets {
    SpellCastTargets::try_new(
        SpellTargetFlags::from_bits(0x8000_2040),
        None,
        None,
        None,
        Some(TargetLocation::new(
            Guid::new(0x0100_0000_0000_0000),
            Vector3::new([
                F32Bits::from_bits(0xC000_0000),
                F32Bits::from_bits(0x4050_0000),
                F32Bits::from_bits(0x7FC0_ABCD),
            ]),
        )),
        Some(target_bytes()),
    )
    .unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "minimal fixture has no selector-dependent target fields"
)]
fn minimal_targets() -> SpellCastTargets {
    SpellCastTargets::try_new(
        SpellTargetFlags::from_bits(0x8000_0000),
        None,
        None,
        None,
        None,
        None,
    )
    .unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "test fixture fields satisfy rune-transition selector invariants"
)]
fn start_all_fields() -> SmsgSpellStartFields {
    SmsgSpellStartFields {
        cast_item: Guid::new(0x0102_0304_0506_0708),
        caster: Guid::new(0xA0B0_C0D0_E0F0_1020),
        cast_count: 0xFE,
        spell_id: SpellId::new(0x1122_3344),
        flags: 0x0060_0820,
        timer: 0x5566_7788,
        targets: start_targets(),
        power: Some(0xCAFE_BABE),
        rune_update: Some(RuneCooldowns::try_new(0x3F, 0x35, vec![0x12, 0x34]).unwrap()),
        ammo: Some(SpellAmmo::new(0xA1B2_C3D4, 0x5566_7788)),
        unknown_23: Some([0xDEAD_BEEF, 0x0102_0304]),
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "test fixture fields satisfy miss and rune selector invariants"
)]
fn go_all_fields() -> SmsgSpellGoFields {
    SmsgSpellGoFields {
        cast_item: Guid::new(0),
        caster: Guid::new(0x0102_0304_0506_0708),
        extra_casts: 0xFE,
        spell_id: SpellId::new(0xAABB_CCDD),
        flags: 0x002A_0820,
        timestamp: 0x1234_5678,
        hits: vec![
            Guid::new(0x0102_0304_0506_0708),
            Guid::new(0xA1A2_A3A4_A5A6_A7A8),
        ],
        misses: vec![
            SpellMiss::try_new(Guid::new(0x1122_3344_5566_7788), 0x0B, Some(0xE1)).unwrap(),
            SpellMiss::try_new(Guid::new(0x8877_6655_4433_2211), 0xFE, None).unwrap(),
        ],
        targets: go_targets(),
        power: Some(0x1234_5678),
        rune_update: Some(RuneCooldowns::try_new(0x35, 0x31, vec![0x9D]).unwrap()),
        missile_adjustment: Some(MissileAdjustment::new(
            F32Bits::from_bits(0x7FC0_1234),
            0x1020_3040,
        )),
        ammo: Some(SpellAmmo::new(0xB1B2_B3B4, 0xC1C2_C3C4)),
        visual_chain: Some([0x0102_0304, 0xAABB_CCDD]),
        destination_extra: None,
    }
}

fn minimal_go_fields() -> SmsgSpellGoFields {
    SmsgSpellGoFields {
        cast_item: Guid::new(0),
        caster: Guid::new(0),
        extra_casts: 0,
        spell_id: SpellId::new(0),
        flags: 0,
        timestamp: 0,
        hits: Vec::new(),
        misses: Vec::new(),
        targets: minimal_targets(),
        power: None,
        rune_update: None,
        missile_adjustment: None,
        ammo: None,
        visual_chain: None,
        destination_extra: None,
    }
}

#[test]
fn cast_spell_preserves_raw_flags_and_fixed_target_buffer() {
    let empty_bytes = fixture(include_str!(
        "fixtures/spec_030/cast-spell-no-trajectory.hex"
    ));
    let empty_value = CmsgCastSpell::try_new(
        0xA5,
        SpellId::new(0x1122_3344),
        0xFC,
        minimal_targets(),
        None,
    )
    .unwrap();
    let empty_decoded = CmsgCastSpell::decode_body(&empty_bytes).unwrap();
    assert_eq!(empty_decoded, empty_value);
    assert_eq!(empty_decoded.cast_flags(), 0xFC);
    assert_eq!(empty_decoded.encode_body().unwrap(), empty_bytes);
    assert_eq!(empty_decoded.encoded_body_len().unwrap(), 10);
    assert_boundaries(&empty_bytes, CmsgCastSpell::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_030/cast-spell-movement.hex"));
    let value = CmsgCastSpell::try_new(
        0xFF,
        SpellId::new(0xAABB_CCDD),
        0x82,
        minimal_targets(),
        Some(CastTrajectory::new(
            F32Bits::from_bits(0x3FC0_0000),
            F32Bits::from_bits(0x4010_0000),
            Some(CastMovementUpdate::new(
                0x5566_7788,
                Guid::new(0xAABB),
                movement_info_value(),
            )),
        )),
    )
    .unwrap();
    let decoded = CmsgCastSpell::decode_body(&bytes).unwrap();
    assert_eq!(decoded, value);
    assert_eq!(
        decoded.trajectory().unwrap().movement().unwrap().opcode(),
        0x5566_7788
    );
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_boundaries(&bytes, CmsgCastSpell::decode_body);
}

#[test]
fn spell_start_uses_native_128_byte_string_before_all_suffix_groups() {
    let bytes = fixture(include_str!("fixtures/spec_030/spell-start-all-fields.hex"));
    let expected = SmsgSpellStart::try_new(start_all_fields()).unwrap();
    let decoded = SmsgSpellStart::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.fields().flags, 0x0060_0820);
    assert_eq!(
        decoded.fields().rune_update.as_ref().unwrap().cooldowns(),
        &[0x12, 0x34]
    );
    let string = decoded.fields().targets.target_string().unwrap().as_bytes();
    assert_eq!(string.first(), Some(&0));
    assert_eq!(string.get(127), Some(&127));
    assert_eq!(decoded.encoded_body_len().unwrap(), 218);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_boundaries(&bytes, SmsgSpellStart::decode_body);

    let minimal = fixture(include_str!(
        "fixtures/spec_030/spell-start-no-optionals.hex"
    ));
    let minimal_decoded = SmsgSpellStart::decode_body(&minimal).unwrap();
    assert_eq!(minimal_decoded.fields().flags, 0);
    assert_eq!(minimal_decoded.fields().targets.flags().bits(), 0x8000_0000);
    assert_eq!(minimal_decoded.encode_body().unwrap(), minimal);
    assert_boundaries(&minimal, SmsgSpellStart::decode_body);
}

#[test]
fn spell_go_preserves_hit_miss_and_mask_selected_suffixes() {
    let bytes = fixture(include_str!("fixtures/spec_030/spell-go-all-fields.hex"));
    let mut expected_fields = go_all_fields();
    expected_fields.destination_extra = Some(0xFE);
    let expected = SmsgSpellGo::try_new(expected_fields).unwrap();
    let decoded = SmsgSpellGo::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.fields().hits.len(), 2);
    assert_eq!(
        decoded.fields().misses.first().unwrap().reflect_result(),
        Some(0xE1)
    );
    assert_eq!(decoded.fields().misses.get(1).unwrap().miss_info(), 0xFE);
    assert_eq!(
        decoded.fields().rune_update.as_ref().unwrap().cooldowns(),
        &[0x9D]
    );
    let string = decoded.fields().targets.target_string().unwrap().as_bytes();
    assert_eq!(string.first(), Some(&0));
    assert_eq!(string.get(127), Some(&127));
    assert_eq!(decoded.fields().destination_extra, Some(0xFE));
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_boundaries(&bytes, SmsgSpellGo::decode_body);

    let minimal = fixture(include_str!("fixtures/spec_030/spell-go-no-optionals.hex"));
    let minimal_decoded = SmsgSpellGo::decode_body(&minimal).unwrap();
    assert_eq!(minimal_decoded.fields().hits.len(), 0);
    assert_eq!(minimal_decoded.fields().misses.len(), 0);
    assert_eq!(minimal_decoded.encode_body().unwrap(), minimal);
    assert_boundaries(&minimal, SmsgSpellGo::decode_body);
}

#[test]
fn spell_target_and_conditional_constructors_protect_coupled_fields() {
    assert!(matches!(
        SpellCastTargets::try_new(
            SpellTargetFlags::from_bits(SpellTargetFlags::STRING),
            None,
            None,
            None,
            None,
            None,
        ),
        Err(SpellCastError::ConditionalFieldMismatch {
            field: "target_string",
            ..
        })
    ));
    assert!(matches!(
        CmsgCastSpell::try_new(0, SpellId::new(1), 0x02, minimal_targets(), None),
        Err(SpellCastError::ConditionalFieldMismatch {
            field: "trajectory",
            ..
        })
    ));
    assert!(matches!(
        SpellMiss::try_new(Guid::new(1), SpellMiss::REFLECT, None),
        Err(SpellCastError::ConditionalFieldMismatch {
            field: "spell miss reflect result",
            ..
        })
    ));
    assert!(matches!(
        RuneCooldowns::try_new(0x3F, 0x35, vec![0x01]),
        Err(SpellCastError::RuneCooldownCountMismatch {
            expected: 2,
            actual: 1
        })
    ));
    let mut start_fields = start_all_fields();
    start_fields.flags = 0;
    assert!(matches!(
        SmsgSpellStart::try_new(start_fields),
        Err(SpellCastError::ConditionalFieldMismatch { field: "power", .. })
    ));
    let mut go_fields = go_all_fields();
    go_fields.flags = 0;
    assert!(matches!(
        SmsgSpellGo::try_new(go_fields),
        Err(SpellCastError::ConditionalFieldMismatch { field: "power", .. })
    ));
    let mut unsupported_movement =
        fixture(include_str!("fixtures/spec_030/cast-spell-movement.hex"));
    *unsupported_movement.get_mut(18).unwrap() = 2;
    assert!(matches!(
        CmsgCastSpell::decode_body(&unsupported_movement),
        Err(SpellCastError::UnsupportedLayout {
            field: "client movement data",
            value: 2
        })
    ));
}

#[test]
fn spell_go_checks_count_feasibility_before_iteration_and_accepts_u8_maximum() {
    let minimal = fixture(include_str!("fixtures/spec_030/spell-go-no-optionals.hex"));
    let mut impossible_hits = minimal.clone();
    *impossible_hits.get_mut(15).unwrap() = u8::MAX;
    assert!(matches!(
        SmsgSpellGo::decode_body(&impossible_hits),
        Err(SpellCastError::Read(ReadError::Truncated {
            needed: 2045,
            ..
        }))
    ));
    let mut impossible_misses = minimal;
    *impossible_misses.get_mut(16).unwrap() = u8::MAX;
    assert!(matches!(
        SmsgSpellGo::decode_body(&impossible_misses),
        Err(SpellCastError::Read(ReadError::Truncated {
            needed: 2299,
            ..
        }))
    ));

    let mut fields = minimal_go_fields();
    fields.hits = vec![Guid::new(0); usize::from(u8::MAX)];
    let maximum = SmsgSpellGo::try_new(fields).unwrap();
    let encoded = maximum.encode_body().unwrap();
    assert_eq!(encoded.get(15), Some(&u8::MAX));
    assert_eq!(
        maximum.encoded_body_len().unwrap(),
        21 + 8 * usize::from(u8::MAX)
    );
    assert_eq!(
        SmsgSpellGo::decode_body(&encoded)
            .unwrap()
            .fields()
            .hits
            .len(),
        255
    );

    let mut maximum_misses = minimal_go_fields();
    maximum_misses.misses = vec![SpellMiss::try_new(Guid::new(0), 0xFE, None).unwrap(); 255];
    let maximum_misses = SmsgSpellGo::try_new(maximum_misses).unwrap();
    let encoded_misses = maximum_misses.encode_body().unwrap();
    assert_eq!(encoded_misses.get(16), Some(&u8::MAX));
    assert_eq!(
        maximum_misses.encoded_body_len().unwrap(),
        21 + 9 * usize::from(u8::MAX)
    );
    assert_eq!(
        SmsgSpellGo::decode_body(&encoded_misses)
            .unwrap()
            .fields()
            .misses
            .len(),
        255
    );

    let mut too_many = minimal_go_fields();
    too_many.hits = vec![Guid::new(0); usize::from(u8::MAX) + 1];
    assert!(matches!(
        SmsgSpellGo::try_new(too_many),
        Err(SpellCastError::CountTooLarge {
            field: "spell hit targets",
            count: 256
        })
    ));
    let mut too_many_misses = minimal_go_fields();
    too_many_misses.misses = vec![SpellMiss::try_new(Guid::new(0), 0xFE, None).unwrap(); 256];
    assert!(matches!(
        SmsgSpellGo::try_new(too_many_misses),
        Err(SpellCastError::CountTooLarge {
            field: "spell miss targets",
            count: 256
        })
    ));
}

proptest! {
    #[test]
    fn arbitrary_spell_body_inputs_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..512)) {
        if let Ok(value) = CmsgCancelCast::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len(), encoded.len());
            prop_assert_eq!(CmsgCancelCast::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgCastFailed::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgCastFailed::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgSpellFailure::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellFailure::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgSpellFailedOther::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellFailedOther::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgCastSpell::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgCastSpell::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgSpellStart::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellStart::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgSpellGo::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellGo::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = MsgChannelStart::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(MsgChannelStart::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = MsgChannelUpdate::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(MsgChannelUpdate::decode_body(&encoded).unwrap(), value);
        }
    }
}
