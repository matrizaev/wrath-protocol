//! SPEC-030 body fixtures, native/source regressions, and bounded-input tests.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PrimitiveError, Vector3, Vector4};
use wrath_protocol::world::messages::spell_cast::{
    CastFailureTail, CastMovementUpdate, CastTrajectory, CmsgCancelCast, CmsgCancelChanneling,
    CmsgCastSpell, CmsgPetCastSpell, CmsgSpellClick, CmsgUpdateMissileTrajectory,
    CmsgUpdateMissileTrajectoryFields, CmsgUpdateProjectilePosition, MissileAdjustment,
    MsgChannelStart, MsgChannelUpdate, RuneCooldowns, SmsgCastFailed, SmsgNotifyDestLocSpellCast,
    SmsgPetCastFailed, SmsgResumeCastBar, SmsgSetProjectilePosition, SmsgSpellDelayed,
    SmsgSpellFailedOther, SmsgSpellFailure, SmsgSpellGo, SmsgSpellGoFields, SmsgSpellStart,
    SmsgSpellStartFields, SmsgSpellUpdateChainTargets, SpellAmmo, SpellCastError, SpellCastTargets,
    SpellId, SpellMiss, SpellTargetFlags, SpellTargetString, TargetLocation,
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
    let _: u32 = CmsgCancelCast::OPCODE;
    let _: u32 = CmsgCastSpell::OPCODE;
    let _: u32 = CmsgCancelChanneling::OPCODE;
    let _: u32 = CmsgPetCastSpell::OPCODE;
    let _: u32 = CmsgSpellClick::OPCODE;
    let _: u32 = CmsgUpdateMissileTrajectory::OPCODE;
    let _: u32 = CmsgUpdateProjectilePosition::OPCODE;
    let _: u16 = SmsgCastFailed::OPCODE;
    let _: u16 = SmsgSpellStart::OPCODE;
    let _: u16 = SmsgSpellGo::OPCODE;
    let _: u16 = SmsgSpellFailure::OPCODE;
    let _: u16 = SmsgPetCastFailed::OPCODE;
    let _: u16 = MsgChannelStart::OPCODE;
    let _: u16 = MsgChannelUpdate::OPCODE;
    let _: u16 = SmsgResumeCastBar::OPCODE;
    let _: u16 = SmsgSpellDelayed::OPCODE;
    let _: u16 = SmsgSpellFailedOther::OPCODE;
    let _: u16 = SmsgSpellUpdateChainTargets::OPCODE;
    let _: u16 = SmsgNotifyDestLocSpellCast::OPCODE;
    let _: u16 = SmsgSetProjectilePosition::OPCODE;

    assert_eq!(CmsgCancelCast::OPCODE, 0x012F);
    assert_eq!(CmsgCastSpell::OPCODE, 0x012E);
    assert_eq!(SmsgCastFailed::OPCODE, 0x0130);
    assert_eq!(SmsgSpellStart::OPCODE, 0x0131);
    assert_eq!(SmsgSpellGo::OPCODE, 0x0132);
    assert_eq!(SmsgSpellFailure::OPCODE, 0x0133);
    assert_eq!(MsgChannelStart::OPCODE, 0x0139);
    assert_eq!(MsgChannelUpdate::OPCODE, 0x013A);
    assert_eq!(SmsgSpellFailedOther::OPCODE, 0x02A6);
    assert_eq!(SmsgPetCastFailed::OPCODE, 0x0138);
    assert_eq!(CmsgCancelChanneling::OPCODE, 0x013B);
    assert_eq!(SmsgResumeCastBar::OPCODE, 0x014D);
    assert_eq!(SmsgSpellDelayed::OPCODE, 0x01E2);
    assert_eq!(CmsgPetCastSpell::OPCODE, 0x01F0);
    assert_eq!(SmsgSpellUpdateChainTargets::OPCODE, 0x0330);
    assert_eq!(CmsgSpellClick::OPCODE, 0x03F8);
    assert_eq!(CmsgUpdateMissileTrajectory::OPCODE, 0x0462);
    assert_eq!(SmsgNotifyDestLocSpellCast::OPCODE, 0x048E);
    assert_eq!(CmsgUpdateProjectilePosition::OPCODE, 0x04BE);
    assert_eq!(SmsgSetProjectilePosition::OPCODE, 0x04BF);
}

#[test]
fn cancel_cast_preserves_raw_counter_and_spell_word() {
    let bytes = fixture(include_str!("fixtures/spec_030/cancel-cast.hex"));
    let value = CmsgCancelCast::try_new(0xFE, SpellId::new(0x1122_3344)).unwrap();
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
    let value = SmsgSpellFailure::try_new(
        Guid::new(0x1122_3344_5566_7788),
        0xFE,
        SpellId::new(0xAABB_CCDD),
        0x7F,
    )
    .unwrap();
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
    let value = SmsgSpellFailedOther::try_new(
        Guid::new(0x0100_0000_0000_0000),
        0x02,
        SpellId::new(0x1122_3344),
        0xFE,
    )
    .unwrap();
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
    let value = MsgChannelStart::try_new(
        Guid::new(0x0102_0304_0506_0708),
        SpellId::new(0x1122_3344),
        0x5566_7788,
    )
    .unwrap();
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
        let value = SmsgCastFailed::try_new(0xFE, SpellId::new(0x1122_3344), result, tail).unwrap();
        assert_eq!(decoded, value, "result {result:#04x}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
        assert_eq!(decoded.encode_body().unwrap(), *bytes);
        assert_cast_failed_boundaries(bytes);
    }
}

#[test]
fn channel_update_preserves_sparse_guid_and_raw_time() {
    let bytes = fixture(include_str!("fixtures/spec_030/channel-update.hex"));
    let value = MsgChannelUpdate::try_new(Guid::new(0x0000_0000_0000_AA00), 0xFEDC_BA98).unwrap();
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

#[expect(
    clippy::unwrap_used,
    reason = "selector-case target fields match their explicit raw masks"
)]
fn selected_targets(
    flags: u32,
    object: Option<Guid>,
    item: Option<Guid>,
    source: Option<TargetLocation>,
    destination: Option<TargetLocation>,
    target_string: Option<SpellTargetString>,
) -> SpellCastTargets {
    SpellCastTargets::try_new(
        SpellTargetFlags::from_bits(flags),
        object,
        item,
        source,
        destination,
        target_string,
    )
    .unwrap()
}

struct TargetSelectorCase {
    label: &'static str,
    targets: SpellCastTargets,
    encoded_len: usize,
}

fn object_selector_case(label: &'static str, flag: u32) -> TargetSelectorCase {
    TargetSelectorCase {
        label,
        targets: selected_targets(flag, Some(Guid::new(0xAA00)), None, None, None, None),
        encoded_len: 12,
    }
}

fn item_selector_case(label: &'static str, flag: u32) -> TargetSelectorCase {
    TargetSelectorCase {
        label,
        targets: selected_targets(flag, None, Some(Guid::new(0xBB00)), None, None, None),
        encoded_len: 12,
    }
}

fn target_selector_cases() -> [TargetSelectorCase; 10] {
    [
        object_selector_case("object bit 0x00000002", 0x0000_0002),
        object_selector_case("object bit 0x00000200", 0x0000_0200),
        object_selector_case("object bit 0x00000800", 0x0000_0800),
        object_selector_case("object bit 0x00008000", 0x0000_8000),
        object_selector_case("object bit 0x00010000", 0x0001_0000),
        item_selector_case("item bit 0x00000010", 0x0000_0010),
        item_selector_case("item bit 0x00001000", 0x0000_1000),
        TargetSelectorCase {
            label: "source-location bit",
            targets: selected_targets(
                SpellTargetFlags::SOURCE_LOCATION,
                None,
                None,
                Some(TargetLocation::new(
                    Guid::new(0xCC00),
                    vector3_value(0x3F80_0000, 0xC000_0000, 0x4040_0000),
                )),
                None,
                None,
            ),
            encoded_len: 24,
        },
        TargetSelectorCase {
            label: "destination-location bit",
            targets: selected_targets(
                SpellTargetFlags::DESTINATION_LOCATION,
                None,
                None,
                None,
                Some(TargetLocation::new(
                    Guid::new(0xDD00),
                    vector3_value(0xBF80_0000, 0x3F00_0000, 0x8000_0000),
                )),
                None,
            ),
            encoded_len: 24,
        },
        TargetSelectorCase {
            label: "string bit",
            targets: selected_targets(
                SpellTargetFlags::STRING,
                None,
                None,
                None,
                None,
                Some(target_bytes()),
            ),
            encoded_len: 138,
        },
    ]
}

#[test]
fn cast_target_selector_bits_each_add_only_their_native_field() {
    let cases = target_selector_cases();
    let fixture_bodies = include_str!("fixtures/spec_030/cast-target-selector-bits.hex")
        .lines()
        .collect::<Vec<_>>();
    assert_eq!(fixture_bodies.len(), cases.len());

    for (index, case) in cases.into_iter().enumerate() {
        let bytes = fixture(fixture_bodies.get(index).unwrap());
        let expected =
            CmsgCastSpell::try_new(0xFE, SpellId::new(0x1122_3344), 0, case.targets, None).unwrap();
        let decoded = CmsgCastSpell::decode_body(&bytes).unwrap();
        assert_eq!(bytes.len(), case.encoded_len, "{}", case.label);
        assert_eq!(decoded, expected, "{}", case.label);
        assert_eq!(decoded.targets(), case.targets, "{}", case.label);
        assert_eq!(decoded.encoded_body_len().unwrap(), case.encoded_len);
        assert_eq!(decoded.encode_body().unwrap(), bytes);
        assert_boundaries(&bytes, CmsgCastSpell::decode_body);
    }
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

#[expect(
    clippy::unwrap_used,
    reason = "zero movement fixture satisfies all movement flag invariants"
)]
fn zero_movement_info() -> MovementInfo {
    MovementInfo::try_from(MovementInfoFields {
        flags: MovementFlags::from_bits(0),
        extra_flags: ExtraMovementFlags::from_bits(0),
        timestamp: 0,
        position: Vector4::new([F32Bits::from_bits(0); 4]),
        transport: None,
        pitch: None,
        fall_time: 0,
        jump: None,
        spline_elevation: None,
    })
    .unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "empty spell targets have no conditional fields"
)]
fn empty_targets() -> SpellCastTargets {
    SpellCastTargets::try_new(SpellTargetFlags::from_bits(0), None, None, None, None, None).unwrap()
}

fn vector3_value(x: u32, y: u32, z: u32) -> Vector3 {
    Vector3::new([
        F32Bits::from_bits(x),
        F32Bits::from_bits(y),
        F32Bits::from_bits(z),
    ])
}

#[test]
fn native_small_spell_bodies_match_independent_literals() {
    let cancel_bytes = fixture(include_str!("fixtures/spec_030/cancel-channeling.hex"));
    let cancel = CmsgCancelChanneling::try_new(SpellId::new(0x1122_3344)).unwrap();
    assert_eq!(
        CmsgCancelChanneling::decode_body(&cancel_bytes).unwrap(),
        cancel
    );
    assert_eq!(cancel.encode_body().unwrap(), cancel_bytes);
    assert_boundaries(&cancel_bytes, CmsgCancelChanneling::decode_body);

    let delayed_bytes = fixture(include_str!("fixtures/spec_030/spell-delayed.hex"));
    let delayed = SmsgSpellDelayed::try_new(Guid::new(0x0100_0000_0000_0000), 0x5566_7788).unwrap();
    assert_eq!(
        SmsgSpellDelayed::decode_body(&delayed_bytes).unwrap(),
        delayed
    );
    assert_eq!(delayed.encoded_body_len().unwrap(), 6);
    assert_eq!(delayed.encode_body().unwrap(), delayed_bytes);
    assert_boundaries(&delayed_bytes, SmsgSpellDelayed::decode_body);

    let click_bytes = fixture(include_str!("fixtures/spec_030/spell-click.hex"));
    let click = CmsgSpellClick::try_new(Guid::new(0x1122_3344_5566_7788)).unwrap();
    assert_eq!(CmsgSpellClick::decode_body(&click_bytes).unwrap(), click);
    assert_eq!(click.encode_body().unwrap(), click_bytes);
    assert_boundaries(&click_bytes, CmsgSpellClick::decode_body);

    let resume_bytes = fixture(include_str!("fixtures/spec_030/resume-cast-bar.hex"));
    let resume = SmsgResumeCastBar::try_new(
        Guid::new(0x0000_0000_0000_AA00),
        Guid::new(0x0100_0000_0000_0000),
        0x1122_3344,
        0x5566_7788,
        0x99AA_BBCC,
    )
    .unwrap();
    assert_eq!(
        SmsgResumeCastBar::decode_body(&resume_bytes).unwrap(),
        resume
    );
    assert_eq!(resume.encode_body().unwrap(), resume_bytes);
    assert_boundaries(&resume_bytes, SmsgResumeCastBar::decode_body);

    let notify_bytes = fixture(include_str!(
        "fixtures/spec_030/notify-dest-loc-spell-cast.hex"
    ));
    let raw_middle = std::array::from_fn(|index| u8::try_from(index + 1).unwrap());
    let notify = SmsgNotifyDestLocSpellCast::try_new(
        Guid::new(0x1122_3344_5566_7788),
        raw_middle,
        0xFE,
        [0xF0, 0xF1, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6],
    )
    .unwrap();
    let decoded = SmsgNotifyDestLocSpellCast::decode_body(&notify_bytes).unwrap();
    assert_eq!(decoded, notify);
    assert_eq!(notify.caster(), Guid::new(0x1122_3344_5566_7788));
    assert_eq!(notify.selector(), 0xFE);
    assert_eq!(notify.raw_middle().first(), Some(&1));
    assert_eq!(notify.raw_middle().last(), Some(&48));
    assert_eq!(
        notify.raw_suffix(),
        &[0xF0, 0xF1, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6]
    );
    assert_eq!(notify.encoded_body_len(), 64);
    assert_eq!(notify.encode_body().unwrap(), notify_bytes);
    assert_boundaries(&notify_bytes, SmsgNotifyDestLocSpellCast::decode_body);
}

#[test]
fn pet_cast_failure_preserves_all_native_remainder_shapes() {
    let bodies = include_str!("fixtures/spec_030/pet-cast-failed-shapes.hex")
        .lines()
        .map(fixture)
        .collect::<Vec<_>>();
    let cases = [
        CastFailureTail::None,
        CastFailureTail::One(0x5566_7788),
        CastFailureTail::Two {
            first: 0x5566_7788,
            second: 0xA1B2_C3D4,
        },
    ];
    assert_eq!(bodies.len(), cases.len());
    for (index, tail) in cases.into_iter().enumerate() {
        let bytes = bodies.get(index).unwrap();
        let expected =
            SmsgPetCastFailed::try_new(0xFE, SpellId::new(0x1122_3344), 0x7F, tail).unwrap();
        let decoded = SmsgPetCastFailed::decode_body(bytes).unwrap();
        assert_eq!(decoded, expected);
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
        assert_eq!(decoded.encode_body().unwrap(), *bytes);
        for end in 0..bytes.len() {
            let prefix = bytes.get(..end).unwrap();
            if end == 6 || end == 10 {
                assert!(SmsgPetCastFailed::decode_body(prefix).is_ok());
            } else {
                assert!(
                    SmsgPetCastFailed::decode_body(prefix).is_err_and(|error| is_truncated(&error))
                );
            }
        }
    }
    let two_tail_bytes = fixture(include_str!("fixtures/spec_030/pet-cast-failed.hex"));
    let two_tail = SmsgPetCastFailed::try_new(
        0xFE,
        SpellId::new(0x1122_3344),
        0x7F,
        CastFailureTail::Two {
            first: 0x5566_7788,
            second: 0xA1B2_C3D4,
        },
    )
    .unwrap();
    assert_eq!(
        SmsgPetCastFailed::decode_body(&two_tail_bytes).unwrap(),
        two_tail
    );
    assert_eq!(two_tail.encode_body().unwrap(), two_tail_bytes);

    let mut partial = fixture("FE 44 33 22 11 7F");
    partial.extend_from_slice(&[0xAA, 0xBB, 0xCC]);
    assert!(SmsgPetCastFailed::decode_body(&partial).is_err_and(|error| is_truncated(&error)));
}

#[test]
fn pet_cast_request_matches_plain_and_movement_literals() {
    let plain_bytes = fixture(include_str!("fixtures/spec_030/pet-cast-request.hex"));
    let plain = CmsgPetCastSpell::try_new(
        Guid::new(0x1122_3344_5566_7788),
        0xFE,
        SpellId::new(0x1122_3344),
        0,
        empty_targets(),
        None,
    )
    .unwrap();
    assert_eq!(CmsgPetCastSpell::decode_body(&plain_bytes).unwrap(), plain);
    assert_eq!(plain.encode_body().unwrap(), plain_bytes);
    assert_boundaries(&plain_bytes, CmsgPetCastSpell::decode_body);

    let movement_bytes = fixture(include_str!(
        "fixtures/spec_030/pet-cast-request-movement.hex"
    ));
    let trajectory = CastTrajectory::new(
        F32Bits::from_bits(0x3F80_0000),
        F32Bits::from_bits(0x4040_0000),
        Some(CastMovementUpdate::new(
            0xB7,
            Guid::new(0xAA00),
            zero_movement_info(),
        )),
    );
    let movement = CmsgPetCastSpell::try_new(
        Guid::new(0x1122_3344_5566_7788),
        0xFE,
        SpellId::new(0x1122_3344),
        0x82,
        empty_targets(),
        Some(trajectory),
    )
    .unwrap();
    assert_eq!(
        CmsgPetCastSpell::decode_body(&movement_bytes).unwrap(),
        movement
    );
    assert_eq!(movement.encoded_body_len().unwrap(), 63);
    assert_eq!(movement.encode_body().unwrap(), movement_bytes);
    assert_boundaries(&movement_bytes, CmsgPetCastSpell::decode_body);
    assert!(matches!(
        CmsgPetCastSpell::try_new(
            Guid::new(0),
            0,
            SpellId::new(0),
            0,
            empty_targets(),
            Some(trajectory),
        ),
        Err(SpellCastError::ConditionalFieldMismatch { .. })
    ));
}

#[test]
fn chain_targets_checks_u32_count_before_allocation() {
    let bytes = fixture(include_str!("fixtures/spec_030/chain-targets.hex"));
    let value = SmsgSpellUpdateChainTargets::try_new(
        Guid::new(0x0102_0304_0506_0708),
        SpellId::new(0x1122_3344),
        vec![
            Guid::new(0x1112_1314_1516_1718),
            Guid::new(0x2122_2324_2526_2728),
        ],
    )
    .unwrap();
    assert_eq!(
        SmsgSpellUpdateChainTargets::decode_body(&bytes).unwrap(),
        value
    );
    assert_eq!(value.encoded_body_len().unwrap(), 32);
    assert_eq!(value.encode_body().unwrap(), bytes);
    assert_boundaries(&bytes, SmsgSpellUpdateChainTargets::decode_body);

    let empty_bytes = fixture(include_str!("fixtures/spec_030/chain-targets-empty.hex"));
    let empty = SmsgSpellUpdateChainTargets::try_new(
        Guid::new(0x0102_0304_0506_0708),
        SpellId::new(0x1122_3344),
        Vec::new(),
    )
    .unwrap();
    assert_eq!(
        SmsgSpellUpdateChainTargets::decode_body(&empty_bytes).unwrap(),
        empty
    );
    assert_eq!(empty.encode_body().unwrap(), empty_bytes);

    let mut impossible = empty_bytes;
    impossible
        .get_mut(12..16)
        .unwrap()
        .copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgSpellUpdateChainTargets::decode_body(&impossible),
        Err(SpellCastError::Read(ReadError::Truncated { .. }))
    ));
}

#[test]
fn projectile_position_bodies_match_both_direction_literals() {
    let position = vector3_value(0x3F80_0000, 0xC000_0000, 0x4040_0000);
    let client_bytes = fixture(include_str!(
        "fixtures/spec_030/projectile-position-client.hex"
    ));
    let client = CmsgUpdateProjectilePosition::try_new(
        Guid::new(0x1122_3344_5566_7788),
        SpellId::new(0x1122_3344),
        0xFE,
        position,
    )
    .unwrap();
    assert_eq!(
        CmsgUpdateProjectilePosition::decode_body(&client_bytes).unwrap(),
        client
    );
    assert_eq!(client.encoded_body_len(), 25);
    assert_eq!(client.encode_body().unwrap(), client_bytes);
    assert_boundaries(&client_bytes, CmsgUpdateProjectilePosition::decode_body);

    let server_bytes = fixture(include_str!(
        "fixtures/spec_030/projectile-position-server.hex"
    ));
    let server =
        SmsgSetProjectilePosition::try_new(Guid::new(0x1122_3344_5566_7788), 0x7E, position)
            .unwrap();
    assert_eq!(
        SmsgSetProjectilePosition::decode_body(&server_bytes).unwrap(),
        server
    );
    assert_eq!(server.encoded_body_len(), 21);
    assert_eq!(server.encode_body().unwrap(), server_bytes);
    assert_boundaries(&server_bytes, SmsgSetProjectilePosition::decode_body);
}

fn missile_trajectory_fields(
    caster: Guid,
    movement_selector: u8,
    movement: Option<CastMovementUpdate>,
) -> CmsgUpdateMissileTrajectoryFields {
    CmsgUpdateMissileTrajectoryFields {
        caster,
        spell_id: SpellId::new(0x1122_3344),
        elevation: F32Bits::from_bits(0x3F80_0000),
        speed: F32Bits::from_bits(0x4000_0000),
        source: vector3_value(0x3F80_0000, 0xC000_0000, 0x4040_0000),
        destination: vector3_value(0x4080_0000, 0x40A0_0000, 0xC0C0_0000),
        movement_selector,
        movement,
    }
}

#[test]
fn cast_and_pet_movement_selector_two_is_valid_and_lossless() {
    let cast_bytes = fixture(include_str!(
        "fixtures/spec_030/cast-spell-movement-selector-2.hex"
    ));
    let cast_trajectory = CastTrajectory::try_new_with_selector(
        F32Bits::from_bits(0x3FC0_0000),
        F32Bits::from_bits(0x4010_0000),
        2,
        Some(CastMovementUpdate::new(
            0x5566_7788,
            Guid::new(0xAABB),
            movement_info_value(),
        )),
    )
    .unwrap();
    let cast = CmsgCastSpell::try_new(
        0xFF,
        SpellId::new(0xAABB_CCDD),
        0x82,
        minimal_targets(),
        Some(cast_trajectory),
    )
    .unwrap();
    let decoded_cast = CmsgCastSpell::decode_body(&cast_bytes).unwrap();
    assert_eq!(decoded_cast, cast);
    assert_eq!(decoded_cast.trajectory().unwrap().movement_selector(), 2);
    assert_eq!(decoded_cast.encoded_body_len().unwrap(), cast_bytes.len());
    assert_eq!(decoded_cast.encode_body().unwrap(), cast_bytes);
    assert_boundaries(&cast_bytes, CmsgCastSpell::decode_body);

    let pet_bytes = fixture(include_str!(
        "fixtures/spec_030/pet-cast-request-movement-selector-2.hex"
    ));
    let pet_trajectory = CastTrajectory::try_new_with_selector(
        F32Bits::from_bits(0x3F80_0000),
        F32Bits::from_bits(0x4040_0000),
        2,
        Some(CastMovementUpdate::new(
            0xB7,
            Guid::new(0xAA00),
            zero_movement_info(),
        )),
    )
    .unwrap();
    let pet = CmsgPetCastSpell::try_new(
        Guid::new(0x1122_3344_5566_7788),
        0xFE,
        SpellId::new(0x1122_3344),
        0x82,
        empty_targets(),
        Some(pet_trajectory),
    )
    .unwrap();
    let decoded_pet = CmsgPetCastSpell::decode_body(&pet_bytes).unwrap();
    assert_eq!(decoded_pet, pet);
    assert_eq!(decoded_pet.trajectory().unwrap().movement_selector(), 2);
    assert_eq!(decoded_pet.encoded_body_len().unwrap(), pet_bytes.len());
    assert_eq!(decoded_pet.encode_body().unwrap(), pet_bytes);
    assert_boundaries(&pet_bytes, CmsgPetCastSpell::decode_body);
    assert!(matches!(
        CastTrajectory::try_new_with_selector(
            F32Bits::from_bits(0),
            F32Bits::from_bits(0),
            2,
            None,
        ),
        Err(SpellCastError::ConditionalFieldMismatch {
            field: "cast movement data",
            selector: 2,
            expected: true,
            present: false,
        })
    ));
}

#[test]
fn missile_trajectory_preserves_raw_vectors_and_conditional_movement() {
    let plain_bytes = fixture(include_str!("fixtures/spec_030/missile-trajectory.hex"));
    let plain = CmsgUpdateMissileTrajectory::try_new(missile_trajectory_fields(
        Guid::new(0x1122_3344_5566_7788),
        0,
        None,
    ))
    .unwrap();
    assert_eq!(
        CmsgUpdateMissileTrajectory::decode_body(&plain_bytes).unwrap(),
        plain
    );
    assert_eq!(plain.spell_id(), SpellId::new(0x1122_3344));
    assert_eq!(plain.encoded_body_len().unwrap(), 45);
    assert_eq!(plain.encode_body().unwrap(), plain_bytes);
    assert_boundaries(&plain_bytes, CmsgUpdateMissileTrajectory::decode_body);

    let movement_bytes = fixture(include_str!(
        "fixtures/spec_030/missile-trajectory-movement.hex"
    ));
    let movement_payload = Some(CastMovementUpdate::new(
        0xB7,
        Guid::new(0xAA00),
        zero_movement_info(),
    ));
    let movement = CmsgUpdateMissileTrajectory::try_new(missile_trajectory_fields(
        Guid::new(0x1122_3344_5566_7788),
        1,
        movement_payload,
    ))
    .unwrap();
    assert_eq!(
        CmsgUpdateMissileTrajectory::decode_body(&movement_bytes).unwrap(),
        movement
    );
    assert_eq!(movement.encoded_body_len().unwrap(), 81);
    assert_eq!(movement.encode_body().unwrap(), movement_bytes);
    assert_boundaries(&movement_bytes, CmsgUpdateMissileTrajectory::decode_body);

    let noncanonical_bytes = fixture(include_str!(
        "fixtures/spec_030/missile-trajectory-noncanonical-move-stop.hex"
    ));
    let noncanonical = CmsgUpdateMissileTrajectory::try_new(missile_trajectory_fields(
        Guid::new(0x1122_3344_5566_7788),
        2,
        movement_payload,
    ))
    .unwrap();
    let decoded = CmsgUpdateMissileTrajectory::decode_body(&noncanonical_bytes).unwrap();
    assert_eq!(decoded, noncanonical);
    assert_eq!(decoded.movement_selector(), 2);
    assert_eq!(decoded.encode_body().unwrap(), noncanonical_bytes);
    assert_boundaries(
        &noncanonical_bytes,
        CmsgUpdateMissileTrajectory::decode_body,
    );

    assert!(matches!(
        CmsgUpdateMissileTrajectory::try_new(missile_trajectory_fields(
            Guid::new(0),
            0,
            movement_payload,
        )),
        Err(SpellCastError::ConditionalFieldMismatch {
            field: "missile trajectory movement",
            ..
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
        if let Ok(value) = CmsgCancelChanneling::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len(), encoded.len());
            prop_assert_eq!(CmsgCancelChanneling::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgSpellDelayed::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellDelayed::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgSpellClick::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len(), encoded.len());
            prop_assert_eq!(CmsgSpellClick::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgPetCastFailed::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgPetCastFailed::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgResumeCastBar::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgResumeCastBar::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgNotifyDestLocSpellCast::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len(), encoded.len());
            prop_assert_eq!(SmsgNotifyDestLocSpellCast::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgPetCastSpell::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgPetCastSpell::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgSpellUpdateChainTargets::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellUpdateChainTargets::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgUpdateMissileTrajectory::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CmsgUpdateMissileTrajectory::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = CmsgUpdateProjectilePosition::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len(), encoded.len());
            prop_assert_eq!(CmsgUpdateProjectilePosition::decode_body(&encoded).unwrap(), value);
        }
        if let Ok(value) = SmsgSetProjectilePosition::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len(), encoded.len());
            prop_assert_eq!(SmsgSetProjectilePosition::decode_body(&encoded).unwrap(), value);
        }
    }
}
