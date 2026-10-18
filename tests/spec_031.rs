//! SPEC-031 public spell-state body codec regressions.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{Guid, PrimitiveError};
use wrath_protocol::world::messages::spell_cast::SpellId;
use wrath_protocol::world::messages::spell_state::{
    AreaId, AuraDuration, AuraUpdate, AuraUpdateFields, AuraUpdateFlags, CmsgCancelAura,
    CmsgCancelAutoRepeatSpell, CmsgCancelGrowthAura, CmsgCancelTempEnchantment, CmsgFarSight,
    CmsgGetMirrorimageData, CmsgSummonResponse, CmsgTotemDestroyed, FarSightOperation,
    MirrorTimerType, MirrorimageCustomization, MirrorimageDataFields, PowerType, ResyncRune,
    SmsgAddRunePower, SmsgAuraUpdate, SmsgAuraUpdateAll, SmsgBreakTarget, SmsgCancelAutoRepeat,
    SmsgClearCooldown, SmsgClearFarSightImmediate, SmsgClearTarget, SmsgConvertRune,
    SmsgCooldownEvent, SmsgFeignDeathResisted, SmsgFishEscaped, SmsgFishNotHooked,
    SmsgHealthUpdate, SmsgMirrorimageData, SmsgModifyCooldown, SmsgPauseMirrorTimer,
    SmsgPlaySpellImpact, SmsgPlaySpellVisual, SmsgPlayerSkinned, SmsgPowerUpdate, SmsgResyncRunes,
    SmsgSetFlatSpellModifier, SmsgSetPctSpellModifier, SmsgSpellBreakLog, SmsgSpellCooldown,
    SmsgStartMirrorTimer, SmsgStopMirrorTimer, SmsgSummonRequest, SmsgTotemCreated,
    SmsgUpdateComboPoints, SpellBreakLogEntry, SpellCooldownEntry, SpellStateError,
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

fn body_fixture(name: &str) -> Vec<u8> {
    let body = include_str!("fixtures/spec_031/messages.hex")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .find_map(|line| {
            let (fixture_name, bytes) = line.split_once('|')?;
            (fixture_name == name).then_some(bytes)
        });
    assert!(body.is_some(), "named SPEC-031 body fixture exists: {name}");
    fixture(body.unwrap_or_default())
}

macro_rules! assert_body_fixture_inner {
    ($type:ty, $name:literal, $expected:expr, $decoded:ident, $length:expr) => {{
        let bytes = body_fixture($name);
        let $decoded = <$type>::decode_body(&bytes).unwrap();
        assert_eq!($decoded, $expected, "fixture {} decode", $name);
        assert_eq!($length, bytes.len(), "fixture {} length", $name);
        assert_eq!(
            $decoded.encode_body().unwrap(),
            bytes,
            "fixture {} encode",
            $name
        );
        for end in 0..bytes.len() {
            let prefix = bytes.get(..end).unwrap();
            assert!(
                <$type>::decode_body(prefix).is_err_and(|error| is_truncated(&error)),
                "fixture {} prefix {}",
                $name,
                end
            );
        }
        let mut trailing = bytes.clone();
        trailing.push(0xEE);
        assert!(
            matches!(
                <$type>::decode_body(&trailing),
                Err(SpellStateError::Read(ReadError::TrailingBytes { .. }))
            ),
            "fixture {} trailing byte",
            $name
        );
    }};
}

macro_rules! assert_body_fixture {
    ($type:ty, $name:literal, $expected:expr, $decoded:ident . encoded_body_len()) => {
        assert_body_fixture_inner!(
            $type,
            $name,
            $expected,
            $decoded,
            $decoded.encoded_body_len().unwrap()
        );
    };
    ($type:ty, $name:literal, $expected:expr, $decoded:ident . encoded_body_len() . unwrap()) => {
        assert_body_fixture_inner!(
            $type,
            $name,
            $expected,
            $decoded,
            $decoded.encoded_body_len().unwrap()
        );
    };
}

fn is_truncated(error: &SpellStateError) -> bool {
    matches!(
        error,
        SpellStateError::Read(ReadError::Truncated { .. })
            | SpellStateError::Primitive(PrimitiveError::Read(ReadError::Truncated { .. }))
    )
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture cut points and record boundaries are checked against exact literals"
)]
fn assert_cooldown_prefixes(bytes: &[u8]) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        let remaining_after_header = end.saturating_sub(9);
        let is_record_boundary = end >= 9 && remaining_after_header % 8 == 0;
        if is_record_boundary {
            let decoded = SmsgSpellCooldown::decode_body(prefix).unwrap();
            assert_eq!(decoded.encoded_body_len().unwrap(), end);
        } else {
            assert!(
                SmsgSpellCooldown::decode_body(prefix).is_err_and(|error| is_truncated(&error)),
                "prefix {end}"
            );
        }
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "aura fixture boundaries are frozen from the independent record table"
)]
fn assert_aura_prefixes(bytes: &[u8], valid_ends: &[usize]) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        if valid_ends.contains(&end) {
            let decoded = SmsgAuraUpdateAll::decode_body(prefix).unwrap();
            assert_eq!(decoded.encoded_body_len().unwrap(), end);
        } else {
            assert!(
                SmsgAuraUpdateAll::decode_body(prefix).is_err_and(|error| is_truncated(&error)),
                "prefix {end}"
            );
        }
    }
}

#[test]
fn selected_spell_state_opcodes_keep_wire_values() {
    assert_eq!(SmsgSpellCooldown::OPCODE, 0x0134);
    assert_eq!(SmsgClearTarget::OPCODE, 0x03BF);
    assert_eq!(SmsgAuraUpdateAll::OPCODE, 0x0495);
}

#[test]
fn cooldown_empty_and_multiple_entries_match_independent_literals() {
    let empty_bytes = fixture(include_str!("fixtures/spec_031/spell-cooldown-empty.hex"));
    let empty =
        SmsgSpellCooldown::try_new(Guid::new(0x8877_6655_4433_2211), 0xA5, Vec::new()).unwrap();
    let decoded_empty = SmsgSpellCooldown::decode_body(&empty_bytes).unwrap();
    assert_eq!(decoded_empty, empty);
    assert_eq!(decoded_empty.flags(), 0xA5);
    assert_eq!(decoded_empty.cooldowns(), []);
    assert_eq!(decoded_empty.encoded_body_len().unwrap(), 9);
    assert_eq!(decoded_empty.encode_body().unwrap(), empty_bytes);
    assert_cooldown_prefixes(&empty_bytes);

    let bytes = fixture(include_str!("fixtures/spec_031/spell-cooldown-two.hex"));
    let expected = SmsgSpellCooldown::try_new(
        Guid::new(0x0102_0304_0506_0708),
        0xFD,
        vec![
            SpellCooldownEntry::new(0x1122_3344, 0x5566_7788),
            SpellCooldownEntry::new(0x99AA_BBCC, 0xDDEE_FF00),
        ],
    )
    .unwrap();
    let decoded = SmsgSpellCooldown::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.cooldowns()[0].spell_id(), 0x1122_3344);
    assert_eq!(decoded.cooldowns()[1].cooldown_ms(), 0xDDEE_FF00);
    assert_eq!(decoded.encoded_body_len().unwrap(), 25);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_cooldown_prefixes(&bytes);
}

#[test]
fn cooldown_remainder_must_be_whole_entry_and_lists_have_no_count_cap() {
    let mut partial = fixture(include_str!("fixtures/spec_031/spell-cooldown-two.hex"));
    partial.pop();
    assert!(matches!(
        SmsgSpellCooldown::decode_body(&partial),
        Err(SpellStateError::Read(ReadError::Truncated {
            offset: 17,
            needed: 8,
            remaining: 7
        }))
    ));

    let entries = vec![SpellCooldownEntry::new(u32::MAX, 0x8000_0001); 256];
    let value = SmsgSpellCooldown::try_new(Guid::new(u64::MAX), 0xFF, entries).unwrap();
    let bytes = value.encode_body().unwrap();
    assert_eq!(value.encoded_body_len().unwrap(), 9 + 256 * 8);
    assert_eq!(SmsgSpellCooldown::decode_body(&bytes).unwrap(), value);
}

#[test]
fn aura_update_mixed_records_match_native_removal_and_flag_contract() {
    let bytes = fixture(include_str!("fixtures/spec_031/aura-update-all-mixed.hex"));
    let no_caster = AuraUpdateFields::try_new(
        0x1122_3344,
        AuraUpdateFlags::from_bits(0x88),
        0xFF,
        0,
        None,
        None,
    )
    .unwrap();
    let caster_with_duration = AuraUpdateFields::try_new(
        0xAABB_CCDD,
        AuraUpdateFlags::from_bits(0xA0),
        0x7F,
        0xFE,
        Some(Guid::new(0x0100_0000_0000_0000)),
        Some(AuraDuration::new(0x8000_0001, 0xFEDC_BA98)),
    )
    .unwrap();
    let zero_caster = AuraUpdateFields::try_new(
        0x0102_0304,
        AuraUpdateFlags::from_bits(0),
        0,
        7,
        Some(Guid::new(0)),
        None,
    )
    .unwrap();
    let expected = SmsgAuraUpdateAll::try_new(
        Guid::new(0x0100_0000_0000_0000),
        vec![
            AuraUpdate::removed(0xFE),
            AuraUpdate::active(2, no_caster),
            AuraUpdate::active(7, caster_with_duration),
            AuraUpdate::active(0xFF, zero_caster),
        ],
    )
    .unwrap();
    let decoded = SmsgAuraUpdateAll::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.updates().len(), 4);
    assert_eq!(decoded.updates()[0].spell_id(), None);
    assert_eq!(decoded.updates()[1].fields().unwrap().flags().bits(), 0x88);
    assert_eq!(
        decoded.updates()[2].fields().unwrap().caster(),
        Some(Guid::new(0x0100_0000_0000_0000))
    );
    assert_eq!(decoded.encoded_body_len().unwrap(), 42);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_aura_prefixes(&bytes, &[2, 7, 15, 33]);
}

#[test]
fn aura_update_constructors_enforce_removal_and_conditional_invariants() {
    assert!(matches!(
        AuraUpdateFields::try_new(0, AuraUpdateFlags::from_bits(0x08), 1, 1, None, None),
        Err(SpellStateError::ZeroActiveAuraSpell)
    ));
    assert!(matches!(
        AuraUpdateFields::try_new(1, AuraUpdateFlags::from_bits(0), 1, 1, None, None),
        Err(SpellStateError::ConditionalFieldMismatch {
            field: "caster",
            expected: true,
            present: false,
            ..
        })
    ));
    assert!(matches!(
        AuraUpdateFields::try_new(1, AuraUpdateFlags::from_bits(0x20), 1, 1, None, None),
        Err(SpellStateError::ConditionalFieldMismatch {
            field: "caster",
            ..
        })
    ));
    assert!(matches!(
        AuraUpdateFields::try_new(
            1,
            AuraUpdateFlags::from_bits(0x08),
            1,
            1,
            None,
            Some(AuraDuration::new(0, 0))
        ),
        Err(SpellStateError::ConditionalFieldMismatch {
            field: "duration",
            ..
        })
    ));
}

#[test]
fn aura_snapshot_accepts_zero_records_and_unprefixed_long_lists() {
    let empty_bytes = fixture("00");
    let empty = SmsgAuraUpdateAll::try_new(Guid::new(0), Vec::new()).unwrap();
    let decoded_empty = SmsgAuraUpdateAll::decode_body(&empty_bytes).unwrap();
    assert_eq!(decoded_empty, empty);
    assert_eq!(decoded_empty.encode_body().unwrap(), empty_bytes);

    let value =
        SmsgAuraUpdateAll::try_new(Guid::new(0), vec![AuraUpdate::removed(0xFE); 256]).unwrap();
    let bytes = value.encode_body().unwrap();
    assert_eq!(value.encoded_body_len().unwrap(), 1 + 5 * 256);
    assert_eq!(SmsgAuraUpdateAll::decode_body(&bytes).unwrap(), value);
}

#[test]
fn clear_target_uses_exact_full_guid_body() {
    let bytes = fixture(include_str!("fixtures/spec_031/clear-target.hex"));
    let expected = SmsgClearTarget::try_new(Guid::new(0x8877_6655_4433_2211)).unwrap();
    let decoded = SmsgClearTarget::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.target().value(), 0x8877_6655_4433_2211);
    assert_eq!(decoded.encoded_body_len().unwrap(), 8);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(is_truncated(
            &SmsgClearTarget::decode_body(&bytes[..end]).unwrap_err()
        ));
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(matches!(
        SmsgClearTarget::decode_body(&trailing),
        Err(SpellStateError::Read(ReadError::TrailingBytes {
            offset: 8,
            remaining: 1
        }))
    ));
}

#[test]
fn client_spell_state_messages_match_independent_body_literals() {
    let guid = Guid::new(0x0102_0304_0506_0708);
    assert_body_fixture!(
        CmsgCancelAura,
        "S031-0136-CS-BASE-READ",
        CmsgCancelAura::try_new(SpellId::new(0xA1B2_C3D4)).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        CmsgCancelAutoRepeatSpell,
        "S031-026D-CS-EMPTY-READ",
        CmsgCancelAutoRepeatSpell::new(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        CmsgCancelGrowthAura,
        "S031-029B-CS-EMPTY-READ",
        CmsgCancelGrowthAura::new(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        CmsgCancelTempEnchantment,
        "S031-0379-CS-BASE-READ",
        CmsgCancelTempEnchantment::try_new(0xF123_4567).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        CmsgFarSight,
        "S031-027A-CS-REMOVE-READ",
        CmsgFarSight::try_new(FarSightOperation::new(0)).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        CmsgFarSight,
        "S031-027A-CS-ADD-READ",
        CmsgFarSight::try_new(FarSightOperation::new(1)).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        CmsgFarSight,
        "S031-027A-CS-UNKNOWN-READ",
        CmsgFarSight::try_new(FarSightOperation::new(0xFF)).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        CmsgGetMirrorimageData,
        "S031-0401-CS-BASE-READ",
        CmsgGetMirrorimageData::try_new(guid).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        CmsgSummonResponse,
        "S031-02AC-CS-BASE-READ",
        CmsgSummonResponse::try_new(guid, 0x7F).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        CmsgTotemDestroyed,
        "S031-0414-CS-BASE-READ",
        CmsgTotemDestroyed::try_new(0xFF).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
}

#[test]
fn clear_far_sight_immediate_empty_body_and_suffix_policy_regression() {
    let empty = body_fixture("S031-020D-SC-EMPTY-READ");
    let trailing = body_fixture("S031-020D-SC-EMPTY-TRAIL");
    let expected = SmsgClearFarSightImmediate::new();

    assert_eq!(empty, Vec::<u8>::new());
    assert_eq!(expected.encoded_body_len().unwrap(), 0);
    assert_eq!(expected.encode_body().unwrap(), empty);
    assert_eq!(
        SmsgClearFarSightImmediate::decode_body(&empty).unwrap(),
        expected
    );
    assert!(matches!(
        SmsgClearFarSightImmediate::decode_body(&trailing),
        Err(SpellStateError::Read(ReadError::TrailingBytes {
            offset: 0,
            remaining: 1
        }))
    ));
}

#[test]
fn cooldown_fishing_and_mirror_timer_literals_match() {
    let guid = Guid::new(0x0102_0304_0506_0708);
    assert_body_fixture!(
        SmsgCooldownEvent,
        "S031-0135-SC-BASE-READ",
        SmsgCooldownEvent::try_new(SpellId::new(0x1122_3344), guid).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgBreakTarget,
        "S031-0152-SC-BASE-READ",
        SmsgBreakTarget::try_new(Guid::new(0x1122)).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgFishNotHooked,
        "S031-01C8-SC-EMPTY-READ",
        SmsgFishNotHooked::new(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgFishEscaped,
        "S031-01C9-SC-EMPTY-READ",
        SmsgFishEscaped::new(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgClearFarSightImmediate,
        "S031-020D-SC-EMPTY-READ",
        SmsgClearFarSightImmediate::new(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgStartMirrorTimer,
        "S031-01D9-SC-BASE-READ",
        SmsgStartMirrorTimer::try_new(
            MirrorTimerType::new(0x1122_3344),
            0x5566_7788,
            0x99AA_BBCC,
            -2,
            0x7F,
            SpellId::new(0xDDEE_FF00),
        )
        .unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgPauseMirrorTimer,
        "S031-01DA-SC-BASE-READ",
        SmsgPauseMirrorTimer::try_new(MirrorTimerType::new(0x1122_3344), 0x7F).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgStopMirrorTimer,
        "S031-01DB-SC-BASE-READ",
        SmsgStopMirrorTimer::try_new(MirrorTimerType::new(0x1122_3344)).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgClearCooldown,
        "S031-01DE-SC-BASE-READ",
        SmsgClearCooldown::try_new(SpellId::new(0x1122_3344), guid).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
}

#[test]
fn spell_visual_modifier_and_summon_literals_match() {
    let guid = Guid::new(0x0102_0304_0506_0708);
    assert_body_fixture!(
        SmsgPlaySpellVisual,
        "S031-01F3-SC-BASE-READ",
        SmsgPlaySpellVisual::try_new(guid, 0xA1B2_C3D4).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgPlaySpellImpact,
        "S031-01F7-SC-BASE-READ",
        SmsgPlaySpellImpact::try_new(guid, 0x1234_5678).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgSetFlatSpellModifier,
        "S031-0266-SC-BASE-READ",
        SmsgSetFlatSpellModifier::try_new(0x80, 0xFF, 0x0403_0201).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgSetPctSpellModifier,
        "S031-0267-SC-BASE-READ",
        SmsgSetPctSpellModifier::try_new(0xFE, 0x7F, 0x8877_6655).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgCancelAutoRepeat,
        "S031-029C-SC-BASE-READ",
        SmsgCancelAutoRepeat::try_new(Guid::new(0x1122)).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgSummonRequest,
        "S031-02AB-SC-BASE-READ",
        SmsgSummonRequest::try_new(guid, AreaId::new(0x1122_3344), 0xAABB_CCDD).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgFeignDeathResisted,
        "S031-02B4-SC-EMPTY-READ",
        SmsgFeignDeathResisted::new(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgPlayerSkinned,
        "S031-02BC-SC-BASE-READ",
        SmsgPlayerSkinned::try_new(0xFF).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgUpdateComboPoints,
        "S031-039D-SC-BASE-READ",
        SmsgUpdateComboPoints::try_new(Guid::new(0x1122), 0xFE).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
}

#[test]
fn mirrorimage_rune_and_spell_break_literals_match() {
    let guid = Guid::new(0x0102_0304_0506_0708);
    assert_body_fixture!(
        SmsgMirrorimageData,
        "S031-0402-SC-BASE-READ",
        SmsgMirrorimageData::try_new(
            guid,
            MirrorimageDataFields::new(
                0x1122_3344,
                0x80,
                0xFE,
                0xFD,
                MirrorimageCustomization::new(0x81, 0x82, 0x83, 0x84, 0x85),
                0xA1B2_C3D4,
                [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            ),
        )
        .unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgTotemCreated,
        "S031-0413-SC-BASE-READ",
        SmsgTotemCreated::try_new(0xFE, guid, 0x1122_3344, SpellId::new(0xAABB_CCDD)).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgHealthUpdate,
        "S031-047F-SC-BASE-READ",
        SmsgHealthUpdate::try_new(Guid::new(0x1122), 0x89AB_CDEF).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgPowerUpdate,
        "S031-0480-SC-BASE-READ",
        SmsgPowerUpdate::try_new(Guid::new(0x1122), PowerType::new(0xFE), 0x89AB_CDEF).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgConvertRune,
        "S031-0486-SC-BASE-READ",
        SmsgConvertRune::try_new(0xFF, 0xFE).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgAddRunePower,
        "S031-0488-SC-BASE-READ",
        SmsgAddRunePower::try_new(0x8000_0021).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgModifyCooldown,
        "S031-0491-SC-BASE-READ",
        SmsgModifyCooldown::try_new(SpellId::new(0x1122_3344), guid, -123_456).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgSpellBreakLog,
        "S031-014F-SC-BASE-READ",
        SmsgSpellBreakLog::try_new(
            Guid::new(0x1122),
            Guid::new(0x0033_4455),
            0x6677_8899,
            0xAA,
            vec![
                SpellBreakLogEntry::new(0x0102_0304, 0x5A),
                SpellBreakLogEntry::new(0xA1B2_C3D4, 0xE7),
            ],
        )
        .unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    assert_body_fixture!(
        SmsgResyncRunes,
        "S031-0487-SC-BASE-READ",
        SmsgResyncRunes::try_new(vec![
            ResyncRune::new(0x11, 0x22),
            ResyncRune::new(0x33, 0x44),
            ResyncRune::new(0x55, 0x66),
        ])
        .unwrap(),
        decoded.encoded_body_len().unwrap()
    );
}

#[test]
fn single_aura_update_literals_cover_removal_and_conditional_active_fields() {
    assert_body_fixture!(
        SmsgAuraUpdate,
        "S031-0496-SC-REMOVED-READ",
        SmsgAuraUpdate::try_new(Guid::new(0x1122), AuraUpdate::removed(0xFE)).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
    let active_fields = AuraUpdateFields::try_new(
        0x0102_0304,
        AuraUpdateFlags::from_bits(0x28),
        0xFE,
        0xFD,
        None,
        Some(AuraDuration::new(0x1122_3344, 0x5566_7788)),
    )
    .unwrap();
    assert_body_fixture!(
        SmsgAuraUpdate,
        "S031-0496-SC-ACTIVE-READ",
        SmsgAuraUpdate::try_new(Guid::new(0x1122), AuraUpdate::active(7, active_fields)).unwrap(),
        decoded.encoded_body_len().unwrap()
    );
}

#[test]
fn declared_record_counts_are_checked_before_allocation() {
    assert!(matches!(
        SmsgResyncRunes::decode_body(&fixture("ff ff ff ff")),
        Err(SpellStateError::Read(ReadError::Truncated { .. }))
    ));
    assert!(matches!(
        SmsgSpellBreakLog::decode_body(&fixture("00 00 00 00 00 00 00 00 00 ff ff ff ff")),
        Err(SpellStateError::Read(ReadError::Truncated { .. }))
    ));
}

#[test]
fn spec_031_message_opcodes_match_catalog_rows() {
    assert_eq!(CmsgCancelAura::OPCODE, 0x0136);
    assert_eq!(CmsgCancelAutoRepeatSpell::OPCODE, 0x026D);
    assert_eq!(CmsgCancelGrowthAura::OPCODE, 0x029B);
    assert_eq!(CmsgCancelTempEnchantment::OPCODE, 0x0379);
    assert_eq!(CmsgFarSight::OPCODE, 0x027A);
    assert_eq!(CmsgGetMirrorimageData::OPCODE, 0x0401);
    assert_eq!(CmsgSummonResponse::OPCODE, 0x02AC);
    assert_eq!(CmsgTotemDestroyed::OPCODE, 0x0414);
    assert_eq!(SmsgCooldownEvent::OPCODE, 0x0135);
    assert_eq!(SmsgBreakTarget::OPCODE, 0x0152);
    assert_eq!(SmsgFishNotHooked::OPCODE, 0x01C8);
    assert_eq!(SmsgFishEscaped::OPCODE, 0x01C9);
    assert_eq!(SmsgClearFarSightImmediate::OPCODE, 0x020D);
    assert_eq!(SmsgStartMirrorTimer::OPCODE, 0x01D9);
    assert_eq!(SmsgPauseMirrorTimer::OPCODE, 0x01DA);
    assert_eq!(SmsgStopMirrorTimer::OPCODE, 0x01DB);
    assert_eq!(SmsgClearCooldown::OPCODE, 0x01DE);
    assert_eq!(SmsgPlaySpellVisual::OPCODE, 0x01F3);
    assert_eq!(SmsgPlaySpellImpact::OPCODE, 0x01F7);
    assert_eq!(SmsgSetFlatSpellModifier::OPCODE, 0x0266);
    assert_eq!(SmsgSetPctSpellModifier::OPCODE, 0x0267);
    assert_eq!(SmsgCancelAutoRepeat::OPCODE, 0x029C);
    assert_eq!(SmsgSummonRequest::OPCODE, 0x02AB);
    assert_eq!(SmsgFeignDeathResisted::OPCODE, 0x02B4);
    assert_eq!(SmsgPlayerSkinned::OPCODE, 0x02BC);
    assert_eq!(SmsgUpdateComboPoints::OPCODE, 0x039D);
    assert_eq!(SmsgMirrorimageData::OPCODE, 0x0402);
    assert_eq!(SmsgTotemCreated::OPCODE, 0x0413);
    assert_eq!(SmsgHealthUpdate::OPCODE, 0x047F);
    assert_eq!(SmsgPowerUpdate::OPCODE, 0x0480);
    assert_eq!(SmsgConvertRune::OPCODE, 0x0486);
    assert_eq!(SmsgResyncRunes::OPCODE, 0x0487);
    assert_eq!(SmsgAddRunePower::OPCODE, 0x0488);
    assert_eq!(SmsgModifyCooldown::OPCODE, 0x0491);
    assert_eq!(SmsgAuraUpdate::OPCODE, 0x0496);
    assert_eq!(SmsgSpellBreakLog::OPCODE, 0x014F);
}

macro_rules! check_arbitrary_body {
    ($type:ty, $bytes:ident) => {{
        if let Ok(value) = <$type>::decode_body(&$bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(<$type>::decode_body(&encoded).unwrap(), value);
        }
    }};
}

proptest! {
    #[test]
    fn arbitrary_spell_state_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..1024)) {
        check_arbitrary_body!(CmsgCancelAura, bytes);
        check_arbitrary_body!(CmsgCancelAutoRepeatSpell, bytes);
        check_arbitrary_body!(CmsgCancelGrowthAura, bytes);
        check_arbitrary_body!(CmsgCancelTempEnchantment, bytes);
        check_arbitrary_body!(CmsgFarSight, bytes);
        check_arbitrary_body!(CmsgGetMirrorimageData, bytes);
        check_arbitrary_body!(CmsgSummonResponse, bytes);
        check_arbitrary_body!(CmsgTotemDestroyed, bytes);
        check_arbitrary_body!(SmsgSpellCooldown, bytes);
        check_arbitrary_body!(SmsgCooldownEvent, bytes);
        check_arbitrary_body!(SmsgBreakTarget, bytes);
        check_arbitrary_body!(SmsgFishNotHooked, bytes);
        check_arbitrary_body!(SmsgFishEscaped, bytes);
        check_arbitrary_body!(SmsgClearFarSightImmediate, bytes);
        check_arbitrary_body!(SmsgStartMirrorTimer, bytes);
        check_arbitrary_body!(SmsgPauseMirrorTimer, bytes);
        check_arbitrary_body!(SmsgStopMirrorTimer, bytes);
        check_arbitrary_body!(SmsgClearCooldown, bytes);
        check_arbitrary_body!(SmsgPlaySpellVisual, bytes);
        check_arbitrary_body!(SmsgPlaySpellImpact, bytes);
        check_arbitrary_body!(SmsgSetFlatSpellModifier, bytes);
        check_arbitrary_body!(SmsgSetPctSpellModifier, bytes);
        check_arbitrary_body!(SmsgCancelAutoRepeat, bytes);
        check_arbitrary_body!(SmsgSummonRequest, bytes);
        check_arbitrary_body!(SmsgFeignDeathResisted, bytes);
        check_arbitrary_body!(SmsgPlayerSkinned, bytes);
        check_arbitrary_body!(SmsgUpdateComboPoints, bytes);
        check_arbitrary_body!(SmsgMirrorimageData, bytes);
        check_arbitrary_body!(SmsgTotemCreated, bytes);
        check_arbitrary_body!(SmsgHealthUpdate, bytes);
        check_arbitrary_body!(SmsgPowerUpdate, bytes);
        check_arbitrary_body!(SmsgConvertRune, bytes);
        check_arbitrary_body!(SmsgResyncRunes, bytes);
        check_arbitrary_body!(SmsgAddRunePower, bytes);
        check_arbitrary_body!(SmsgModifyCooldown, bytes);
        check_arbitrary_body!(SmsgAuraUpdateAll, bytes);
        check_arbitrary_body!(SmsgAuraUpdate, bytes);
        check_arbitrary_body!(SmsgSpellBreakLog, bytes);
        check_arbitrary_body!(SmsgClearTarget, bytes);
    }
}
