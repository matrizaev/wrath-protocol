//! SPEC-033 provisional SPEC-070 initial-spell body regressions.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::world::messages::spellbook::{
    CooldownSpell, InitialSpell, SmsgInitialSpells, SmsgInitialSpellsFields, SpellbookError,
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

#[expect(
    clippy::unwrap_used,
    reason = "fixture boundary checks use their explicit byte lengths"
)]
fn assert_boundaries(bytes: &[u8]) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            matches!(
                SmsgInitialSpells::decode_body(prefix),
                Err(SpellbookError::Read(ReadError::Truncated { .. }))
            ),
            "prefix {end}"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        SmsgInitialSpells::decode_body(&trailing),
        Err(SpellbookError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn opcode_and_server_direction_are_fixed() {
    assert_eq!(SmsgInitialSpells::OPCODE, 0x012A);
}

#[test]
fn independent_literals_cover_empty_single_and_multiple_record_lists() {
    let cases = [
        (
            "both lists empty",
            include_str!("fixtures/spec_033/initial-spells-empty.hex"),
            SmsgInitialSpellsFields {
                unknown: 0xFE,
                initial_spells: vec![],
                cooldowns: vec![],
            },
        ),
        (
            "one spell and one cooldown",
            include_str!("fixtures/spec_033/initial-spells-one-each.hex"),
            SmsgInitialSpellsFields {
                unknown: 0xA5,
                initial_spells: vec![InitialSpell {
                    spell_id: 0x1122_3344,
                    unknown: 0xABCD,
                }],
                cooldowns: vec![CooldownSpell {
                    spell_id: 0x5566_7788,
                    item_id: 0x9ABC,
                    spell_category: 0xDEF0,
                    cooldown: 0x0102_0304,
                    category_cooldown: 0x8000_0009,
                }],
            },
        ),
        (
            "two spells and no cooldowns",
            include_str!("fixtures/spec_033/initial-spells-two-no-cooldowns.hex"),
            SmsgInitialSpellsFields {
                unknown: 0x7D,
                initial_spells: vec![
                    InitialSpell {
                        spell_id: 0x1020_3040,
                        unknown: 0xABCD,
                    },
                    InitialSpell {
                        spell_id: 0xFFEE_DDCC,
                        unknown: 0x55AA,
                    },
                ],
                cooldowns: vec![],
            },
        ),
        (
            "no spells and two cooldowns",
            include_str!("fixtures/spec_033/initial-spells-no-spells-two-cooldowns.hex"),
            SmsgInitialSpellsFields {
                unknown: 0xFE,
                initial_spells: vec![],
                cooldowns: vec![
                    CooldownSpell {
                        spell_id: 0x0102_0304,
                        item_id: 0x0506,
                        spell_category: 0x0708,
                        cooldown: 0x090A_0B0C,
                        category_cooldown: 0x8000_0000,
                    },
                    CooldownSpell {
                        spell_id: 0xAABB_CCDD,
                        item_id: 0x1122,
                        spell_category: 0x3344,
                        cooldown: 0x5566_7788,
                        category_cooldown: 0x99AA_BBCC,
                    },
                ],
            },
        ),
    ];

    for (label, literal, fields) in cases {
        let bytes = fixture(literal);
        let expected = SmsgInitialSpells::try_new(fields).unwrap();
        let decoded = SmsgInitialSpells::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_boundaries(&bytes);
    }
}

#[test]
fn infeasible_wire_counts_fail_before_record_allocation() {
    let cases = [
        (
            "spell records cannot fit before cooldown count",
            vec![0, 0xFF, 0xFF, 0, 0],
        ),
        ("cooldown record cannot fit", vec![0, 0, 0, 1, 0]),
    ];
    for (label, bytes) in cases {
        assert!(
            matches!(
                SmsgInitialSpells::decode_body(&bytes),
                Err(SpellbookError::Read(ReadError::Truncated { .. }))
            ),
            "{label}"
        );
    }
}

#[test]
fn count_width_accepts_u16_max_and_rejects_max_plus_one() {
    let count = usize::from(u16::MAX);
    let fields = SmsgInitialSpellsFields {
        unknown: 0x5A,
        initial_spells: vec![
            InitialSpell {
                spell_id: 0x1122_3344,
                unknown: 0x5566,
            };
            count
        ],
        cooldowns: vec![
            CooldownSpell {
                spell_id: 0x7788_99AA,
                item_id: 0xBBCC,
                spell_category: 0xDDEE,
                cooldown: 0x0102_0304,
                category_cooldown: 0x8000_0000,
            };
            count
        ],
    };
    let value = SmsgInitialSpells::try_new(fields).unwrap();
    let expected_length = 5 + count * 22;
    assert_eq!(value.encoded_body_len().unwrap(), expected_length);
    let bytes = value.encode_body().unwrap();
    assert_eq!(bytes.len(), expected_length);
    assert_eq!(bytes.get(1..3), Some(&[0xFF, 0xFF][..]));
    let cooldown_count_offset = 3 + count * 6;
    assert_eq!(
        bytes.get(cooldown_count_offset..cooldown_count_offset + 2),
        Some(&[0xFF, 0xFF][..])
    );
    assert_eq!(SmsgInitialSpells::decode_body(&bytes).unwrap(), value);

    let over_count = count.checked_add(1).unwrap();
    let too_many_spells = SmsgInitialSpellsFields {
        unknown: 0,
        initial_spells: vec![
            InitialSpell {
                spell_id: 0,
                unknown: 0,
            };
            over_count
        ],
        cooldowns: vec![],
    };
    assert!(matches!(
        SmsgInitialSpells::try_new(too_many_spells),
        Err(SpellbookError::CountOverflow {
            field: "initial spells",
            count,
        }) if count == over_count
    ));

    let too_many_cooldowns = SmsgInitialSpellsFields {
        unknown: 0,
        initial_spells: vec![],
        cooldowns: vec![
            CooldownSpell {
                spell_id: 0,
                item_id: 0,
                spell_category: 0,
                cooldown: 0,
                category_cooldown: 0,
            };
            over_count
        ],
    };
    assert!(matches!(
        SmsgInitialSpells::try_new(too_many_cooldowns),
        Err(SpellbookError::CountOverflow {
            field: "cooldowns",
            count,
        }) if count == over_count
    ));
}

proptest! {
    #[test]
    fn arbitrary_initial_spells_bodies_remain_bounded(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..2048)) {
        if let Ok(value) = SmsgInitialSpells::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(value.encoded_body_len().unwrap(), encoded.len());
            prop_assert_eq!(SmsgInitialSpells::decode_body(&encoded).unwrap(), value);
        }
    }
}
