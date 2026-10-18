//! SPEC-032 provisional SPEC-070 non-melee damage-log regressions.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PrimitiveError};
use wrath_protocol::world::messages::combat_log::{
    CombatLogError, DamageLogDebug, SmsgSpellNonMeleeDamageLog, SmsgSpellNonMeleeDamageLogFields,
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
        CombatLogError::Read(ReadError::Truncated { .. })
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
) -> SmsgSpellNonMeleeDamageLogFields {
    SmsgSpellNonMeleeDamageLogFields {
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

proptest! {
    #[test]
    fn arbitrary_non_melee_damage_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..256)) {
        if let Ok(value) = SmsgSpellNonMeleeDamageLog::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgSpellNonMeleeDamageLog::decode_body(&encoded).unwrap(), value);
        }
    }
}
