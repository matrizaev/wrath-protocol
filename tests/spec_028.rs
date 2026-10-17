//! Public codec tests and independent byte fixtures for SPEC-028.

use proptest::prelude::*;
use wrath_protocol::types::{F32Bits, Guid, WireCString};
use wrath_protocol::world::messages::combat_control::{
    AiReaction, AttackerStateFields, CmsgAttackStop, CmsgAttackSwing, CmsgDuelAccepted,
    CmsgDuelCancelled, CombatControlError, DuelWinnerReason, HitInfoFlags, SmsgAiReaction,
    SmsgAttackStart, SmsgAttackStop, SmsgAttackSwingBadFacing, SmsgAttackSwingCantAttack,
    SmsgAttackSwingDeadTarget, SmsgAttackSwingNotInRange, SmsgAttackerStateUpdate,
    SmsgCancelCombat, SmsgDuelComplete, SmsgDuelCountdown, SmsgDuelInBounds, SmsgDuelOutOfBounds,
    SmsgDuelRequested, SmsgDuelWinner, SmsgDurabilityDamageDeath, SmsgEnvironmentalDamageLog,
    SmsgProcResist, SmsgResetRangedCombatTimer, SmsgZoneUnderAttack, SubDamage, UnknownHitInfoTail,
    VictimState,
};

#[expect(clippy::unwrap_used, reason = "checked-in fixture bytes are valid hex")]
fn bytes(fixture: &str) -> Vec<u8> {
    fixture
        .split_ascii_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "reviewed fixtures must decode and re-encode"
)]
fn check<T>(
    fixture: &str,
    decode: fn(&[u8]) -> Result<T, CombatControlError>,
    encode: fn(&T) -> Result<Vec<u8>, CombatControlError>,
) where
    T: std::fmt::Debug + PartialEq,
{
    let expected = bytes(fixture);
    let message = decode(&expected).unwrap();
    assert_eq!(encode(&message).unwrap(), expected);
}

#[expect(
    clippy::unwrap_used,
    reason = "independently constructed fixture values must encode successfully"
)]
fn check_independent_write<T>(
    fixture: &str,
    message: &T,
    encode: fn(&T) -> Result<Vec<u8>, CombatControlError>,
    encoded_body_len: fn(&T) -> Result<usize, CombatControlError>,
) {
    let expected = bytes(fixture);
    assert_eq!(encode(message).unwrap(), expected);
    assert_eq!(encoded_body_len(message).unwrap(), expected.len());
}

#[expect(
    clippy::indexing_slicing,
    reason = "end iterates only within fixture length"
)]
fn every_strict_prefix_fails<T>(fixture: &str, decode: fn(&[u8]) -> Result<T, CombatControlError>) {
    let expected = bytes(fixture);
    for end in 0..expected.len() {
        assert!(decode(&expected[..end]).is_err(), "prefix length {end}");
    }
}

fn appended_byte_fails<T>(fixture: &str, decode: fn(&[u8]) -> Result<T, CombatControlError>) {
    let mut input = bytes(fixture);
    input.push(0xA5);
    assert!(decode(&input).is_err());
}

#[expect(
    clippy::unwrap_used,
    reason = "a successful complete decode must produce a re-decodable canonical body"
)]
fn check_arbitrary_body<T>(
    input: &[u8],
    decode: fn(&[u8]) -> Result<T, CombatControlError>,
    encode: fn(&T) -> Result<Vec<u8>, CombatControlError>,
) where
    T: std::fmt::Debug + PartialEq,
{
    if let Ok(message) = decode(input) {
        let encoded = encode(&message).unwrap();
        assert_eq!(decode(&encoded).unwrap(), message);
    }
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one table exercises every independent SPEC-028 body fixture"
)]
fn independent_literals_cover_every_spec_028_body_and_native_branches() {
    check(
        include_str!("fixtures/spec_028/ai_reaction.hex"),
        SmsgAiReaction::decode_body,
        SmsgAiReaction::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/attack_swing.hex"),
        CmsgAttackSwing::decode_body,
        CmsgAttackSwing::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/attack_stop_request.hex"),
        CmsgAttackStop::decode_body,
        CmsgAttackStop::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/attack_start.hex"),
        SmsgAttackStart::decode_body,
        SmsgAttackStart::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/attack_stop.hex"),
        SmsgAttackStop::decode_body,
        SmsgAttackStop::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/attack_notinrange.hex"),
        SmsgAttackSwingNotInRange::decode_body,
        SmsgAttackSwingNotInRange::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/attack_badfacing.hex"),
        SmsgAttackSwingBadFacing::decode_body,
        SmsgAttackSwingBadFacing::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/attack_deadtarget.hex"),
        SmsgAttackSwingDeadTarget::decode_body,
        SmsgAttackSwingDeadTarget::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/attack_cantattack.hex"),
        SmsgAttackSwingCantAttack::decode_body,
        SmsgAttackSwingCantAttack::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/attacker_state_base.hex"),
        SmsgAttackerStateUpdate::decode_body,
        SmsgAttackerStateUpdate::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/attacker_state_absorb_resist.hex"),
        SmsgAttackerStateUpdate::decode_body,
        SmsgAttackerStateUpdate::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/attacker_state_block_rage.hex"),
        SmsgAttackerStateUpdate::decode_body,
        SmsgAttackerStateUpdate::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/attacker_state_unknown_tail.hex"),
        SmsgAttackerStateUpdate::decode_body,
        SmsgAttackerStateUpdate::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/cancel_combat.hex"),
        SmsgCancelCombat::decode_body,
        SmsgCancelCombat::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/duel_requested.hex"),
        SmsgDuelRequested::decode_body,
        SmsgDuelRequested::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/duel_outofbounds.hex"),
        SmsgDuelOutOfBounds::decode_body,
        SmsgDuelOutOfBounds::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/duel_inbounds.hex"),
        SmsgDuelInBounds::decode_body,
        SmsgDuelInBounds::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/duel_complete.hex"),
        SmsgDuelComplete::decode_body,
        SmsgDuelComplete::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/duel_winner.hex"),
        SmsgDuelWinner::decode_body,
        SmsgDuelWinner::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/duel_accepted.hex"),
        CmsgDuelAccepted::decode_body,
        CmsgDuelAccepted::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/duel_cancelled.hex"),
        CmsgDuelCancelled::decode_body,
        CmsgDuelCancelled::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/environmental_damage.hex"),
        SmsgEnvironmentalDamageLog::decode_body,
        SmsgEnvironmentalDamageLog::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/zone_under_attack.hex"),
        SmsgZoneUnderAttack::decode_body,
        SmsgZoneUnderAttack::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/proc_resist.hex"),
        SmsgProcResist::decode_body,
        SmsgProcResist::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/reset_ranged_timer.hex"),
        SmsgResetRangedCombatTimer::decode_body,
        SmsgResetRangedCombatTimer::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/duel_countdown.hex"),
        SmsgDuelCountdown::decode_body,
        SmsgDuelCountdown::encode_body,
    );
    check(
        include_str!("fixtures/spec_028/durability_damage_death.hex"),
        SmsgDurabilityDamageDeath::decode_body,
        SmsgDurabilityDamageDeath::encode_body,
    );
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "construct values independently and compare every SPEC-028 valid literal"
)]
fn independently_constructed_values_encode_every_valid_literal() {
    check_independent_write(
        include_str!("fixtures/spec_028/ai_reaction.hex"),
        &SmsgAiReaction::new(
            Guid::new(0x1122_3344_5566_7788),
            AiReaction::new(0xA1B2_C3D4),
        ),
        SmsgAiReaction::encode_body,
        SmsgAiReaction::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/attack_swing.hex"),
        &CmsgAttackSwing::new(Guid::new(0x0102_0304_0506_0708)),
        CmsgAttackSwing::encode_body,
        CmsgAttackSwing::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/attack_stop_request.hex"),
        &CmsgAttackStop,
        CmsgAttackStop::encode_body,
        CmsgAttackStop::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/attack_start.hex"),
        &SmsgAttackStart::new(
            Guid::new(0x0102_0304_0506_0708),
            Guid::new(0x8877_6655_4433_2211),
        ),
        SmsgAttackStart::encode_body,
        SmsgAttackStart::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/attack_stop.hex"),
        &SmsgAttackStop::new(
            Guid::new(0x0100_0000_0000_0001),
            Guid::new(0x0000_0000_0000_0200),
            0xA1B2_C3D4,
        ),
        SmsgAttackStop::encode_body,
        SmsgAttackStop::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/attack_notinrange.hex"),
        &SmsgAttackSwingNotInRange,
        SmsgAttackSwingNotInRange::encode_body,
        SmsgAttackSwingNotInRange::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/attack_badfacing.hex"),
        &SmsgAttackSwingBadFacing,
        SmsgAttackSwingBadFacing::encode_body,
        SmsgAttackSwingBadFacing::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/attack_deadtarget.hex"),
        &SmsgAttackSwingDeadTarget,
        SmsgAttackSwingDeadTarget::encode_body,
        SmsgAttackSwingDeadTarget::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/attack_cantattack.hex"),
        &SmsgAttackSwingCantAttack,
        SmsgAttackSwingCantAttack::encode_body,
        SmsgAttackSwingCantAttack::encoded_body_len,
    );

    let base = AttackerStateFields {
        hit_info: HitInfoFlags::from_bits(0),
        attacker: Guid::new(0x0102_0304_0506_0708),
        target: Guid::new(0x8000_0000_0000_0000),
        total_damage: 0x1122_3344,
        overkill: 0x5566_7788,
        damage_infos: vec![
            SubDamage::new(0x0102_0304, F32Bits::from_bits(0x3F80_0000), 0xAABB_CCDD),
            SubDamage::new(0x0A0B_0C0D, F32Bits::from_bits(0x7FC0_1234), 0x1020_3040),
        ],
        absorb: None,
        resist: None,
        victim_state: VictimState::new(0xF2),
        unknown1: 0,
        unknown2: u32::MAX,
        blocked_amount: None,
        rage_gain: None,
        unknown_tail: None,
    };
    let base = SmsgAttackerStateUpdate::try_new(base).unwrap();
    check_independent_write(
        include_str!("fixtures/spec_028/attacker_state_base.hex"),
        &base,
        SmsgAttackerStateUpdate::encode_body,
        SmsgAttackerStateUpdate::encoded_body_len,
    );

    let absorb_resist = AttackerStateFields {
        hit_info: HitInfoFlags::from_bits(0x8000_01E0),
        attacker: Guid::new(0x0102_0304_0506_0708),
        target: Guid::new(0x8000_0000_0000_0000),
        total_damage: 0x1122_3344,
        overkill: 0x5566_7788,
        damage_infos: vec![
            SubDamage::new(0x0102_0304, F32Bits::from_bits(0x3F80_0000), 0xAABB_CCDD),
            SubDamage::new(0x0A0B_0C0D, F32Bits::from_bits(0x7FC0_1234), 0x1020_3040),
        ],
        absorb: Some(vec![0, 0xA1A2_A3A4]),
        resist: Some(vec![0x5566_7788, 0]),
        victim_state: VictimState::new(0x80),
        unknown1: 0x0102_0304,
        unknown2: 0xAABB_CCDD,
        blocked_amount: None,
        rage_gain: None,
        unknown_tail: None,
    };
    let absorb_resist = SmsgAttackerStateUpdate::try_new(absorb_resist).unwrap();
    check_independent_write(
        include_str!("fixtures/spec_028/attacker_state_absorb_resist.hex"),
        &absorb_resist,
        SmsgAttackerStateUpdate::encode_body,
        SmsgAttackerStateUpdate::encoded_body_len,
    );

    let block_rage = AttackerStateFields {
        hit_info: HitInfoFlags::from_bits(0x0080_2000),
        attacker: Guid::new(0),
        target: Guid::new(0),
        total_damage: 0,
        overkill: 0,
        damage_infos: vec![SubDamage::new(0, F32Bits::from_bits(0x8000_0000), 0)],
        absorb: None,
        resist: None,
        victim_state: VictimState::new(0),
        unknown1: 0,
        unknown2: 0,
        blocked_amount: Some(0),
        rage_gain: Some(u32::MAX),
        unknown_tail: None,
    };
    let block_rage = SmsgAttackerStateUpdate::try_new(block_rage).unwrap();
    check_independent_write(
        include_str!("fixtures/spec_028/attacker_state_block_rage.hex"),
        &block_rage,
        SmsgAttackerStateUpdate::encode_body,
        SmsgAttackerStateUpdate::encoded_body_len,
    );

    let unknown_tail = AttackerStateFields {
        hit_info: HitInfoFlags::from_bits(1),
        attacker: Guid::new(0),
        target: Guid::new(0),
        total_damage: 1,
        overkill: 2,
        damage_infos: Vec::new(),
        absorb: None,
        resist: None,
        victim_state: VictimState::new(3),
        unknown1: 4,
        unknown2: 5,
        blocked_amount: None,
        rage_gain: None,
        unknown_tail: Some(UnknownHitInfoTail::new(
            6,
            [
                F32Bits::from_bits(0x3F80_0000),
                F32Bits::from_bits(0x7FC0_1234),
                F32Bits::from_bits(0x8000_0000),
                F32Bits::from_bits(0x1234_5678),
                F32Bits::from_bits(0x89AB_CDEF),
                F32Bits::from_bits(0x6745_2301),
                F32Bits::from_bits(0x4433_2211),
                F32Bits::from_bits(0x8877_6655),
                F32Bits::from_bits(0xA1B2_C3D4),
                F32Bits::from_bits(0xFEDC_BA98),
            ],
            0xDEAD_BEEF,
        )),
    };
    let unknown_tail = SmsgAttackerStateUpdate::try_new(unknown_tail).unwrap();
    check_independent_write(
        include_str!("fixtures/spec_028/attacker_state_unknown_tail.hex"),
        &unknown_tail,
        SmsgAttackerStateUpdate::encode_body,
        SmsgAttackerStateUpdate::encoded_body_len,
    );

    check_independent_write(
        include_str!("fixtures/spec_028/cancel_combat.hex"),
        &SmsgCancelCombat,
        SmsgCancelCombat::encode_body,
        SmsgCancelCombat::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/duel_requested.hex"),
        &SmsgDuelRequested::new(
            Guid::new(0x0102_0304_0506_0708),
            Guid::new(0x1122_3344_5566_7788),
        ),
        SmsgDuelRequested::encode_body,
        SmsgDuelRequested::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/duel_outofbounds.hex"),
        &SmsgDuelOutOfBounds,
        SmsgDuelOutOfBounds::encode_body,
        SmsgDuelOutOfBounds::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/duel_inbounds.hex"),
        &SmsgDuelInBounds,
        SmsgDuelInBounds::encode_body,
        SmsgDuelInBounds::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/duel_complete.hex"),
        &SmsgDuelComplete::new(0xFF),
        SmsgDuelComplete::encode_body,
        SmsgDuelComplete::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/duel_winner.hex"),
        &SmsgDuelWinner::new(
            DuelWinnerReason::new(0xFE),
            WireCString::try_from_bytes(b"Rogue").unwrap(),
            WireCString::try_from_bytes(b"Mage").unwrap(),
        ),
        SmsgDuelWinner::encode_body,
        SmsgDuelWinner::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/duel_accepted.hex"),
        &CmsgDuelAccepted::new(Guid::new(0x8877_6655_4433_2211)),
        CmsgDuelAccepted::encode_body,
        CmsgDuelAccepted::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/duel_cancelled.hex"),
        &CmsgDuelCancelled::new(Guid::new(0x1122_3344_5566_7788)),
        CmsgDuelCancelled::encode_body,
        CmsgDuelCancelled::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/environmental_damage.hex"),
        &SmsgEnvironmentalDamageLog::new(
            Guid::new(0x0000_0000_0012_0034),
            0xFE,
            0x1122_3344,
            0x5566_7788,
            0x99AA_BBCC,
        ),
        SmsgEnvironmentalDamageLog::encode_body,
        SmsgEnvironmentalDamageLog::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/zone_under_attack.hex"),
        &SmsgZoneUnderAttack::new(0xDEAD_BEEF),
        SmsgZoneUnderAttack::encode_body,
        SmsgZoneUnderAttack::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/proc_resist.hex"),
        &SmsgProcResist::new(
            Guid::new(0x0102_0304_0506_0708),
            Guid::new(0x8877_6655_4433_2211),
            0xAABB_CCDD,
            0xFE,
        ),
        SmsgProcResist::encode_body,
        SmsgProcResist::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/reset_ranged_timer.hex"),
        &SmsgResetRangedCombatTimer::new(0x89AB_CDEF),
        SmsgResetRangedCombatTimer::encode_body,
        SmsgResetRangedCombatTimer::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/duel_countdown.hex"),
        &SmsgDuelCountdown::new(3000),
        SmsgDuelCountdown::encode_body,
        SmsgDuelCountdown::encoded_body_len,
    );
    check_independent_write(
        include_str!("fixtures/spec_028/durability_damage_death.hex"),
        &SmsgDurabilityDamageDeath,
        SmsgDurabilityDamageDeath::encode_body,
        SmsgDurabilityDamageDeath::encoded_body_len,
    );
}

const EXPECT_ABSORB: u8 = 0x01;
const EXPECT_RESIST: u8 = 0x02;
const EXPECT_BLOCK: u8 = 0x04;
const EXPECT_RAGE: u8 = 0x08;

#[expect(
    clippy::unwrap_used,
    reason = "exact selector literals and constructed values must decode successfully"
)]
fn check_attacker_state_selector_case(label: &str, bits: u32, fixture: &str, presence: u8) {
    let value = SmsgAttackerStateUpdate::try_new(AttackerStateFields {
        hit_info: HitInfoFlags::from_bits(bits),
        attacker: Guid::new(1),
        target: Guid::new(2),
        total_damage: 0,
        overkill: 0,
        damage_infos: vec![SubDamage::new(0, F32Bits::from_bits(0), 0)],
        absorb: (presence & EXPECT_ABSORB != 0).then_some(vec![0xA1B2_C3D4]),
        resist: (presence & EXPECT_RESIST != 0).then_some(vec![0xA1B2_C3D4]),
        victim_state: VictimState::new(0xFE),
        unknown1: 0x1122_3344,
        unknown2: 0x5566_7788,
        blocked_amount: (presence & EXPECT_BLOCK != 0).then_some(0xA1B2_C3D4),
        rage_gain: (presence & EXPECT_RAGE != 0).then_some(0xA1B2_C3D4),
        unknown_tail: None,
    })
    .unwrap();
    let expected = bytes(fixture);
    let decoded = SmsgAttackerStateUpdate::decode_body(&expected).unwrap();
    assert_eq!(decoded, value, "{label}");
    assert_eq!(value.fields().hit_info.bits(), bits, "{label}");
    assert_eq!(
        value.fields().absorb.is_some(),
        presence & EXPECT_ABSORB != 0,
        "{label}"
    );
    assert_eq!(
        value.fields().resist.is_some(),
        presence & EXPECT_RESIST != 0,
        "{label}"
    );
    assert_eq!(
        value.fields().blocked_amount.is_some(),
        presence & EXPECT_BLOCK != 0,
        "{label}"
    );
    assert_eq!(
        value.fields().rage_gain.is_some(),
        presence & EXPECT_RAGE != 0,
        "{label}"
    );
    check_independent_write(
        fixture,
        &value,
        SmsgAttackerStateUpdate::encode_body,
        SmsgAttackerStateUpdate::encoded_body_len,
    );
    every_strict_prefix_fails(fixture, SmsgAttackerStateUpdate::decode_body);
    appended_byte_fails(fixture, SmsgAttackerStateUpdate::decode_body);
}

#[test]
fn attacker_state_individual_selector_bits_have_exact_read_write_cases() {
    check_attacker_state_selector_case(
        "absorb selector bit 0x20 alone",
        0x20,
        include_str!("fixtures/spec_028/attacker_state_absorb_0x20.hex"),
        EXPECT_ABSORB,
    );
    check_attacker_state_selector_case(
        "absorb selector bit 0x40 alone",
        0x40,
        include_str!("fixtures/spec_028/attacker_state_absorb_0x40.hex"),
        EXPECT_ABSORB,
    );
    check_attacker_state_selector_case(
        "resist selector bit 0x80 alone",
        0x80,
        include_str!("fixtures/spec_028/attacker_state_resist_0x80.hex"),
        EXPECT_RESIST,
    );
    check_attacker_state_selector_case(
        "resist selector bit 0x100 alone",
        0x100,
        include_str!("fixtures/spec_028/attacker_state_resist_0x100.hex"),
        EXPECT_RESIST,
    );
    check_attacker_state_selector_case(
        "block selector bit 0x2000 alone",
        0x2000,
        include_str!("fixtures/spec_028/attacker_state_block_only.hex"),
        EXPECT_BLOCK,
    );
    check_attacker_state_selector_case(
        "rage selector bit 0x800000 alone",
        0x0080_0000,
        include_str!("fixtures/spec_028/attacker_state_rage_only.hex"),
        EXPECT_RAGE,
    );
}

#[test]
fn independently_expected_fields_preserve_raw_values_and_conditional_presence() {
    let ai = SmsgAiReaction::decode_body(&bytes(include_str!("fixtures/spec_028/ai_reaction.hex")))
        .unwrap();
    assert_eq!(ai.guid(), Guid::new(0x1122_3344_5566_7788));
    assert_eq!(ai.reaction(), AiReaction::new(0xA1B2_C3D4));

    let start =
        SmsgAttackStart::decode_body(&bytes(include_str!("fixtures/spec_028/attack_start.hex")))
            .unwrap();
    assert_eq!(start.attacker(), Guid::new(0x0102_0304_0506_0708));
    assert_eq!(start.victim(), Guid::new(0x8877_6655_4433_2211));

    let stop =
        SmsgAttackStop::decode_body(&bytes(include_str!("fixtures/spec_028/attack_stop.hex")))
            .unwrap();
    assert_eq!(stop.attacker(), Guid::new(0x0100_0000_0000_0001));
    assert_eq!(stop.victim(), Guid::new(0x0000_0000_0000_0200));
    assert_eq!(stop.unknown(), 0xA1B2_C3D4);

    let base = SmsgAttackerStateUpdate::decode_body(&bytes(include_str!(
        "fixtures/spec_028/attacker_state_base.hex"
    )))
    .unwrap();
    assert_eq!(base.fields().hit_info.bits(), 0);
    assert_eq!(base.fields().attacker, Guid::new(0x0102_0304_0506_0708));
    assert_eq!(base.fields().target, Guid::new(0x8000_0000_0000_0000));
    assert_eq!(base.fields().total_damage, 0x1122_3344);
    assert_eq!(base.fields().overkill, 0x5566_7788);
    assert_eq!(base.fields().damage_infos.len(), 2);
    assert_eq!(base.fields().damage_infos[0].school_mask(), 0x0102_0304);
    assert_eq!(
        base.fields().damage_infos[0].damage_bits(),
        F32Bits::from_bits(0x3F80_0000)
    );
    assert_eq!(base.fields().damage_infos[1].school_mask(), 0x0A0B_0C0D);
    assert_eq!(
        base.fields().damage_infos[1].damage_bits(),
        F32Bits::from_bits(0x7FC0_1234)
    );
    assert_eq!(base.fields().damage_infos[0].damage(), 0xAABB_CCDD);
    assert_eq!(base.fields().damage_infos[1].damage(), 0x1020_3040);
    assert_eq!(base.fields().absorb, None);
    assert_eq!(base.fields().resist, None);

    let absorb_resist = SmsgAttackerStateUpdate::decode_body(&bytes(include_str!(
        "fixtures/spec_028/attacker_state_absorb_resist.hex"
    )))
    .unwrap();
    assert_eq!(absorb_resist.fields().hit_info.bits(), 0x8000_01E0);
    assert_eq!(absorb_resist.fields().absorb, Some(vec![0, 0xA1A2_A3A4]));
    assert_eq!(absorb_resist.fields().resist, Some(vec![0x5566_7788, 0]));

    let block_rage = SmsgAttackerStateUpdate::decode_body(&bytes(include_str!(
        "fixtures/spec_028/attacker_state_block_rage.hex"
    )))
    .unwrap();
    assert_eq!(block_rage.fields().blocked_amount, Some(0));
    assert_eq!(block_rage.fields().rage_gain, Some(u32::MAX));
    assert_eq!(
        block_rage.fields().damage_infos[0].damage_bits(),
        F32Bits::from_bits(0x8000_0000)
    );

    let tail = SmsgAttackerStateUpdate::decode_body(&bytes(include_str!(
        "fixtures/spec_028/attacker_state_unknown_tail.hex"
    )))
    .unwrap();
    assert_eq!(tail.fields().damage_infos.len(), 0);
    assert_eq!(
        tail.fields().unknown_tail.unwrap().values()[1],
        F32Bits::from_bits(0x7FC0_1234)
    );
    assert_eq!(
        tail.fields().unknown_tail.unwrap().values()[8],
        F32Bits::from_bits(0xA1B2_C3D4)
    );
    assert_eq!(
        tail.fields().unknown_tail.unwrap().values()[9],
        F32Bits::from_bits(0xFEDC_BA98)
    );
    assert_eq!(tail.fields().unknown_tail.unwrap().trailer(), 0xDEAD_BEEF);

    let winner =
        SmsgDuelWinner::decode_body(&bytes(include_str!("fixtures/spec_028/duel_winner.hex")))
            .unwrap();
    assert_eq!(winner.reason(), DuelWinnerReason::new(0xFE));
    assert_eq!(winner.opponent_name().as_bytes(), b"Rogue");
    assert_eq!(winner.initiator_name().as_bytes(), b"Mage");

    let completion =
        SmsgDuelComplete::decode_body(&bytes(include_str!("fixtures/spec_028/duel_complete.hex")))
            .unwrap();
    assert_eq!(completion.ended_without_interruption(), 0xFF);

    let environmental = SmsgEnvironmentalDamageLog::decode_body(&bytes(include_str!(
        "fixtures/spec_028/environmental_damage.hex"
    )))
    .unwrap();
    assert_eq!(environmental.victim(), Guid::new(0x0000_0000_0012_0034));
    assert_eq!(environmental.damage_type(), 0xFE);
    assert_eq!(environmental.amount(), 0x1122_3344);
    assert_eq!(environmental.resisted(), 0x5566_7788);
    assert_eq!(environmental.absorbed(), 0x99AA_BBCC);
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "matrix checks every decoder against every fixture boundary"
)]
fn every_literal_decoder_rejects_strict_prefixes_and_trailing_bytes() {
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/ai_reaction.hex"),
        SmsgAiReaction::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/attack_swing.hex"),
        CmsgAttackSwing::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/attack_stop_request.hex"),
        CmsgAttackStop::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/attack_start.hex"),
        SmsgAttackStart::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/attack_stop.hex"),
        SmsgAttackStop::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/attack_notinrange.hex"),
        SmsgAttackSwingNotInRange::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/attack_badfacing.hex"),
        SmsgAttackSwingBadFacing::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/attack_deadtarget.hex"),
        SmsgAttackSwingDeadTarget::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/attack_cantattack.hex"),
        SmsgAttackSwingCantAttack::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/attacker_state_base.hex"),
        SmsgAttackerStateUpdate::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/attacker_state_absorb_resist.hex"),
        SmsgAttackerStateUpdate::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/attacker_state_block_rage.hex"),
        SmsgAttackerStateUpdate::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/attacker_state_unknown_tail.hex"),
        SmsgAttackerStateUpdate::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/cancel_combat.hex"),
        SmsgCancelCombat::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/duel_requested.hex"),
        SmsgDuelRequested::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/duel_outofbounds.hex"),
        SmsgDuelOutOfBounds::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/duel_inbounds.hex"),
        SmsgDuelInBounds::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/duel_complete.hex"),
        SmsgDuelComplete::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/duel_winner.hex"),
        SmsgDuelWinner::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/duel_accepted.hex"),
        CmsgDuelAccepted::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/duel_cancelled.hex"),
        CmsgDuelCancelled::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/environmental_damage.hex"),
        SmsgEnvironmentalDamageLog::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/zone_under_attack.hex"),
        SmsgZoneUnderAttack::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/proc_resist.hex"),
        SmsgProcResist::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/reset_ranged_timer.hex"),
        SmsgResetRangedCombatTimer::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/duel_countdown.hex"),
        SmsgDuelCountdown::decode_body,
    );
    every_strict_prefix_fails(
        include_str!("fixtures/spec_028/durability_damage_death.hex"),
        SmsgDurabilityDamageDeath::decode_body,
    );

    appended_byte_fails(
        include_str!("fixtures/spec_028/ai_reaction.hex"),
        SmsgAiReaction::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/attack_swing.hex"),
        CmsgAttackSwing::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/attack_stop_request.hex"),
        CmsgAttackStop::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/attack_start.hex"),
        SmsgAttackStart::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/attack_stop.hex"),
        SmsgAttackStop::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/attack_notinrange.hex"),
        SmsgAttackSwingNotInRange::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/attack_badfacing.hex"),
        SmsgAttackSwingBadFacing::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/attack_deadtarget.hex"),
        SmsgAttackSwingDeadTarget::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/attack_cantattack.hex"),
        SmsgAttackSwingCantAttack::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/attacker_state_base.hex"),
        SmsgAttackerStateUpdate::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/attacker_state_absorb_resist.hex"),
        SmsgAttackerStateUpdate::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/attacker_state_block_rage.hex"),
        SmsgAttackerStateUpdate::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/attacker_state_unknown_tail.hex"),
        SmsgAttackerStateUpdate::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/cancel_combat.hex"),
        SmsgCancelCombat::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/duel_requested.hex"),
        SmsgDuelRequested::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/duel_outofbounds.hex"),
        SmsgDuelOutOfBounds::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/duel_inbounds.hex"),
        SmsgDuelInBounds::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/duel_complete.hex"),
        SmsgDuelComplete::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/duel_winner.hex"),
        SmsgDuelWinner::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/duel_accepted.hex"),
        CmsgDuelAccepted::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/duel_cancelled.hex"),
        CmsgDuelCancelled::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/environmental_damage.hex"),
        SmsgEnvironmentalDamageLog::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/zone_under_attack.hex"),
        SmsgZoneUnderAttack::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/proc_resist.hex"),
        SmsgProcResist::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/reset_ranged_timer.hex"),
        SmsgResetRangedCombatTimer::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/duel_countdown.hex"),
        SmsgDuelCountdown::decode_body,
    );
    appended_byte_fails(
        include_str!("fixtures/spec_028/durability_damage_death.hex"),
        SmsgDurabilityDamageDeath::decode_body,
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "valid independent fixture must decode and expose its exact body length"
)]
fn check_encoded_len<T>(
    fixture: &str,
    decode: fn(&[u8]) -> Result<T, CombatControlError>,
    encoded_body_len: fn(&T) -> Result<usize, CombatControlError>,
) {
    let expected = bytes(fixture);
    let message = decode(&expected).unwrap();
    assert_eq!(encoded_body_len(&message).unwrap(), expected.len());
}

fn check_attack_encoded_lengths() {
    check_encoded_len(
        include_str!("fixtures/spec_028/ai_reaction.hex"),
        SmsgAiReaction::decode_body,
        SmsgAiReaction::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/attack_swing.hex"),
        CmsgAttackSwing::decode_body,
        CmsgAttackSwing::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/attack_stop_request.hex"),
        CmsgAttackStop::decode_body,
        CmsgAttackStop::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/attack_start.hex"),
        SmsgAttackStart::decode_body,
        SmsgAttackStart::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/attack_stop.hex"),
        SmsgAttackStop::decode_body,
        SmsgAttackStop::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/attack_notinrange.hex"),
        SmsgAttackSwingNotInRange::decode_body,
        SmsgAttackSwingNotInRange::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/attack_badfacing.hex"),
        SmsgAttackSwingBadFacing::decode_body,
        SmsgAttackSwingBadFacing::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/attack_deadtarget.hex"),
        SmsgAttackSwingDeadTarget::decode_body,
        SmsgAttackSwingDeadTarget::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/attack_cantattack.hex"),
        SmsgAttackSwingCantAttack::decode_body,
        SmsgAttackSwingCantAttack::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/cancel_combat.hex"),
        SmsgCancelCombat::decode_body,
        SmsgCancelCombat::encoded_body_len,
    );
}

fn check_attacker_state_encoded_lengths() {
    check_encoded_len(
        include_str!("fixtures/spec_028/attacker_state_base.hex"),
        SmsgAttackerStateUpdate::decode_body,
        SmsgAttackerStateUpdate::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/attacker_state_absorb_resist.hex"),
        SmsgAttackerStateUpdate::decode_body,
        SmsgAttackerStateUpdate::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/attacker_state_block_rage.hex"),
        SmsgAttackerStateUpdate::decode_body,
        SmsgAttackerStateUpdate::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/attacker_state_unknown_tail.hex"),
        SmsgAttackerStateUpdate::decode_body,
        SmsgAttackerStateUpdate::encoded_body_len,
    );
}

fn check_duel_encoded_lengths() {
    check_encoded_len(
        include_str!("fixtures/spec_028/duel_requested.hex"),
        SmsgDuelRequested::decode_body,
        SmsgDuelRequested::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/duel_outofbounds.hex"),
        SmsgDuelOutOfBounds::decode_body,
        SmsgDuelOutOfBounds::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/duel_inbounds.hex"),
        SmsgDuelInBounds::decode_body,
        SmsgDuelInBounds::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/duel_complete.hex"),
        SmsgDuelComplete::decode_body,
        SmsgDuelComplete::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/duel_winner.hex"),
        SmsgDuelWinner::decode_body,
        SmsgDuelWinner::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/duel_accepted.hex"),
        CmsgDuelAccepted::decode_body,
        CmsgDuelAccepted::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/duel_cancelled.hex"),
        CmsgDuelCancelled::decode_body,
        CmsgDuelCancelled::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/duel_countdown.hex"),
        SmsgDuelCountdown::decode_body,
        SmsgDuelCountdown::encoded_body_len,
    );
}

fn check_combat_log_encoded_lengths() {
    check_encoded_len(
        include_str!("fixtures/spec_028/environmental_damage.hex"),
        SmsgEnvironmentalDamageLog::decode_body,
        SmsgEnvironmentalDamageLog::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/zone_under_attack.hex"),
        SmsgZoneUnderAttack::decode_body,
        SmsgZoneUnderAttack::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/proc_resist.hex"),
        SmsgProcResist::decode_body,
        SmsgProcResist::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/reset_ranged_timer.hex"),
        SmsgResetRangedCombatTimer::decode_body,
        SmsgResetRangedCombatTimer::encoded_body_len,
    );
    check_encoded_len(
        include_str!("fixtures/spec_028/durability_damage_death.hex"),
        SmsgDurabilityDamageDeath::decode_body,
        SmsgDurabilityDamageDeath::encoded_body_len,
    );
}

#[test]
fn remaining_independent_literals_have_explicit_field_expectations() {
    let swing =
        CmsgAttackSwing::decode_body(&bytes(include_str!("fixtures/spec_028/attack_swing.hex")))
            .unwrap();
    assert_eq!(swing.target(), Guid::new(0x0102_0304_0506_0708));

    let requested = SmsgDuelRequested::decode_body(&bytes(include_str!(
        "fixtures/spec_028/duel_requested.hex"
    )))
    .unwrap();
    assert_eq!(requested.arbiter(), Guid::new(0x0102_0304_0506_0708));
    assert_eq!(requested.initiator(), Guid::new(0x1122_3344_5566_7788));

    let accepted =
        CmsgDuelAccepted::decode_body(&bytes(include_str!("fixtures/spec_028/duel_accepted.hex")))
            .unwrap();
    assert_eq!(accepted.arbiter(), Guid::new(0x8877_6655_4433_2211));
    let cancelled = CmsgDuelCancelled::decode_body(&bytes(include_str!(
        "fixtures/spec_028/duel_cancelled.hex"
    )))
    .unwrap();
    assert_eq!(cancelled.arbiter(), Guid::new(0x1122_3344_5566_7788));

    let area = SmsgZoneUnderAttack::decode_body(&bytes(include_str!(
        "fixtures/spec_028/zone_under_attack.hex"
    )))
    .unwrap();
    assert_eq!(area.area_id(), 0xDEAD_BEEF);
    let resist =
        SmsgProcResist::decode_body(&bytes(include_str!("fixtures/spec_028/proc_resist.hex")))
            .unwrap();
    assert_eq!(resist.caster(), Guid::new(0x0102_0304_0506_0708));
    assert_eq!(resist.target(), Guid::new(0x8877_6655_4433_2211));
    assert_eq!(resist.spell_id(), 0xAABB_CCDD);
    assert_eq!(resist.log_format(), 0xFE);

    let timer = SmsgResetRangedCombatTimer::decode_body(&bytes(include_str!(
        "fixtures/spec_028/reset_ranged_timer.hex"
    )))
    .unwrap();
    assert_eq!(timer.value(), 0x89AB_CDEF);
    let countdown = SmsgDuelCountdown::decode_body(&bytes(include_str!(
        "fixtures/spec_028/duel_countdown.hex"
    )))
    .unwrap();
    assert_eq!(countdown.value(), 3000);
}

#[test]
fn every_independent_literal_matches_reported_body_length() {
    check_attack_encoded_lengths();
    check_attacker_state_encoded_lengths();
    check_duel_encoded_lengths();
    check_combat_log_encoded_lengths();
}

#[test]
fn attacker_state_constructor_protects_counts_and_conditional_branches() {
    let record = SubDamage::new(0, F32Bits::from_bits(0), 0);
    let fields = AttackerStateFields {
        hit_info: HitInfoFlags::from_bits(0x20),
        attacker: Guid::new(1),
        target: Guid::new(2),
        total_damage: 0,
        overkill: 0,
        damage_infos: vec![record],
        absorb: None,
        resist: None,
        victim_state: VictimState::new(0),
        unknown1: 0,
        unknown2: 0,
        blocked_amount: None,
        rage_gain: None,
        unknown_tail: None,
    };
    assert!(matches!(
        SmsgAttackerStateUpdate::try_new(fields.clone()),
        Err(CombatControlError::ConditionalDataMismatch {
            field: "absorb",
            ..
        })
    ));

    let mismatched = AttackerStateFields {
        absorb: Some(vec![0, 1]),
        ..fields.clone()
    };
    assert!(matches!(
        SmsgAttackerStateUpdate::try_new(mismatched),
        Err(CombatControlError::CountMismatch {
            field: "absorb",
            ..
        })
    ));

    let too_many = AttackerStateFields {
        hit_info: HitInfoFlags::from_bits(0),
        damage_infos: vec![record; 256],
        ..fields
    };
    assert!(matches!(
        SmsgAttackerStateUpdate::try_new(too_many),
        Err(CombatControlError::CountOverflow {
            field: "damage_infos",
            actual: 256
        })
    ));

    let valid_max = AttackerStateFields {
        hit_info: HitInfoFlags::from_bits(0x8080_21E1),
        attacker: Guid::new(0x0101_0101_0101_0101),
        target: Guid::new(0x0202_0202_0202_0202),
        total_damage: 0,
        overkill: 0,
        damage_infos: vec![record; 255],
        absorb: Some(vec![0; 255]),
        resist: Some(vec![0; 255]),
        victim_state: VictimState::new(0),
        unknown1: 0,
        unknown2: 0,
        blocked_amount: Some(0),
        rage_gain: Some(0),
        unknown_tail: Some(UnknownHitInfoTail::new(0, [F32Bits::from_bits(0); 10], 0)),
    };
    let message = SmsgAttackerStateUpdate::try_new(valid_max).unwrap();
    let encoded = message.encode_body().unwrap();
    assert_eq!(encoded.len(), 5196);
    let decoded = SmsgAttackerStateUpdate::decode_body(&encoded).unwrap();
    assert_eq!(decoded, message);
}

#[test]
fn duel_names_reject_missing_terminators_and_interior_nuls() {
    assert!(
        SmsgDuelWinner::decode_body(&bytes(include_str!(
            "fixtures/spec_028/duel_winner_missing_terminator.hex"
        )))
        .is_err()
    );
    assert!(WireCString::try_from_bytes(b"bad\0name").is_err());
    assert!(WireCString::try_from_bytes(b"opponent").is_ok());
}

#[test]
fn message_opcode_constants_match_directional_header_widths() {
    let client_opcodes: [u32; 4] = [
        CmsgAttackSwing::OPCODE,
        CmsgAttackStop::OPCODE,
        CmsgDuelAccepted::OPCODE,
        CmsgDuelCancelled::OPCODE,
    ];
    assert_eq!(client_opcodes, [0x0141, 0x0142, 0x016C, 0x016D]);

    let server_opcodes: [u16; 20] = [
        SmsgAiReaction::OPCODE,
        SmsgAttackStart::OPCODE,
        SmsgAttackStop::OPCODE,
        SmsgAttackSwingNotInRange::OPCODE,
        SmsgAttackSwingBadFacing::OPCODE,
        SmsgAttackSwingDeadTarget::OPCODE,
        SmsgAttackSwingCantAttack::OPCODE,
        SmsgAttackerStateUpdate::OPCODE,
        SmsgCancelCombat::OPCODE,
        SmsgDuelRequested::OPCODE,
        SmsgDuelOutOfBounds::OPCODE,
        SmsgDuelInBounds::OPCODE,
        SmsgDuelComplete::OPCODE,
        SmsgDuelWinner::OPCODE,
        SmsgEnvironmentalDamageLog::OPCODE,
        SmsgZoneUnderAttack::OPCODE,
        SmsgProcResist::OPCODE,
        SmsgResetRangedCombatTimer::OPCODE,
        SmsgDuelCountdown::OPCODE,
        SmsgDurabilityDamageDeath::OPCODE,
    ];
    assert_eq!(
        server_opcodes,
        [
            0x013C, 0x0143, 0x0144, 0x0145, 0x0146, 0x0148, 0x0149, 0x014A, 0x014E, 0x0167, 0x0168,
            0x0169, 0x016A, 0x016B, 0x01FC, 0x0254, 0x0260, 0x0298, 0x02B7, 0x02BD,
        ]
    );
}

#[test]
fn opcodes_match_reviewed_message_directions() {
    assert_eq!(SmsgAiReaction::OPCODE, 0x013C);
    assert_eq!(CmsgAttackSwing::OPCODE, 0x0141);
    assert_eq!(CmsgAttackStop::OPCODE, 0x0142);
    assert_eq!(SmsgAttackStart::OPCODE, 0x0143);
    assert_eq!(SmsgAttackStop::OPCODE, 0x0144);
    assert_eq!(SmsgAttackSwingNotInRange::OPCODE, 0x0145);
    assert_eq!(SmsgAttackSwingBadFacing::OPCODE, 0x0146);
    assert_eq!(SmsgAttackSwingDeadTarget::OPCODE, 0x0148);
    assert_eq!(SmsgAttackSwingCantAttack::OPCODE, 0x0149);
    assert_eq!(SmsgAttackerStateUpdate::OPCODE, 0x014A);
    assert_eq!(SmsgCancelCombat::OPCODE, 0x014E);
    assert_eq!(SmsgDuelRequested::OPCODE, 0x0167);
    assert_eq!(SmsgDuelOutOfBounds::OPCODE, 0x0168);
    assert_eq!(SmsgDuelInBounds::OPCODE, 0x0169);
    assert_eq!(SmsgDuelComplete::OPCODE, 0x016A);
    assert_eq!(SmsgDuelWinner::OPCODE, 0x016B);
    assert_eq!(CmsgDuelAccepted::OPCODE, 0x016C);
    assert_eq!(CmsgDuelCancelled::OPCODE, 0x016D);
    assert_eq!(SmsgEnvironmentalDamageLog::OPCODE, 0x01FC);
    assert_eq!(SmsgZoneUnderAttack::OPCODE, 0x0254);
    assert_eq!(SmsgProcResist::OPCODE, 0x0260);
    assert_eq!(SmsgResetRangedCombatTimer::OPCODE, 0x0298);
    assert_eq!(SmsgDuelCountdown::OPCODE, 0x02B7);
    assert_eq!(SmsgDurabilityDamageDeath::OPCODE, 0x02BD);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn arbitrary_bytes_never_panic_any_spec_028_decoder(input in proptest::collection::vec(any::<u8>(), 0..6000)) {
        check_arbitrary_body(&input, SmsgAiReaction::decode_body, SmsgAiReaction::encode_body);
        check_arbitrary_body(&input, CmsgAttackSwing::decode_body, CmsgAttackSwing::encode_body);
        check_arbitrary_body(&input, CmsgAttackStop::decode_body, CmsgAttackStop::encode_body);
        check_arbitrary_body(&input, SmsgAttackStart::decode_body, SmsgAttackStart::encode_body);
        check_arbitrary_body(&input, SmsgAttackStop::decode_body, SmsgAttackStop::encode_body);
        check_arbitrary_body(&input, SmsgAttackSwingNotInRange::decode_body, SmsgAttackSwingNotInRange::encode_body);
        check_arbitrary_body(&input, SmsgAttackSwingBadFacing::decode_body, SmsgAttackSwingBadFacing::encode_body);
        check_arbitrary_body(&input, SmsgAttackSwingDeadTarget::decode_body, SmsgAttackSwingDeadTarget::encode_body);
        check_arbitrary_body(&input, SmsgAttackSwingCantAttack::decode_body, SmsgAttackSwingCantAttack::encode_body);
        check_arbitrary_body(&input, SmsgAttackerStateUpdate::decode_body, SmsgAttackerStateUpdate::encode_body);
        check_arbitrary_body(&input, SmsgCancelCombat::decode_body, SmsgCancelCombat::encode_body);
        check_arbitrary_body(&input, SmsgDuelRequested::decode_body, SmsgDuelRequested::encode_body);
        check_arbitrary_body(&input, SmsgDuelOutOfBounds::decode_body, SmsgDuelOutOfBounds::encode_body);
        check_arbitrary_body(&input, SmsgDuelInBounds::decode_body, SmsgDuelInBounds::encode_body);
        check_arbitrary_body(&input, SmsgDuelComplete::decode_body, SmsgDuelComplete::encode_body);
        check_arbitrary_body(&input, SmsgDuelWinner::decode_body, SmsgDuelWinner::encode_body);
        check_arbitrary_body(&input, CmsgDuelAccepted::decode_body, CmsgDuelAccepted::encode_body);
        check_arbitrary_body(&input, CmsgDuelCancelled::decode_body, CmsgDuelCancelled::encode_body);
        check_arbitrary_body(&input, SmsgEnvironmentalDamageLog::decode_body, SmsgEnvironmentalDamageLog::encode_body);
        check_arbitrary_body(&input, SmsgZoneUnderAttack::decode_body, SmsgZoneUnderAttack::encode_body);
        check_arbitrary_body(&input, SmsgProcResist::decode_body, SmsgProcResist::encode_body);
        check_arbitrary_body(&input, SmsgResetRangedCombatTimer::decode_body, SmsgResetRangedCombatTimer::encode_body);
        check_arbitrary_body(&input, SmsgDuelCountdown::decode_body, SmsgDuelCountdown::encode_body);
        check_arbitrary_body(&input, SmsgDurabilityDamageDeath::decode_body, SmsgDurabilityDamageDeath::encode_body);
    }

    #[test]
    fn structured_attacker_state_round_trips_raw_flags_and_float_bits(
        flags in any::<u32>(),
        count in 0_usize..=8,
        seed in any::<u32>(),
    ) {
        let hit_info = HitInfoFlags::from_bits(flags);
        let damage_infos = (0..count)
            .map(|index| SubDamage::new(
                seed.wrapping_add(u32::try_from(index).unwrap()),
                F32Bits::from_bits(seed.rotate_left(u32::try_from(index).unwrap())),
                seed ^ u32::try_from(index).unwrap(),
            ))
            .collect::<Vec<_>>();
        let fields = AttackerStateFields {
            hit_info,
            attacker: Guid::new(0x0102_0304_0506_0708),
            target: Guid::new(0x8877_6655_4433_2211),
            total_damage: seed,
            overkill: seed.rotate_left(7),
            absorb: hit_info.selects_absorb_for_test().then(|| vec![seed; count]),
            resist: hit_info.selects_resist_for_test().then(|| vec![seed ^ 1; count]),
            damage_infos,
            victim_state: VictimState::new(seed.to_le_bytes()[0]),
            unknown1: seed.rotate_right(3),
            unknown2: seed.rotate_left(11),
            blocked_amount: hit_info.selects_block_for_test().then_some(seed),
            rage_gain: hit_info.selects_rage_gain_for_test().then_some(seed ^ 0x55AA_55AA),
            unknown_tail: hit_info.selects_tail_for_test().then(|| UnknownHitInfoTail::new(
                seed,
                [F32Bits::from_bits(seed); 10],
                seed ^ u32::MAX,
            )),
        };
        let message = SmsgAttackerStateUpdate::try_new(fields).unwrap();
        let encoded = message.encode_body().unwrap();
        prop_assert_eq!(encoded.len(), message.encoded_body_len().unwrap());
        prop_assert_eq!(SmsgAttackerStateUpdate::decode_body(&encoded).unwrap(), message);
    }
}

trait HitInfoTestSelectors {
    fn selects_absorb_for_test(self) -> bool;
    fn selects_resist_for_test(self) -> bool;
    fn selects_block_for_test(self) -> bool;
    fn selects_rage_gain_for_test(self) -> bool;
    fn selects_tail_for_test(self) -> bool;
}

impl HitInfoTestSelectors for HitInfoFlags {
    fn selects_absorb_for_test(self) -> bool {
        self.bits() & 0x60 != 0
    }
    fn selects_resist_for_test(self) -> bool {
        self.bits() & 0x180 != 0
    }
    fn selects_block_for_test(self) -> bool {
        self.bits() & 0x2000 != 0
    }
    fn selects_rage_gain_for_test(self) -> bool {
        self.bits() & 0x0080_0000 != 0
    }
    fn selects_tail_for_test(self) -> bool {
        self.bits() & 1 != 0
    }
}
