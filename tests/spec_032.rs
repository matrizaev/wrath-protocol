//! SPEC-032 combat-log codec regressions, including provisional SPEC-070 `0x0250`.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PrimitiveError};
use wrath_protocol::world::messages::combat_log::{
    AuraLogEntry, AuraLogPayload, CombatLog14f, CombatLog14fEntry, CombatLogError,
    CombatLogMultiplePayload, CombatLogMultipleRecord, DamageCalcLogEntry, DamageLogDebug,
    DispelledSpellRecord, SmsgCombatEventFailed, SmsgCombatLogMultiple, SmsgDamageCalcLog,
    SmsgDispelFailed, SmsgEnchantmentLog, SmsgHighestThreatUpdate, SmsgPartyKillLog,
    SmsgPeriodicAuraLog, SmsgSpellDamageShield, SmsgSpellDispelLog, SmsgSpellEnergizeLog,
    SmsgSpellHealLog, SmsgSpellInstakillLog, SmsgSpellLogExecute, SmsgSpellLogMiss,
    SmsgSpellNonMeleeDamageLog, SmsgSpellOrDamageImmune, SmsgSpellStealLog, SmsgThreatClear,
    SmsgThreatRemove, SmsgThreatUpdate, SpellExecuteLog, SpellExecuteValue, SpellHealLogFields,
    SpellLogMissFields, SpellLogMissTarget, SpellNonMeleeDamageLogFields, SpellStealRecord,
    ThreatUpdateUnit,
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

fn is_truncated(error: &CombatLogError) -> bool {
    matches!(
        error,
        CombatLogError::Read(ReadError::Truncated { .. } | ReadError::MissingTerminator { .. })
            | CombatLogError::Primitive(PrimitiveError::Read(ReadError::Truncated { .. }))
    )
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture boundary checks use their explicit byte lengths"
)]
fn assert_boundaries(bytes: &[u8]) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            SmsgSpellNonMeleeDamageLog::decode_body(prefix)
                .is_err_and(|error| is_truncated(&error)),
            "prefix {end}"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        SmsgSpellNonMeleeDamageLog::decode_body(&trailing),
        Err(CombatLogError::Read(ReadError::TrailingBytes { .. }))
    ));
}

fn expected_fields(
    hit_info: u32,
    extend_flag: u8,
    debug: Option<DamageLogDebug>,
) -> SpellNonMeleeDamageLogFields {
    SpellNonMeleeDamageLogFields {
        target: Guid::new(0x0100_0000_0000_0000),
        attacker: Guid::new(0x0000_0000_0000_AA00),
        spell_id: 0x1122_3344,
        damage: 0x5566_7788,
        overkill: 0x0102_0304,
        school: 0xFD,
        absorbed_damage: 0xAABB_CCDD,
        resisted: 0x98BA_DCFE,
        periodic_log: 0xFE,
        unused: 0xE1,
        blocked: 0x0A0B_0C0D,
        hit_info,
        extend_flag,
        debug,
    }
}

fn expected_debug(hit_info: u32) -> DamageLogDebug {
    let critical_rolls = if hit_info & 0x01 != 0 {
        Some([
            F32Bits::from_bits(0x3F80_0000),
            F32Bits::from_bits(0xC020_0000),
        ])
    } else {
        None
    };
    let hit_rolls = if hit_info & 0x04 != 0 {
        Some([
            F32Bits::from_bits(0x7FC1_2345),
            F32Bits::from_bits(0x8000_0000),
        ])
    } else {
        None
    };
    let attack_table_rolls = if hit_info & 0x20 != 0 {
        Some([
            F32Bits::from_bits(0x0000_0001),
            F32Bits::from_bits(0x3F00_0000),
            F32Bits::from_bits(0xBF80_0000),
            F32Bits::from_bits(0x7F80_0000),
            F32Bits::from_bits(0xFF80_0000),
            F32Bits::from_bits(0x7FC0_ABCD),
        ])
    } else {
        None
    };
    DamageLogDebug::new(critical_rolls, hit_rolls, attack_table_rolls)
}

#[test]
fn opcode_and_native_direction_are_fixed() {
    assert_eq!(SmsgSpellNonMeleeDamageLog::OPCODE, 0x0250);
}

#[test]
fn all_extension_selector_combinations_match_independent_literal_bodies() {
    let cases = [
        (
            "extension zero suppresses selected HitInfo groups",
            include_str!("fixtures/spec_032/non-melee-no-extension.hex"),
            0x25,
            0,
        ),
        (
            "nonzero extension with no known HitInfo groups",
            include_str!("fixtures/spec_032/non-melee-extension-empty.hex"),
            0,
            0xFE,
        ),
        (
            "unknown HitInfo bits remain raw and add no fields",
            include_str!("fixtures/spec_032/non-melee-extension-unknown-hit-info.hex"),
            0x8000_0000,
            0xFE,
        ),
        (
            "critical pair",
            include_str!("fixtures/spec_032/non-melee-extension-crit.hex"),
            0x01,
            0xFE,
        ),
        (
            "hit pair",
            include_str!("fixtures/spec_032/non-melee-extension-hit.hex"),
            0x04,
            0xFE,
        ),
        (
            "critical and hit pairs",
            include_str!("fixtures/spec_032/non-melee-extension-crit-hit.hex"),
            0x05,
            0xFE,
        ),
        (
            "attack-table group",
            include_str!("fixtures/spec_032/non-melee-extension-attack.hex"),
            0x20,
            0xFE,
        ),
        (
            "critical and attack-table groups",
            include_str!("fixtures/spec_032/non-melee-extension-crit-attack.hex"),
            0x21,
            0xFE,
        ),
        (
            "hit and attack-table groups",
            include_str!("fixtures/spec_032/non-melee-extension-hit-attack.hex"),
            0x24,
            0xFE,
        ),
        (
            "all debug groups",
            include_str!("fixtures/spec_032/non-melee-extension-all.hex"),
            0x25,
            0xFE,
        ),
    ];

    for (label, literal, hit_info, extend_flag) in cases {
        let bytes = fixture(literal);
        let debug = if extend_flag == 0 {
            None
        } else {
            Some(expected_debug(hit_info))
        };
        let expected =
            SmsgSpellNonMeleeDamageLog::try_new(expected_fields(hit_info, extend_flag, debug))
                .unwrap();
        let decoded = SmsgSpellNonMeleeDamageLog::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_boundaries(&bytes);
    }
}

#[test]
fn constructors_require_extension_and_each_hit_info_group() {
    let empty_debug = DamageLogDebug::new(None, None, None);
    assert!(matches!(
        SmsgSpellNonMeleeDamageLog::try_new(expected_fields(0, 0, Some(empty_debug))),
        Err(CombatLogError::ConditionalFieldMismatch {
            field: "damage debug extension",
            ..
        })
    ));
    assert!(matches!(
        SmsgSpellNonMeleeDamageLog::try_new(expected_fields(0, 0xFE, None)),
        Err(CombatLogError::ConditionalFieldMismatch {
            field: "damage debug extension",
            ..
        })
    ));
    assert!(matches!(
        SmsgSpellNonMeleeDamageLog::try_new(expected_fields(0x01, 0xFE, Some(empty_debug))),
        Err(CombatLogError::ConditionalFieldMismatch {
            field: "critical debug rolls",
            expected: true,
            present: false,
            ..
        })
    ));
}

#[test]
fn heal_energize_and_enchantment_logs_match_literal_fixtures() {
    let killer = Guid::new(0xAB00_0000_0000_0100);
    let victim = Guid::new(0xFE00_0000_0000_0080);

    let heal_bytes = fixture(include_str!("fixtures/spec_032/spell-heal-log.hex"));
    let heal = SmsgSpellHealLog::decode_body(&heal_bytes).unwrap();
    assert_eq!(heal.victim(), killer);
    assert_eq!(heal.caster(), victim);
    assert_eq!(heal.spell_id(), 0x1122_3344);
    assert_eq!(heal.damage(), 0x5566_7788);
    assert_eq!(heal.overheal(), 0x0102_0304);
    assert_eq!(heal.absorb(), 0xAABB_CCDD);
    assert_eq!(heal.critical(), 0xFE);
    assert_eq!(heal.unknown(), 0xA5);
    assert_eq!(heal.encoded_body_len().unwrap(), heal_bytes.len());
    assert_eq!(heal.encode_body().unwrap(), heal_bytes);
    assert_eq!(
        SmsgSpellHealLog::new(SpellHealLogFields {
            victim: killer,
            caster: victim,
            spell_id: 0x1122_3344,
            damage: 0x5566_7788,
            overheal: 0x0102_0304,
            absorb: 0xAABB_CCDD,
            critical: 0xFE,
            unknown: 0xA5,
        })
        .encode_body()
        .unwrap(),
        heal_bytes
    );
    assert_message_boundaries(&heal_bytes, SmsgSpellHealLog::decode_body);

    let energize_bytes = fixture(include_str!("fixtures/spec_032/spell-energize-log.hex"));
    let energize = SmsgSpellEnergizeLog::decode_body(&energize_bytes).unwrap();
    assert_eq!(energize.victim(), killer);
    assert_eq!(energize.caster(), victim);
    assert_eq!(energize.spell_id(), 0x1122_3344);
    assert_eq!(energize.power_type(), 0xAABB_CCDD);
    assert_eq!(energize.amount(), 0x0102_0304);
    assert_eq!(energize.encoded_body_len().unwrap(), energize_bytes.len());
    assert_eq!(energize.encode_body().unwrap(), energize_bytes);
    assert_eq!(
        SmsgSpellEnergizeLog::new(killer, victim, 0x1122_3344, 0xAABB_CCDD, 0x0102_0304)
            .encode_body()
            .unwrap(),
        energize_bytes
    );
    assert_message_boundaries(&energize_bytes, SmsgSpellEnergizeLog::decode_body);

    let enchantment_bytes = fixture(include_str!("fixtures/spec_032/enchantment-log.hex"));
    let enchantment = SmsgEnchantmentLog::decode_body(&enchantment_bytes).unwrap();
    assert_eq!(enchantment.target(), killer);
    assert_eq!(enchantment.caster(), victim);
    assert_eq!(enchantment.item_id(), 0x1122_3344);
    assert_eq!(enchantment.spell_id(), 0x5566_7788);
    assert_eq!(
        enchantment.encoded_body_len().unwrap(),
        enchantment_bytes.len()
    );
    assert_eq!(enchantment.encode_body().unwrap(), enchantment_bytes);
    assert_eq!(
        SmsgEnchantmentLog::new(killer, victim, 0x1122_3344, 0x5566_7788)
            .encode_body()
            .unwrap(),
        enchantment_bytes
    );
    assert_message_boundaries(&enchantment_bytes, SmsgEnchantmentLog::decode_body);
}

#[test]
fn full_guid_combat_logs_match_literal_fixtures() {
    let killer = Guid::new(0xAB00_0000_0000_0100);
    let victim = Guid::new(0xFE00_0000_0000_0080);

    let party_bytes = fixture(include_str!("fixtures/spec_032/party-kill-log.hex"));
    let party = SmsgPartyKillLog::decode_body(&party_bytes).unwrap();
    assert_eq!(party.player_with_killing_blow(), killer);
    assert_eq!(party.victim(), victim);
    assert_eq!(party.encoded_body_len(), party_bytes.len());
    assert_eq!(party.encode_body().unwrap(), party_bytes);
    assert_eq!(
        SmsgPartyKillLog::new(killer, victim).encode_body().unwrap(),
        party_bytes
    );
    assert_message_boundaries(&party_bytes, SmsgPartyKillLog::decode_body);

    let shield_bytes = fixture(include_str!("fixtures/spec_032/spell-damage-shield.hex"));
    let shield = SmsgSpellDamageShield::decode_body(&shield_bytes).unwrap();
    assert_eq!(shield.victim(), killer);
    assert_eq!(shield.caster(), victim);
    assert_eq!(shield.spell_id(), 0x1122_3344);
    assert_eq!(shield.damage(), 0x5566_7788);
    assert_eq!(shield.overkill(), 0x0102_0304);
    assert_eq!(shield.school(), 0x8000_0020);
    assert_eq!(shield.encoded_body_len(), shield_bytes.len());
    assert_eq!(shield.encode_body().unwrap(), shield_bytes);
    assert_eq!(
        SmsgSpellDamageShield::new(
            killer,
            victim,
            0x1122_3344,
            0x5566_7788,
            0x0102_0304,
            0x8000_0020
        )
        .encode_body()
        .unwrap(),
        shield_bytes
    );
    assert_message_boundaries(&shield_bytes, SmsgSpellDamageShield::decode_body);

    let instakill_bytes = fixture(include_str!("fixtures/spec_032/spell-instakill-log.hex"));
    let instakill = SmsgSpellInstakillLog::decode_body(&instakill_bytes).unwrap();
    assert_eq!(instakill.caster(), killer);
    assert_eq!(instakill.target(), victim);
    assert_eq!(instakill.spell_id(), 0x1122_3344);
    assert_eq!(instakill.encoded_body_len(), instakill_bytes.len());
    assert_eq!(instakill.encode_body().unwrap(), instakill_bytes);
    assert_eq!(
        SmsgSpellInstakillLog::new(killer, victim, 0x1122_3344)
            .encode_body()
            .unwrap(),
        instakill_bytes
    );
    assert_message_boundaries(&instakill_bytes, SmsgSpellInstakillLog::decode_body);

    let immune_bytes = fixture(include_str!("fixtures/spec_032/spell-or-damage-immune.hex"));
    let immune = SmsgSpellOrDamageImmune::decode_body(&immune_bytes).unwrap();
    assert_eq!(immune.caster(), killer);
    assert_eq!(immune.target(), victim);
    assert_eq!(immune.spell_id(), 0x1122_3344);
    assert_eq!(immune.debug_log_format(), 1);
    assert_eq!(immune.encoded_body_len(), immune_bytes.len());
    assert_eq!(immune.encode_body().unwrap(), immune_bytes);
    assert_eq!(
        SmsgSpellOrDamageImmune::new(killer, victim, 0x1122_3344, 1)
            .encode_body()
            .unwrap(),
        immune_bytes
    );
    assert_message_boundaries(&immune_bytes, SmsgSpellOrDamageImmune::decode_body);
}

#[test]
fn spell_log_miss_multiple_targets_match_literal_fixture() {
    let caster = Guid::new(0xAB00_0000_0000_0100);
    let target = Guid::new(0xFE00_0000_0000_0080);
    let bytes = fixture(include_str!("fixtures/spec_032/spell-log-miss-multi.hex"));
    let message = SmsgSpellLogMiss::decode_body(&bytes).unwrap();
    assert_eq!(message.fields().spell_id, 0x1122_3344);
    assert_eq!(message.fields().caster, caster);
    assert_eq!(message.fields().unknown1, 0);
    assert_eq!(message.fields().targets.len(), 2);
    assert_eq!(message.fields().targets[0].target(), target);
    assert_eq!(message.fields().targets[0].miss_info(), 0xFE);
    assert_eq!(message.fields().targets[1].target(), Guid::new(0));
    assert_eq!(message.fields().targets[1].miss_info(), 7);
    assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    let constructed = SmsgSpellLogMiss::try_new(SpellLogMissFields {
        spell_id: 0x1122_3344,
        caster,
        unknown1: 0,
        targets: vec![
            SpellLogMissTarget::new(target, 0xFE, None),
            SpellLogMissTarget::new(Guid::new(0), 7, None),
        ],
    })
    .unwrap();
    assert_eq!(constructed.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgSpellLogMiss::decode_body);
}

#[test]
fn spell_log_miss_debug_selector_adds_two_raw_floats_per_target() {
    let bytes = fixture(include_str!("fixtures/spec_032/spell-log-miss-debug.hex"));
    let target = Guid::new(0xFE00_0000_0000_0080);
    let debug = [
        F32Bits::from_bits(0x3F80_0000),
        F32Bits::from_bits(0x7FC1_2345),
    ];
    let message = SmsgSpellLogMiss::decode_body(&bytes).unwrap();
    assert_eq!(message.fields().unknown1, 1);
    assert_eq!(message.fields().targets.len(), 1);
    assert_eq!(message.fields().targets[0].target(), target);
    assert_eq!(message.fields().targets[0].miss_info(), 3);
    assert_eq!(message.fields().targets[0].debug_values(), Some(debug));
    assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(message.encode_body().unwrap(), bytes);
    let constructed = SmsgSpellLogMiss::try_new(SpellLogMissFields {
        spell_id: 0x1122_3344,
        caster: Guid::new(0xAB00_0000_0000_0100),
        unknown1: 1,
        targets: vec![SpellLogMissTarget::new(target, 3, Some(debug))],
    })
    .unwrap();
    assert_eq!(constructed.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgSpellLogMiss::decode_body);

    assert!(matches!(
        SmsgSpellLogMiss::try_new(SpellLogMissFields {
            spell_id: 0,
            caster: Guid::new(0),
            unknown1: 1,
            targets: vec![SpellLogMissTarget::new(target, 3, None)],
        }),
        Err(CombatLogError::ConditionalFieldMismatch { .. })
    ));
}

#[test]
fn spell_log_miss_count_is_bounded_before_allocation() {
    let mut bytes = fixture(include_str!("fixtures/spec_032/spell-log-miss-multi.hex"));
    bytes.truncate(17);
    bytes.splice(13..17, u32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgSpellLogMiss::decode_body(&bytes),
        Err(CombatLogError::Read(ReadError::Truncated { .. }))
    ));

    let empty = SmsgSpellLogMiss::try_new(SpellLogMissFields {
        spell_id: 0,
        caster: Guid::new(0),
        unknown1: 0,
        targets: Vec::new(),
    })
    .unwrap();
    assert_eq!(empty.encode_body().unwrap().len(), 17);
    assert_eq!(
        SmsgSpellLogMiss::decode_body(&empty.encode_body().unwrap()).unwrap(),
        empty
    );
}

#[test]
fn threat_notifications_match_literal_wire_fixtures() {
    let unit = Guid::new(0xAB00_0000_0000_0100);
    let victim = Guid::new(0xFE00_0000_0000_0080);
    let new_victim = Guid::new(0xCD00_0000_0000_0090);
    let records = vec![
        ThreatUpdateUnit::new(victim, 0x1122_3344),
        ThreatUpdateUnit::new(Guid::new(0), 0xAABB_CCDD),
    ];

    let cases = [
        (
            "SMSG_THREAT_UPDATE",
            fixture(include_str!("fixtures/spec_032/threat-update.hex")),
            SmsgThreatUpdate::try_new(unit, records.clone())
                .unwrap()
                .encode_body()
                .unwrap(),
        ),
        (
            "SMSG_HIGHEST_THREAT_UPDATE",
            fixture(include_str!("fixtures/spec_032/highest-threat-update.hex")),
            SmsgHighestThreatUpdate::try_new(unit, new_victim, records.clone())
                .unwrap()
                .encode_body()
                .unwrap(),
        ),
        (
            "SMSG_THREAT_REMOVE",
            fixture(include_str!("fixtures/spec_032/threat-remove.hex")),
            SmsgThreatRemove::new(unit, victim).encode_body().unwrap(),
        ),
        (
            "SMSG_THREAT_CLEAR",
            fixture(include_str!("fixtures/spec_032/threat-clear.hex")),
            SmsgThreatClear::new(unit).encode_body().unwrap(),
        ),
    ];

    for (label, expected, encoded) in cases {
        assert_eq!(encoded, expected, "{label}");
        assert_eq!(expected.len(), encoded.len(), "{label} length");
    }

    let update_fixture = fixture(include_str!("fixtures/spec_032/threat-update.hex"));
    let update = SmsgThreatUpdate::decode_body(&update_fixture).unwrap();
    assert_eq!(update.unit(), unit);
    assert_eq!(update.units(), records.as_slice());
    assert_eq!(update.encoded_body_len().unwrap(), update_fixture.len());
    assert_eq!(update.encode_body().unwrap(), update_fixture);
    assert_message_boundaries(&update_fixture, SmsgThreatUpdate::decode_body);

    let highest_fixture = fixture(include_str!("fixtures/spec_032/highest-threat-update.hex"));
    let highest = SmsgHighestThreatUpdate::decode_body(&highest_fixture).unwrap();
    assert_eq!(highest.unit(), unit);
    assert_eq!(highest.new_victim(), new_victim);
    assert_eq!(highest.units(), records.as_slice());
    assert_eq!(highest.encoded_body_len().unwrap(), highest_fixture.len());
    assert_eq!(highest.encode_body().unwrap(), highest_fixture);
    assert_message_boundaries(&highest_fixture, SmsgHighestThreatUpdate::decode_body);

    let remove_fixture = fixture(include_str!("fixtures/spec_032/threat-remove.hex"));
    let remove = SmsgThreatRemove::decode_body(&remove_fixture).unwrap();
    assert_eq!(remove.unit(), unit);
    assert_eq!(remove.victim(), victim);
    assert_eq!(remove.encoded_body_len().unwrap(), remove_fixture.len());
    assert_eq!(remove.encode_body().unwrap(), remove_fixture);
    assert_message_boundaries(&remove_fixture, SmsgThreatRemove::decode_body);

    let clear_fixture = fixture(include_str!("fixtures/spec_032/threat-clear.hex"));
    let clear = SmsgThreatClear::decode_body(&clear_fixture).unwrap();
    assert_eq!(clear.unit(), unit);
    assert_eq!(clear.encoded_body_len(), clear_fixture.len());
    assert_eq!(clear.encode_body().unwrap(), clear_fixture);
    assert_message_boundaries(&clear_fixture, SmsgThreatClear::decode_body);
}

#[expect(
    clippy::unwrap_used,
    reason = "prefix boundary checks use indices strictly below fixture length"
)]
fn assert_message_boundaries<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, CombatLogError>) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            decode(prefix).is_err_and(|error| is_truncated(&error)),
            "prefix {end}"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(CombatLogError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn threat_count_is_bounded_by_remaining_wire_bytes_before_allocation() {
    let mut bytes = fixture(include_str!("fixtures/spec_032/threat-update.hex"));
    let count_offset = 3;
    bytes.truncate(count_offset + 4);
    bytes.splice(count_offset..count_offset + 4, u32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgThreatUpdate::decode_body(&bytes),
        Err(CombatLogError::Read(ReadError::Truncated { .. }))
    ));

    let empty = SmsgThreatUpdate::try_new(Guid::new(0), Vec::new()).unwrap();
    assert_eq!(empty.encode_body().unwrap(), [0, 0, 0, 0, 0]);
    assert_eq!(
        SmsgThreatUpdate::decode_body(&[0, 0, 0, 0, 0]).unwrap(),
        empty
    );
}

#[test]
fn dispel_failed_uses_full_guids_and_nonempty_u32_remainder() {
    let bytes = fixture(include_str!("fixtures/spec_032/dispel-failed.hex"));
    let expected = SmsgDispelFailed::try_new(
        Guid::new(0x0102_0304_0506_0708),
        Guid::new(0x8877_6655_4433_2211),
        vec![0x1122_3344, 0xAABB_CCDD],
    )
    .unwrap();
    let decoded = SmsgDispelFailed::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..20 {
        assert!(
            SmsgDispelFailed::decode_body(&bytes[..end]).is_err_and(|error| is_truncated(&error)),
            "prefix {end}"
        );
    }
    for end in 21..bytes.len() {
        assert!(
            SmsgDispelFailed::decode_body(&bytes[..end]).is_err_and(|error| is_truncated(&error)),
            "partial spell ID at {end}"
        );
    }
    assert_eq!(
        SmsgDispelFailed::decode_body(&bytes[..20])
            .unwrap()
            .spell_ids(),
        &[0x1122_3344]
    );
    assert!(matches!(
        SmsgDispelFailed::decode_body(&bytes[..16]),
        Err(CombatLogError::Read(ReadError::Truncated { .. }))
    ));
    assert!(matches!(
        SmsgDispelFailed::try_new(Guid::new(1), Guid::new(2), Vec::new()),
        Err(CombatLogError::EmptyField {
            field: "dispel-failed spell IDs"
        })
    ));
    let mut extended = bytes;
    extended.extend_from_slice(&0x0102_0304_u32.to_le_bytes());
    assert_eq!(
        SmsgDispelFailed::decode_body(&extended)
            .unwrap()
            .spell_ids(),
        &[0x1122_3344, 0xAABB_CCDD, 0x0102_0304]
    );
}

#[test]
fn counted_spell_dispel_and_steal_logs_match_independent_literals() {
    let dispel_bytes = fixture(include_str!("fixtures/spec_032/spell-dispel-log.hex"));
    let dispel = SmsgSpellDispelLog::try_new(
        Guid::new(0x0100_0000_0000_0000),
        Guid::new(0x0000_0000_0000_AA00),
        0x1122_3344,
        0xFE,
        vec![
            DispelledSpellRecord::new(0x5566_7788, 1),
            DispelledSpellRecord::new(0xAABB_CCDD, 0xFE),
        ],
    )
    .unwrap();
    let decoded_dispel = SmsgSpellDispelLog::decode_body(&dispel_bytes).unwrap();
    assert_eq!(decoded_dispel, dispel);
    assert_eq!(
        decoded_dispel.encoded_body_len().unwrap(),
        dispel_bytes.len()
    );
    assert_eq!(decoded_dispel.encode_body().unwrap(), dispel_bytes);
    assert_message_boundaries(&dispel_bytes, SmsgSpellDispelLog::decode_body);

    let steal_bytes = fixture(include_str!("fixtures/spec_032/spell-steal-log.hex"));
    let steal = SmsgSpellStealLog::try_new(
        Guid::new(0x0102_0304_0506_0708),
        Guid::new(0x8877_6655_4433_2211),
        0x1020_3040,
        0x91,
        vec![
            SpellStealRecord::new(0x5566_7788, 0),
            SpellStealRecord::new(0xAABB_CCDD, 0xFE),
        ],
    )
    .unwrap();
    let decoded_steal = SmsgSpellStealLog::decode_body(&steal_bytes).unwrap();
    assert_eq!(decoded_steal, steal);
    assert_eq!(decoded_steal.encoded_body_len().unwrap(), steal_bytes.len());
    assert_eq!(decoded_steal.encode_body().unwrap(), steal_bytes);
    assert_message_boundaries(&steal_bytes, SmsgSpellStealLog::decode_body);
}

#[test]
fn spell_execute_effect_layouts_match_independent_literal_body() {
    let bytes = fixture(include_str!("fixtures/spec_032/spell-log-execute.hex"));
    let expected = SmsgSpellLogExecute::try_new(
        Guid::new(0x0000_0000_0000_AA00),
        0x1122_3344,
        vec![
            SpellExecuteLog::try_new(
                SpellExecuteLog::POWER_DRAIN,
                vec![SpellExecuteValue::PowerDrain {
                    target: Guid::new(0x0100_0000_0000_0000),
                    amount: 0x5566_7788,
                    power: 0xAABB_CCDD,
                    multiplier: F32Bits::from_bits(0x3F80_0000),
                }],
            )
            .unwrap(),
            SpellExecuteLog::try_new(
                SpellExecuteLog::ADD_EXTRA_ATTACKS,
                vec![SpellExecuteValue::ExtraAttacks {
                    target: Guid::new(0x0000_0000_0000_AA00),
                    count: 3,
                }],
            )
            .unwrap(),
            SpellExecuteLog::try_new(
                SpellExecuteLog::CREATE_ITEM,
                vec![SpellExecuteValue::CreateItem(0x0A0B_0C0D)],
            )
            .unwrap(),
            SpellExecuteLog::try_new(
                SpellExecuteLog::INTERRUPT_CAST,
                vec![SpellExecuteValue::InterruptCast {
                    target: Guid::new(0),
                    spell_id: 0x1020_3040,
                }],
            )
            .unwrap(),
            SpellExecuteLog::try_new(
                SpellExecuteLog::DURABILITY_DAMAGE,
                vec![SpellExecuteValue::DurabilityDamage {
                    target: Guid::new(0x0000_0000_0000_AA00),
                    item_id: 0x9988_7766,
                    unknown: 0xDEAD_BEEF,
                }],
            )
            .unwrap(),
            SpellExecuteLog::try_new(
                SpellExecuteLog::OPEN_LOCK,
                vec![
                    SpellExecuteValue::GuidTarget(Guid::new(0)),
                    SpellExecuteValue::GuidTarget(Guid::new(0x0000_0000_0000_AA00)),
                ],
            )
            .unwrap(),
            SpellExecuteLog::no_payload(0xFFFF_FFFF, 3).unwrap(),
        ],
    )
    .unwrap();
    let decoded = SmsgSpellLogExecute::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgSpellLogExecute::decode_body);
}

#[test]
fn spell_execute_create_item2_selector_157_carries_item_u32() {
    let bytes = fixture(include_str!(
        "fixtures/spec_032/spell-log-execute-create-item2.hex"
    ));
    let expected = SmsgSpellLogExecute::try_new(
        Guid::new(0),
        0x1122_3344,
        vec![
            SpellExecuteLog::try_new(
                SpellExecuteLog::CREATE_ITEM2,
                vec![SpellExecuteValue::CreateItem(0xA1B2_C3D4)],
            )
            .unwrap(),
        ],
    )
    .unwrap();

    let decoded = SmsgSpellLogExecute::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 21);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgSpellLogExecute::decode_body);
    assert!(matches!(
        SpellExecuteLog::no_payload(SpellExecuteLog::CREATE_ITEM2, 1),
        Err(CombatLogError::EffectPayloadMismatch { effect: 157, .. })
    ));
}

#[test]
fn spell_execute_native_routes_cover_power_burn_open_lock_item_and_feed_pet() {
    let bytes = fixture(include_str!(
        "fixtures/spec_032/spell-log-execute-native-payload-routes.hex"
    ));
    let expected = SmsgSpellLogExecute::try_new(
        Guid::new(0),
        0x1122_3344,
        vec![
            SpellExecuteLog::try_new(
                SpellExecuteLog::POWER_BURN,
                vec![SpellExecuteValue::PowerDrain {
                    target: Guid::new(0x0000_0000_0000_AA00),
                    amount: 0x5566_7788,
                    power: 0xAABB_CCDD,
                    multiplier: F32Bits::from_bits(0x3F80_0000),
                }],
            )
            .unwrap(),
            SpellExecuteLog::try_new(
                SpellExecuteLog::OPEN_LOCK_ITEM,
                vec![SpellExecuteValue::RawU32(0xDEAD_BEEF)],
            )
            .unwrap(),
            SpellExecuteLog::try_new(
                SpellExecuteLog::FEED_PET,
                vec![SpellExecuteValue::FeedPetItem(0xA1B2_C3D4)],
            )
            .unwrap(),
        ],
    )
    .unwrap();

    let decoded = SmsgSpellLogExecute::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 55);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgSpellLogExecute::decode_body);
    for effect in [
        SpellExecuteLog::POWER_BURN,
        SpellExecuteLog::OPEN_LOCK_ITEM,
        SpellExecuteLog::FEED_PET,
    ] {
        assert!(matches!(
            SpellExecuteLog::no_payload(effect, 1),
            Err(CombatLogError::EffectPayloadMismatch { .. })
        ));
    }
}

#[test]
fn spell_execute_native_guid_selector_routes_match_literal() {
    let bytes = fixture(include_str!(
        "fixtures/spec_032/spell-log-execute-native-guid-routes.hex"
    ));
    let mut logs = Vec::new();
    for effect in [
        SpellExecuteLog::RESURRECT,
        SpellExecuteLog::SUMMON,
        SpellExecuteLog::OPEN_LOCK,
        SpellExecuteLog::TRANS_DOOR,
        SpellExecuteLog::SUMMON_PET,
        SpellExecuteLog::SUMMON_OBJECT_WILD,
        SpellExecuteLog::CREATE_HOUSE,
        SpellExecuteLog::DUEL,
        SpellExecuteLog::DISMISS_PET,
        SpellExecuteLog::SUMMON_OBJECT_SLOT1,
        SpellExecuteLog::SUMMON_OBJECT_SLOT2,
        SpellExecuteLog::SUMMON_OBJECT_SLOT3,
        SpellExecuteLog::SUMMON_OBJECT_SLOT4,
        SpellExecuteLog::RESURRECT_NEW,
    ] {
        logs.push(
            SpellExecuteLog::try_new(
                effect,
                vec![SpellExecuteValue::GuidTarget(Guid::new(0xAA00))],
            )
            .unwrap(),
        );
    }
    let expected = SmsgSpellLogExecute::try_new(Guid::new(0), 0x1122_3344, logs).unwrap();

    let decoded = SmsgSpellLogExecute::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 149);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgSpellLogExecute::decode_body);
}

#[test]
fn spell_execute_preserves_native_no_payload_dispatch_for_unknown_selector() {
    let mut bytes = fixture(include_str!("fixtures/spec_032/spell-log-execute.hex"));
    bytes.truncate(10);
    bytes.splice(6..10, 1_u32.to_le_bytes());
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());
    bytes.extend_from_slice(&1_i32.to_le_bytes());
    let decoded = SmsgSpellLogExecute::decode_body(&bytes).unwrap();
    assert_eq!(decoded.logs()[0].effect(), u32::MAX);
    assert_eq!(decoded.logs()[0].target_count(), 1);
    assert_eq!(decoded.logs()[0].values(), []);
}

#[test]
fn spell_execute_counts_are_bounded_before_allocation() {
    let mut outer = fixture(include_str!("fixtures/spec_032/spell-log-execute.hex"));
    outer.truncate(10);
    outer.splice(6..10, i32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgSpellLogExecute::decode_body(&outer),
        Err(CombatLogError::Read(ReadError::Truncated { .. }))
    ));

    let mut nested = fixture(include_str!("fixtures/spec_032/spell-log-execute.hex"));
    nested.truncate(18);
    nested.splice(14..18, i32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgSpellLogExecute::decode_body(&nested),
        Err(CombatLogError::Read(ReadError::Truncated { .. }))
    ));
}

#[test]
fn spell_execute_preserves_nonpositive_native_counts_and_prefixes() {
    let outer = fixture(include_str!(
        "fixtures/spec_032/spell-log-execute-negative-count.hex"
    ));
    let decoded = SmsgSpellLogExecute::decode_body(&outer).unwrap();
    assert_eq!(decoded.log_count(), -1);
    assert_eq!(decoded.logs(), []);
    assert_eq!(decoded.encode_body().unwrap(), outer);

    let mut suffixed = outer.clone();
    suffixed.extend_from_slice(&[0xA5]);
    let (prefix, consumed) = SmsgSpellLogExecute::decode_body_prefix(&suffixed).unwrap();
    assert_eq!(consumed, outer.len());
    assert_eq!(prefix, decoded);
    assert!(matches!(
        SmsgSpellLogExecute::decode_body(&suffixed),
        Err(CombatLogError::Read(ReadError::TrailingBytes { .. }))
    ));

    let nested = fixture(include_str!(
        "fixtures/spec_032/spell-log-execute-negative-target-count.hex"
    ));
    let decoded = SmsgSpellLogExecute::decode_body(&nested).unwrap();
    assert_eq!(decoded.log_count(), 1);
    assert_eq!(decoded.logs()[0].target_count(), -1);
    assert_eq!(decoded.logs()[0].values(), []);
    assert_eq!(decoded.encode_body().unwrap(), nested);
}

#[test]
fn periodic_aura_log_conditional_layouts_match_independent_literal_body() {
    let bytes = fixture(include_str!("fixtures/spec_032/periodic-aura-log.hex"));
    let expected = SmsgPeriodicAuraLog::try_new(
        Guid::new(0x0100_0000_0000_0000),
        Guid::new(0x0000_0000_0000_AA00),
        0x1122_3344,
        vec![
            AuraLogEntry::try_new(
                AuraLogEntry::PERIODIC_DAMAGE,
                Some(AuraLogPayload::Damage {
                    damage: 1,
                    overkill: 2,
                    school: 0x8000_0001,
                    absorbed: 3,
                    resisted: 4,
                    critical: 0xFE,
                }),
            )
            .unwrap(),
            AuraLogEntry::try_new(
                AuraLogEntry::PERIODIC_HEAL,
                Some(AuraLogPayload::Heal {
                    amount: 5,
                    overheal: 6,
                    absorbed: 7,
                    critical: 1,
                }),
            )
            .unwrap(),
            AuraLogEntry::try_new(
                AuraLogEntry::OBS_MOD_POWER,
                Some(AuraLogPayload::Power {
                    misc_value: u32::MAX,
                    amount: 8,
                }),
            )
            .unwrap(),
            AuraLogEntry::try_new(
                AuraLogEntry::PERIODIC_MANA_LEECH,
                Some(AuraLogPayload::ManaLeech {
                    misc_value: 3,
                    amount: 4,
                    multiplier: F32Bits::from_bits(0x7FC1_2345),
                }),
            )
            .unwrap(),
            AuraLogEntry::try_new(u32::MAX, None).unwrap(),
        ],
    )
    .unwrap();
    let decoded = SmsgPeriodicAuraLog::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgPeriodicAuraLog::decode_body);

    let empty = SmsgPeriodicAuraLog::try_new(
        Guid::new(0x0100_0000_0000_0000),
        Guid::new(0x0000_0000_0000_AA00),
        0x1122_3344,
        Vec::new(),
    )
    .unwrap();
    let empty_bytes = empty.encode_body().unwrap();
    assert_eq!(
        empty_bytes,
        [0x80, 0x01, 0x02, 0xAA, 0x44, 0x33, 0x22, 0x11, 0, 0, 0, 0]
    );
    assert_eq!(
        SmsgPeriodicAuraLog::decode_body(&empty_bytes).unwrap(),
        empty
    );
}

#[test]
fn periodic_aura_log_preserves_nonpositive_native_count_and_prefix() {
    let bytes = fixture(include_str!(
        "fixtures/spec_032/periodic-aura-negative-count.hex"
    ));
    let decoded = SmsgPeriodicAuraLog::decode_body(&bytes).unwrap();
    assert_eq!(decoded.aura_count(), -1);
    assert_eq!(decoded.auras(), []);
    assert_eq!(decoded.encode_body().unwrap(), bytes);

    let mut suffixed = bytes.clone();
    suffixed.push(0xA5);
    let (prefix, consumed) = SmsgPeriodicAuraLog::decode_body_prefix(&suffixed).unwrap();
    assert_eq!(consumed, bytes.len());
    assert_eq!(prefix, decoded);
    assert!(matches!(
        SmsgPeriodicAuraLog::decode_body(&suffixed),
        Err(CombatLogError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn periodic_aura_log_rejects_selector_shape_mismatch_and_bounds_count() {
    assert!(matches!(
        AuraLogEntry::try_new(AuraLogEntry::PERIODIC_DAMAGE, None),
        Err(CombatLogError::EffectPayloadMismatch { effect: 3, .. })
    ));
    assert!(matches!(
        AuraLogEntry::try_new(
            u32::MAX,
            Some(AuraLogPayload::Power {
                misc_value: 0,
                amount: 0
            })
        ),
        Err(CombatLogError::EffectPayloadMismatch {
            effect: u32::MAX,
            ..
        })
    ));
    let mut bytes = fixture(include_str!("fixtures/spec_032/periodic-aura-log.hex"));
    bytes.truncate(12);
    bytes.splice(8..12, i32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgPeriodicAuraLog::decode_body(&bytes),
        Err(CombatLogError::Read(ReadError::Truncated { .. }))
    ));
}

#[test]
fn combat_event_failed_matches_native_fixed_reader_sequence() {
    let bytes = fixture(include_str!("fixtures/spec_032/combat-event-failed.hex"));
    let expected = SmsgCombatEventFailed::new(
        Guid::new(0x0102_0304_0506_0708),
        Guid::new(0x0000_0000_0000_AA00),
        0x1122_3344,
    );
    let decoded = SmsgCombatEventFailed::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(
            SmsgCombatEventFailed::decode_body(&bytes[..end])
                .is_err_and(|error| is_truncated(&error)),
            "prefix {end}"
        );
    }
    let mut trailing = bytes;
    trailing.push(0xEE);
    assert!(matches!(
        SmsgCombatEventFailed::decode_body(&trailing),
        Err(CombatLogError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn damage_calc_log_matches_native_field_order_and_literal_body() {
    let bytes = fixture(include_str!("fixtures/spec_032/damage-calc-log.hex"));
    let entry = DamageCalcLogEntry::try_new(
        b"crit".to_vec(),
        0x99AA_BBCC,
        F32Bits::from_bits(0x3F80_0000),
        F32Bits::from_bits(0x7FC1_2345),
    )
    .unwrap();
    let expected = SmsgDamageCalcLog::try_new(
        Guid::new(0x0102_0304_0506_0708),
        Guid::new(0x8877_6655_4433_2211),
        0x1122_3344,
        0x5566_7788,
        vec![entry],
    )
    .unwrap();
    let decoded = SmsgDamageCalcLog::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgDamageCalcLog::decode_body);
}

#[test]
fn damage_calc_log_obeys_native_string_buffer_capacity() {
    let maximum_text = vec![b'x'; DamageCalcLogEntry::MAX_TEXT_CONTENT_LEN];
    assert!(
        DamageCalcLogEntry::try_new(
            maximum_text,
            0,
            F32Bits::from_bits(0),
            F32Bits::from_bits(0),
        )
        .is_ok()
    );
    assert!(matches!(
        DamageCalcLogEntry::try_new(
            vec![b'x'; DamageCalcLogEntry::MAX_TEXT_CONTENT_LEN + 1],
            0,
            F32Bits::from_bits(0),
            F32Bits::from_bits(0),
        ),
        Err(CombatLogError::LengthLimit { .. })
    ));
    assert!(matches!(
        DamageCalcLogEntry::try_new(vec![0], 0, F32Bits::from_bits(0), F32Bits::from_bits(0),),
        Err(CombatLogError::EmbeddedNul { .. })
    ));

    let bytes = fixture(include_str!(
        "fixtures/spec_032/damage-calc-log-max-text.hex"
    ));
    let decoded = SmsgDamageCalcLog::decode_body(&bytes).unwrap();
    assert_eq!(
        decoded.entries()[0].text(),
        b"abcdefghijklmnopqrstuvwxyz123"
    );
    assert_eq!(decoded.entries()[0].selector(), 0x99AA_BBCC);
    let constructed_entry = DamageCalcLogEntry::try_new(
        b"abcdefghijklmnopqrstuvwxyz123".to_vec(),
        0x99AA_BBCC,
        F32Bits::from_bits(0x7FC1_2345),
        F32Bits::from_bits(0x8000_0000),
    )
    .unwrap();
    let constructed = SmsgDamageCalcLog::try_new(
        Guid::new(0),
        Guid::new(0),
        0x1122_3344,
        0x5566_7788,
        vec![constructed_entry],
    )
    .unwrap();
    assert_eq!(constructed.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(constructed.encode_body().unwrap(), bytes);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgDamageCalcLog::decode_body);

    let over_capacity = fixture(include_str!(
        "fixtures/spec_032/damage-calc-log-capacity-overflow.hex"
    ));
    assert!(matches!(
        SmsgDamageCalcLog::decode_body(&over_capacity),
        Err(CombatLogError::Read(ReadError::MissingTerminator {
            offset: 28
        }))
    ));

    let mut bytes = fixture(include_str!("fixtures/spec_032/damage-calc-log.hex"));
    bytes.truncate(28);
    bytes.splice(24..28, i32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgDamageCalcLog::decode_body(&bytes),
        Err(CombatLogError::Read(ReadError::Truncated { .. }))
    ));
}

#[test]
fn damage_calc_log_preserves_nonpositive_native_count_and_prefix_boundary() {
    let bytes = fixture(include_str!(
        "fixtures/spec_032/damage-calc-log-negative-count.hex"
    ));
    let decoded = SmsgDamageCalcLog::decode_body(&bytes).unwrap();
    assert_eq!(decoded.entry_count(), -1);
    assert_eq!(decoded.entries(), []);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(is_truncated(
            &SmsgDamageCalcLog::decode_body(bytes.get(..end).unwrap()).unwrap_err()
        ));
    }

    let mut suffixed = bytes.clone();
    suffixed.extend_from_slice(&[0xA5, 0x5A]);
    assert!(matches!(
        SmsgDamageCalcLog::decode_body(&suffixed),
        Err(CombatLogError::Read(ReadError::TrailingBytes { .. }))
    ));
    let (prefix, consumed) = SmsgDamageCalcLog::decode_body_prefix(&suffixed).unwrap();
    assert_eq!(consumed, bytes.len());
    assert_eq!(prefix, decoded);
}

#[test]
fn counted_spell_logs_accept_zero_records() {
    let dispel_bytes = fixture(include_str!("fixtures/spec_032/spell-dispel-log-empty.hex"));
    let dispel =
        SmsgSpellDispelLog::try_new(Guid::new(0), Guid::new(0), 0x1122_3344, 0xFE, Vec::new())
            .unwrap();
    assert_eq!(
        SmsgSpellDispelLog::decode_body(&dispel_bytes).unwrap(),
        dispel
    );
    assert_eq!(dispel.encode_body().unwrap(), dispel_bytes);

    let steal_bytes = fixture(include_str!("fixtures/spec_032/spell-steal-log-empty.hex"));
    let steal =
        SmsgSpellStealLog::try_new(Guid::new(0), Guid::new(0), 0x1020_3040, 0x91, Vec::new())
            .unwrap();
    assert_eq!(SmsgSpellStealLog::decode_body(&steal_bytes).unwrap(), steal);
    assert_eq!(steal.encode_body().unwrap(), steal_bytes);
}

#[test]
fn counted_log_decoders_accept_zero_count_literals() {
    let bytes = fixture(include_str!("fixtures/spec_032/combat-log-14f-empty.hex"));
    let expected =
        CombatLog14f::try_new(Guid::new(0), Guid::new(0), 0x1122_3344, 0xA5, Vec::new()).unwrap();
    let decoded = CombatLog14f::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, CombatLog14f::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_032/spell-log-miss-empty.hex"));
    let expected = SmsgSpellLogMiss::try_new(SpellLogMissFields {
        spell_id: 0x1122_3344,
        caster: Guid::new(0x0102_0304_0506_0708),
        unknown1: 0xFE,
        targets: Vec::new(),
    })
    .unwrap();
    let decoded = SmsgSpellLogMiss::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgSpellLogMiss::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_032/threat-update-empty.hex"));
    let expected = SmsgThreatUpdate::try_new(Guid::new(0), Vec::new()).unwrap();
    let decoded = SmsgThreatUpdate::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgThreatUpdate::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_032/highest-threat-update-empty.hex"
    ));
    let expected =
        SmsgHighestThreatUpdate::try_new(Guid::new(0), Guid::new(0), Vec::new()).unwrap();
    let decoded = SmsgHighestThreatUpdate::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgHighestThreatUpdate::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_032/combat-log-multiple-empty.hex"
    ));
    let expected = SmsgCombatLogMultiple::new(0, 0x1122_3344, Vec::new()).unwrap();
    let decoded = SmsgCombatLogMultiple::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgCombatLogMultiple::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_032/spell-log-execute-empty.hex"
    ));
    let expected = SmsgSpellLogExecute::try_new(Guid::new(0), 0x1122_3344, Vec::new()).unwrap();
    let decoded = SmsgSpellLogExecute::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgSpellLogExecute::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_032/spell-log-execute-zero-targets.hex"
    ));
    let expected = SmsgSpellLogExecute::try_new(
        Guid::new(0),
        0x1122_3344,
        vec![SpellExecuteLog::try_new(SpellExecuteLog::POWER_DRAIN, Vec::new()).unwrap()],
    )
    .unwrap();
    let decoded = SmsgSpellLogExecute::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgSpellLogExecute::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_032/periodic-aura-zero-count.hex"
    ));
    let expected =
        SmsgPeriodicAuraLog::try_new(Guid::new(0), Guid::new(0), 0x1122_3344, Vec::new()).unwrap();
    let decoded = SmsgPeriodicAuraLog::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgPeriodicAuraLog::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_032/damage-calc-log-zero-count.hex"
    ));
    let expected = SmsgDamageCalcLog::try_new(
        Guid::new(0),
        Guid::new(0),
        0x1122_3344,
        0x5566_7788,
        Vec::new(),
    )
    .unwrap();
    let decoded = SmsgDamageCalcLog::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_message_boundaries(&bytes, SmsgDamageCalcLog::decode_body);
}

#[test]
fn counted_spell_logs_check_max_count_before_allocating() {
    let mut dispel = fixture(include_str!("fixtures/spec_032/spell-dispel-log.hex"));
    dispel.truncate(13);
    dispel.splice(9..13, u32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgSpellDispelLog::decode_body(&dispel),
        Err(CombatLogError::Read(ReadError::Truncated { .. }))
    ));

    let mut steal = fixture(include_str!("fixtures/spec_032/spell-steal-log.hex"));
    steal.truncate(27);
    steal.splice(23..27, u32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgSpellStealLog::decode_body(&steal),
        Err(CombatLogError::Read(ReadError::Truncated { .. }))
    ));
}

proptest! {
    #[test]
    fn arbitrary_spell_heal_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgSpellHealLog::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellHealLog::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_spell_energize_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgSpellEnergizeLog::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellEnergizeLog::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_enchantment_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgEnchantmentLog::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgEnchantmentLog::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_party_kill_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgPartyKillLog::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len(), encoded.len());
            prop_assert_eq!(SmsgPartyKillLog::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_spell_log_miss_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgSpellLogMiss::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellLogMiss::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_damage_shield_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgSpellDamageShield::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len(), encoded.len());
            prop_assert_eq!(SmsgSpellDamageShield::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_spell_immune_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgSpellOrDamageImmune::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len(), encoded.len());
            prop_assert_eq!(SmsgSpellOrDamageImmune::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_spell_instakill_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgSpellInstakillLog::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len(), encoded.len());
            prop_assert_eq!(SmsgSpellInstakillLog::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_combat_log_14f_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = CombatLog14f::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(CombatLog14f::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_highest_threat_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgHighestThreatUpdate::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgHighestThreatUpdate::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_threat_remove_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgThreatRemove::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgThreatRemove::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_threat_clear_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgThreatClear::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len(), encoded.len());
            prop_assert_eq!(SmsgThreatClear::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_non_melee_damage_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgSpellNonMeleeDamageLog::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellNonMeleeDamageLog::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_threat_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgThreatUpdate::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgThreatUpdate::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_spell_execute_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgSpellLogExecute::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellLogExecute::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_periodic_aura_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgPeriodicAuraLog::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgPeriodicAuraLog::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_dispel_log_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgSpellDispelLog::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellDispelLog::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_spell_steal_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgSpellStealLog::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellStealLog::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_dispel_failed_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgDispelFailed::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgDispelFailed::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_damage_calc_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgDamageCalcLog::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgDamageCalcLog::decode_body(&encoded).unwrap(), value);
        }
    }

    #[test]
    fn arbitrary_combat_event_failed_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgCombatEventFailed::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgCombatEventFailed::decode_body(&encoded).unwrap(), value);
        }
    }
}

#[test]
fn combat_log_multiple_matches_literal_batch_and_preserves_unparsed_suffix() {
    let bytes = fixture(include_str!("fixtures/spec_032/combat-log-multiple.hex"));
    let decoded = SmsgCombatLogMultiple::decode_body(&bytes).unwrap();
    for end in 0..bytes.len() {
        assert!(is_truncated(
            &SmsgCombatLogMultiple::decode_body(bytes.get(..end).unwrap()).unwrap_err()
        ));
    }
    assert_eq!(decoded.record_count(), 2);
    assert_eq!(decoded.raw_header_word(), 0x40);
    assert_eq!(decoded.records().len(), 2);
    assert_eq!(decoded.records()[0].raw_record_word(), 0x10);
    assert_eq!(decoded.records()[0].payload().opcode(), 0x0151);
    assert_eq!(decoded.records()[1].raw_record_word(), 0x22);
    assert_eq!(decoded.records()[1].payload().opcode(), 0xDEAD_BEEF);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);

    let mut with_suffix = bytes.clone();
    with_suffix.extend_from_slice(&[0xA5, 0x5A]);
    assert!(matches!(
        SmsgCombatLogMultiple::decode_body(&with_suffix),
        Err(CombatLogError::Read(ReadError::TrailingBytes { .. }))
    ));
    let (prefix, consumed) = SmsgCombatLogMultiple::decode_body_prefix(&with_suffix).unwrap();
    assert_eq!(consumed, bytes.len());
    assert_eq!(prefix, decoded);
}

#[test]
fn combat_log_multiple_uses_shared_cursor_not_wrapping_length_difference() {
    let cases: [(u32, &str); 9] = [
        (0x014F, include_str!("fixtures/spec_032/combat-log-14f.hex")),
        (0x0150, include_str!("fixtures/spec_032/spell-heal-log.hex")),
        (
            0x0151,
            include_str!("fixtures/spec_032/spell-energize-log.hex"),
        ),
        (
            0x024B,
            include_str!("fixtures/spec_032/spell-log-miss-multi.hex"),
        ),
        (
            0x024C,
            include_str!("fixtures/spec_032/spell-log-execute.hex"),
        ),
        (
            0x024E,
            include_str!("fixtures/spec_032/periodic-aura-log.hex"),
        ),
        (
            0x0250,
            include_str!("fixtures/spec_032/non-melee-no-extension.hex"),
        ),
        (
            0x027B,
            include_str!("fixtures/spec_032/spell-dispel-log.hex"),
        ),
        (
            0x0333,
            include_str!("fixtures/spec_032/spell-steal-log.hex"),
        ),
    ];

    for (opcode, payload_text) in cases {
        let payload = fixture(payload_text);
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&1_i32.to_le_bytes());
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes.extend_from_slice(&u32::MAX.to_le_bytes());
        bytes.extend_from_slice(&opcode.to_le_bytes());
        bytes.extend_from_slice(&payload);

        let decoded = SmsgCombatLogMultiple::decode_body(&bytes).unwrap();
        assert_eq!(decoded.raw_header_word(), 0, "opcode {opcode:#06x}");
        assert_eq!(
            decoded.records()[0].raw_record_word(),
            u32::MAX,
            "opcode {opcode:#06x}"
        );
        assert_eq!(decoded.records().len(), 1, "opcode {opcode:#06x}");
        assert_eq!(
            decoded.records()[0].payload().opcode(),
            opcode,
            "opcode {opcode:#06x}"
        );
        assert_eq!(
            decoded.encoded_body_len().unwrap(),
            bytes.len(),
            "opcode {opcode:#06x}"
        );
        assert_eq!(
            decoded.encode_body().unwrap(),
            bytes,
            "opcode {opcode:#06x}"
        );
    }
}

#[test]
fn combat_log_default_dispatch_slot_consumes_no_nested_payload() {
    let bytes = fixture(include_str!(
        "fixtures/spec_032/combat-log-default-selector.hex"
    ));
    let decoded = SmsgCombatLogMultiple::decode_body(&bytes).unwrap();
    assert_eq!(decoded.records().len(), 1);
    assert!(matches!(
        decoded.records()[0].payload(),
        CombatLogMultiplePayload::UnknownNoPayload { opcode: 0x024D }
    ));
    assert_eq!(decoded.encode_body().unwrap(), bytes);
}

#[test]
fn native_14f_payload_matches_literal_counted_layout() {
    let bytes = fixture(include_str!("fixtures/spec_032/combat-log-14f.hex"));
    let decoded = CombatLog14f::decode_body(&bytes).unwrap();
    assert_eq!(decoded.first_guid(), Guid::new(0x11));
    assert_eq!(decoded.second_guid(), Guid::new(0x22));
    assert_eq!(decoded.raw_word(), 0x3344_5566);
    assert_eq!(decoded.raw_octet(), 0xA5);
    assert_eq!(decoded.entries().len(), 2);
    assert_eq!(
        decoded.entries()[0],
        CombatLog14fEntry::new(0x7788_99AA, 0xBB)
    );
    assert_eq!(
        decoded.entries()[1],
        CombatLog14fEntry::new(0xCCDD_EEFF, 0xDD)
    );
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    for end in 0..bytes.len() {
        assert!(is_truncated(
            &CombatLog14f::decode_body(bytes.get(..end).unwrap()).unwrap_err()
        ));
    }
}

#[test]
fn native_14f_count_is_checked_before_allocation() {
    let mut bytes = fixture(include_str!("fixtures/spec_032/combat-log-14f.hex"));
    bytes.splice(9..13, u32::MAX.to_le_bytes());
    assert!(matches!(
        CombatLog14f::decode_body(&bytes),
        Err(CombatLogError::Read(ReadError::Truncated { .. })
            | CombatLogError::LengthOverflow { .. })
    ));
}

#[test]
fn combat_log_multiple_rejects_impossible_counts_and_untyped_known_opcodes() {
    let mut huge_count = Vec::new();
    huge_count.extend_from_slice(&i32::MAX.to_le_bytes());
    huge_count.extend_from_slice(&0_u32.to_le_bytes());
    assert!(matches!(
        SmsgCombatLogMultiple::decode_body(&huge_count),
        Err(CombatLogError::Read(ReadError::Truncated { .. }))
    ));

    let no_records =
        SmsgCombatLogMultiple::decode_body(&[0xFF, 0xFF, 0xFF, 0xFF, 0x11, 0x22, 0x33, 0x44])
            .unwrap();
    assert_eq!(no_records.record_count(), -1);
    assert_eq!(no_records.records(), []);
    assert_eq!(
        no_records.encode_body().unwrap(),
        [0xFF, 0xFF, 0xFF, 0xFF, 0x11, 0x22, 0x33, 0x44]
    );

    let untyped_known = CombatLogMultipleRecord::new(
        0,
        CombatLogMultiplePayload::UnknownNoPayload { opcode: 0x0151 },
    );
    assert!(matches!(
        SmsgCombatLogMultiple::new(1, 0, vec![untyped_known]),
        Err(CombatLogError::MissingNestedPayload { opcode: 0x0151 })
    ));
}

proptest! {
    #[test]
    fn arbitrary_combat_log_multiple_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgCombatLogMultiple::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgCombatLogMultiple::decode_body(&encoded).unwrap(), value);
        }
    }
}
