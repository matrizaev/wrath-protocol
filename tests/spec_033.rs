//! SPEC-033 initial-spell and partial spellbook codec regressions.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::world::messages::spellbook::{
    CooldownSpell, InitialSpell, InitialSpellsFields, SmsgInitialSpells, SpellbookError,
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

fn fixture_rows(text: &str) -> Vec<Vec<u8>> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(fixture)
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
fn spellbook_opcodes_match_catalogue_and_directional_widths() {
    use wrath_protocol::world::messages::spellbook::{
        CmsgLearnPreviewTalents, CmsgLearnPreviewTalentsPet, CmsgLearnTalent, CmsgSkillBuyRank,
        CmsgSkillBuyStep, CmsgTalentWipeConfirmClient, CmsgUnlearnSkill, SmsgInspectTalent,
        SmsgLearnedSpell, SmsgRemovedSpell, SmsgSendUnlearnSpells, SmsgSetProficiency,
        SmsgSupercededSpell, SmsgTalentWipeConfirmServer, SmsgTalentsInfo,
    };

    let client_opcodes: [u32; 7] = [
        CmsgUnlearnSkill::OPCODE,
        CmsgSkillBuyStep::OPCODE,
        CmsgSkillBuyRank::OPCODE,
        CmsgLearnTalent::OPCODE,
        CmsgTalentWipeConfirmClient::OPCODE,
        CmsgLearnPreviewTalents::OPCODE,
        CmsgLearnPreviewTalentsPet::OPCODE,
    ];
    assert_eq!(
        client_opcodes,
        [0x0202, 0x021F, 0x0220, 0x0251, 0x02AA, 0x04C1, 0x04C2]
    );

    let server_opcodes: [u16; 9] = [
        SmsgSetProficiency::OPCODE,
        SmsgInitialSpells::OPCODE,
        SmsgLearnedSpell::OPCODE,
        SmsgSupercededSpell::OPCODE,
        SmsgRemovedSpell::OPCODE,
        SmsgTalentWipeConfirmServer::OPCODE,
        SmsgInspectTalent::OPCODE,
        SmsgSendUnlearnSpells::OPCODE,
        SmsgTalentsInfo::OPCODE,
    ];
    assert_eq!(
        server_opcodes,
        [
            0x0127, 0x012A, 0x012B, 0x012C, 0x0203, 0x02AA, 0x03F4, 0x041E, 0x04C0,
        ]
    );
}

#[test]
fn independent_literals_cover_empty_single_and_multiple_record_lists() {
    let cases = [
        (
            "both lists empty",
            include_str!("fixtures/spec_033/initial-spells-empty.hex"),
            InitialSpellsFields {
                unknown: 0xFE,
                initial_spells: vec![],
                cooldowns: vec![],
            },
        ),
        (
            "one spell and one cooldown",
            include_str!("fixtures/spec_033/initial-spells-one-each.hex"),
            InitialSpellsFields {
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
            InitialSpellsFields {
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
            InitialSpellsFields {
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
        assert_eq!(expected.encoded_body_len().unwrap(), bytes.len(), "{label}");
        assert_eq!(expected.encode_body().unwrap(), bytes, "{label}");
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
    let fields = InitialSpellsFields {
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
    let too_many_spells = InitialSpellsFields {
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
            ..
        }) if count == over_count
    ));

    let too_many_cooldowns = InitialSpellsFields {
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
            ..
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

#[expect(
    clippy::unwrap_used,
    reason = "fixture boundary checks use explicitly bounded slices"
)]
fn assert_body_boundaries<T>(bytes: &[u8], decode: impl Fn(&[u8]) -> Result<T, SpellbookError>) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(decode(prefix).is_err(), "prefix {end}");
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(decode(&trailing).is_err(), "trailing byte");
}

#[test]
fn superceded_spell_wire_order_is_superseded_then_replacement_regression() {
    use wrath_protocol::world::messages::spell_cast::SpellId;
    use wrath_protocol::world::messages::spellbook::SmsgSupercededSpell;

    let superseded = SpellId::new(0x1122_3344);
    let replacement = SpellId::new(0xAABB_CCDD);
    let bytes = fixture(include_str!("fixtures/spec_033/superceded-spell.hex"));
    let expected_bytes = [0x44, 0x33, 0x22, 0x11, 0xDD, 0xCC, 0xBB, 0xAA];
    let expected = SmsgSupercededSpell::new(superseded, replacement);

    assert_eq!(bytes.as_slice(), expected_bytes);
    let decoded = SmsgSupercededSpell::decode_body(&bytes).unwrap();
    assert_eq!(decoded.old_spell(), superseded);
    assert_eq!(decoded.new_spell(), replacement);
    assert_eq!(expected.encoded_body_len(), expected_bytes.len());
    assert_eq!(expected.encode_body().unwrap(), expected_bytes);
    assert_body_boundaries(&expected_bytes, SmsgSupercededSpell::decode_body);
}

#[test]
fn independent_fixed_spellbook_fixtures_match_both_codec_directions() {
    use wrath_protocol::types::Guid;
    use wrath_protocol::world::messages::spell_cast::SpellId;
    use wrath_protocol::world::messages::spellbook::{
        CmsgLearnTalent, CmsgTalentWipeConfirmClient, CmsgUnlearnSkill, SkillId, SmsgLearnedSpell,
        SmsgRemovedSpell, SmsgSendUnlearnSpells, SmsgSetProficiency, SmsgSupercededSpell,
        SmsgTalentWipeConfirmServer, TalentId,
    };

    let proficiency = fixture(include_str!("fixtures/spec_033/set-proficiency.hex"));
    let expected_proficiency = SmsgSetProficiency::new(7, 0xDEAD_BEEF);
    let decoded = SmsgSetProficiency::decode_body(&proficiency).unwrap();
    assert_eq!(decoded, expected_proficiency);
    assert_eq!(expected_proficiency.encoded_body_len(), proficiency.len());
    assert_eq!(expected_proficiency.encode_body().unwrap(), proficiency);
    assert_body_boundaries(&proficiency, SmsgSetProficiency::decode_body);

    let learned = fixture(include_str!("fixtures/spec_033/learned-spell.hex"));
    let expected_learned = SmsgLearnedSpell::new(SpellId::new(0x1122_3344), 0xABCD);
    let decoded = SmsgLearnedSpell::decode_body(&learned).unwrap();
    assert_eq!(decoded, expected_learned);
    assert_eq!(expected_learned.encoded_body_len(), learned.len());
    assert_eq!(expected_learned.encode_body().unwrap(), learned);
    assert_body_boundaries(&learned, SmsgLearnedSpell::decode_body);

    let superceded = fixture(include_str!("fixtures/spec_033/superceded-spell.hex"));
    let expected_superceded =
        SmsgSupercededSpell::new(SpellId::new(0x1122_3344), SpellId::new(0xAABB_CCDD));
    let decoded = SmsgSupercededSpell::decode_body(&superceded).unwrap();
    assert_eq!(decoded, expected_superceded);
    assert_eq!(expected_superceded.encode_body().unwrap(), superceded);
    assert_body_boundaries(&superceded, SmsgSupercededSpell::decode_body);

    let unlearn_skill = fixture(include_str!("fixtures/spec_033/unlearn-skill.hex"));
    let expected_unlearn_skill = CmsgUnlearnSkill::new(SkillId::new(0x1122_3344));
    let decoded = CmsgUnlearnSkill::decode_body(&unlearn_skill).unwrap();
    assert_eq!(decoded, expected_unlearn_skill);
    assert_eq!(expected_unlearn_skill.encode_body().unwrap(), unlearn_skill);
    assert_body_boundaries(&unlearn_skill, CmsgUnlearnSkill::decode_body);

    let removed = fixture(include_str!("fixtures/spec_033/removed-spell.hex"));
    let expected_removed = SmsgRemovedSpell::new(SpellId::new(0x1122_3344));
    let decoded = SmsgRemovedSpell::decode_body(&removed).unwrap();
    assert_eq!(decoded, expected_removed);
    assert_eq!(expected_removed.encode_body().unwrap(), removed);
    assert_body_boundaries(&removed, SmsgRemovedSpell::decode_body);

    let learn_talent = fixture(include_str!("fixtures/spec_033/learn-talent.hex"));
    let expected_learn_talent = CmsgLearnTalent::new(TalentId::new(0x1122_3344), 0xA1B2_C3D4);
    let decoded = CmsgLearnTalent::decode_body(&learn_talent).unwrap();
    assert_eq!(decoded, expected_learn_talent);
    assert_eq!(expected_learn_talent.encode_body().unwrap(), learn_talent);
    assert_body_boundaries(&learn_talent, CmsgLearnTalent::decode_body);

    let client_wipe = fixture(include_str!("fixtures/spec_033/talent-wipe-client.hex"));
    let expected_client_wipe = CmsgTalentWipeConfirmClient::new(Guid::new(0x1122_3344_5566_7788));
    let decoded = CmsgTalentWipeConfirmClient::decode_body(&client_wipe).unwrap();
    assert_eq!(decoded, expected_client_wipe);
    assert_eq!(expected_client_wipe.encode_body().unwrap(), client_wipe);
    assert_body_boundaries(&client_wipe, CmsgTalentWipeConfirmClient::decode_body);

    let server_wipe = fixture(include_str!("fixtures/spec_033/talent-wipe-server.hex"));
    let expected_server_wipe =
        SmsgTalentWipeConfirmServer::new(Guid::new(0x1122_3344_5566_7788), 0xAABB_CCDD);
    let decoded = SmsgTalentWipeConfirmServer::decode_body(&server_wipe).unwrap();
    assert_eq!(decoded, expected_server_wipe);
    assert_eq!(expected_server_wipe.encode_body().unwrap(), server_wipe);
    assert_body_boundaries(&server_wipe, SmsgTalentWipeConfirmServer::decode_body);

    let unlearn_spells = fixture(include_str!("fixtures/spec_033/send-unlearn-spells.hex"));
    let expected_unlearn_spells =
        SmsgSendUnlearnSpells::try_new(vec![SpellId::new(0x0102_0304), SpellId::new(0xAABB_CCDD)])
            .unwrap();
    let decoded = SmsgSendUnlearnSpells::decode_body(&unlearn_spells).unwrap();
    assert_eq!(decoded, expected_unlearn_spells);
    assert_eq!(
        expected_unlearn_spells.encoded_body_len().unwrap(),
        unlearn_spells.len()
    );
    assert_eq!(
        expected_unlearn_spells.encode_body().unwrap(),
        unlearn_spells
    );
    assert_body_boundaries(&unlearn_spells, SmsgSendUnlearnSpells::decode_body);
}

#[test]
fn proficiency_preserves_class_byte_outside_generated_item_class_enum() {
    use wrath_protocol::world::messages::spellbook::SmsgSetProficiency;

    let bytes = fixture(include_str!(
        "fixtures/spec_033/set-proficiency-unknown-class.hex"
    ));
    let expected = SmsgSetProficiency::new(u8::MAX, 0x0403_0201);
    let decoded = SmsgSetProficiency::decode_body(&bytes).unwrap();

    assert_eq!(decoded, expected);
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_body_boundaries(&bytes, SmsgSetProficiency::decode_body);
}

#[test]
fn independent_native_skill_buy_fixtures_preserve_count_and_pair_order() {
    use wrath_protocol::world::messages::spellbook::{
        CmsgSkillBuyRank, CmsgSkillBuyStep, SkillBuyRankEntry, SkillId,
    };

    let step = fixture(include_str!("fixtures/spec_033/skill-buy-step.hex"));
    let expected_step = CmsgSkillBuyStep::new(SkillId::new(0x1122_3344));
    let decoded = CmsgSkillBuyStep::decode_body(&step).unwrap();
    assert_eq!(decoded, expected_step);
    assert_eq!(expected_step.encode_body().unwrap(), step);
    assert_body_boundaries(&step, CmsgSkillBuyStep::decode_body);

    let rank = fixture(include_str!("fixtures/spec_033/skill-buy-rank.hex"));
    let expected_rank = CmsgSkillBuyRank::try_new(vec![
        SkillBuyRankEntry {
            skill: SkillId::new(0x1122_3344),
            rank: 0x5566_7788,
        },
        SkillBuyRankEntry {
            skill: SkillId::new(0xAABB_CCDD),
            rank: 0x0102_0304,
        },
    ])
    .unwrap();
    let decoded = CmsgSkillBuyRank::decode_body(&rank).unwrap();
    assert_eq!(decoded, expected_rank);
    assert_eq!(expected_rank.encoded_body_len().unwrap(), rank.len());
    assert_eq!(expected_rank.encode_body().unwrap(), rank);
    assert_body_boundaries(&rank, CmsgSkillBuyRank::decode_body);
}

#[test]
fn independent_player_and_pet_preview_fixtures_keep_full_guid_and_raw_ranks() {
    use wrath_protocol::types::Guid;
    use wrath_protocol::world::messages::spellbook::{
        CmsgLearnPreviewTalents, CmsgLearnPreviewTalentsPet, PreviewTalent, TalentId,
    };

    let player = fixture(include_str!("fixtures/spec_033/preview-talents-player.hex"));
    let expected = [
        PreviewTalent {
            talent: TalentId::new(0x1122_3344),
            rank: 1,
        },
        PreviewTalent {
            talent: TalentId::new(0xAABB_CCDD),
            rank: 2,
        },
    ];
    let expected_player = CmsgLearnPreviewTalents::try_new(expected.to_vec()).unwrap();
    let decoded = CmsgLearnPreviewTalents::decode_body(&player).unwrap();
    assert_eq!(decoded, expected_player);
    assert_eq!(expected_player.encoded_body_len().unwrap(), player.len());
    assert_eq!(expected_player.encode_body().unwrap(), player);
    assert_body_boundaries(&player, CmsgLearnPreviewTalents::decode_body);

    let pet = fixture(include_str!("fixtures/spec_033/preview-talents-pet.hex"));
    let expected_pet =
        CmsgLearnPreviewTalentsPet::try_new(Guid::new(0x1122_3344_5566_7788), expected.to_vec())
            .unwrap();
    let decoded = CmsgLearnPreviewTalentsPet::decode_body(&pet).unwrap();
    assert_eq!(decoded, expected_pet);
    assert_eq!(expected_pet.encoded_body_len().unwrap(), pet.len());
    assert_eq!(expected_pet.encode_body().unwrap(), pet);
    assert_body_boundaries(&pet, CmsgLearnPreviewTalentsPet::decode_body);
}

#[test]
fn independent_empty_count_fixtures_cover_variable_list_boundaries() {
    use wrath_protocol::types::Guid;
    use wrath_protocol::world::messages::spellbook::{
        CmsgLearnPreviewTalents, CmsgLearnPreviewTalentsPet, CmsgSkillBuyRank,
        SmsgSendUnlearnSpells, SmsgTalentsInfo, TalentInfoData, TalentInfoSpec, TalentInfoType,
    };

    let rank = fixture(include_str!("fixtures/spec_033/skill-buy-rank-empty.hex"));
    let expected_rank = CmsgSkillBuyRank::try_new(vec![]).unwrap();
    let decoded = CmsgSkillBuyRank::decode_body(&rank).unwrap();
    assert_eq!(decoded, expected_rank);
    assert_eq!(expected_rank.encode_body().unwrap(), rank);
    assert_body_boundaries(&rank, CmsgSkillBuyRank::decode_body);

    let spells = fixture(include_str!(
        "fixtures/spec_033/send-unlearn-spells-empty.hex"
    ));
    let expected_spells = SmsgSendUnlearnSpells::try_new(vec![]).unwrap();
    let decoded = SmsgSendUnlearnSpells::decode_body(&spells).unwrap();
    assert_eq!(decoded, expected_spells);
    assert_eq!(expected_spells.encode_body().unwrap(), spells);
    assert_body_boundaries(&spells, SmsgSendUnlearnSpells::decode_body);

    let player_preview = fixture(include_str!(
        "fixtures/spec_033/preview-talents-player-empty.hex"
    ));
    let expected_player_preview = CmsgLearnPreviewTalents::try_new(vec![]).unwrap();
    let decoded = CmsgLearnPreviewTalents::decode_body(&player_preview).unwrap();
    assert_eq!(decoded, expected_player_preview);
    assert_eq!(
        expected_player_preview.encode_body().unwrap(),
        player_preview
    );
    assert_body_boundaries(&player_preview, CmsgLearnPreviewTalents::decode_body);

    let pet_preview = fixture(include_str!(
        "fixtures/spec_033/preview-talents-pet-empty.hex"
    ));
    let expected_pet_preview =
        CmsgLearnPreviewTalentsPet::try_new(Guid::new(0x1122_3344_5566_7788), vec![]).unwrap();
    let decoded = CmsgLearnPreviewTalentsPet::decode_body(&pet_preview).unwrap();
    assert_eq!(decoded, expected_pet_preview);
    assert_eq!(expected_pet_preview.encode_body().unwrap(), pet_preview);
    assert_body_boundaries(&pet_preview, CmsgLearnPreviewTalentsPet::decode_body);

    let player = fixture(include_str!(
        "fixtures/spec_033/talents-info-player-empty.hex"
    ));
    let expected_player = SmsgTalentsInfo::try_new(
        TalentInfoType::PLAYER,
        0x1122_3344,
        TalentInfoData::Player {
            active_spec: 1,
            specs: vec![],
        },
    )
    .unwrap();
    let decoded = SmsgTalentsInfo::decode_body(&player).unwrap();
    assert_eq!(decoded, expected_player);
    assert_eq!(expected_player.encode_body().unwrap(), player);
    assert_body_boundaries(&player, SmsgTalentsInfo::decode_body);

    let player_empty_spec = fixture(include_str!(
        "fixtures/spec_033/talents-info-player-empty-spec.hex"
    ));
    let expected_player_empty_spec = SmsgTalentsInfo::try_new(
        TalentInfoType::PLAYER,
        0x1122_3344,
        TalentInfoData::Player {
            active_spec: 0,
            specs: vec![TalentInfoSpec::default()],
        },
    )
    .unwrap();
    let decoded = SmsgTalentsInfo::decode_body(&player_empty_spec).unwrap();
    assert_eq!(decoded, expected_player_empty_spec);
    assert_eq!(
        expected_player_empty_spec.encode_body().unwrap(),
        player_empty_spec
    );
    assert_body_boundaries(&player_empty_spec, SmsgTalentsInfo::decode_body);

    let pet = fixture(include_str!("fixtures/spec_033/talents-info-pet-empty.hex"));
    let expected_pet = SmsgTalentsInfo::try_new(
        TalentInfoType::PET,
        0x1122_3344,
        TalentInfoData::Pet { talents: vec![] },
    )
    .unwrap();
    let decoded = SmsgTalentsInfo::decode_body(&pet).unwrap();
    assert_eq!(decoded, expected_pet);
    assert_eq!(expected_pet.encode_body().unwrap(), pet);
    assert_body_boundaries(&pet, SmsgTalentsInfo::decode_body);
}

#[test]
fn player_and_pet_talent_info_fixtures_cover_both_conditional_layouts() {
    use wrath_protocol::world::messages::spellbook::{
        InspectTalent, SmsgTalentsInfo, TalentId, TalentInfoData, TalentInfoSpec, TalentInfoType,
    };

    let player = fixture(include_str!("fixtures/spec_033/talents-info-player.hex"));
    let expected_player = SmsgTalentsInfo::try_new(
        TalentInfoType::PLAYER,
        0x1122_3344,
        TalentInfoData::Player {
            active_spec: 1,
            specs: vec![
                TalentInfoSpec {
                    talents: vec![InspectTalent {
                        talent: TalentId::new(0x1122_3344),
                        max_rank: 3,
                    }],
                    glyphs: vec![2, 4],
                },
                TalentInfoSpec {
                    talents: vec![InspectTalent {
                        talent: TalentId::new(0xAABB_CCDD),
                        max_rank: 1,
                    }],
                    glyphs: vec![5],
                },
            ],
        },
    )
    .unwrap();
    let decoded = SmsgTalentsInfo::decode_body(&player).unwrap();
    assert_eq!(decoded, expected_player);
    assert_eq!(expected_player.encoded_body_len().unwrap(), player.len());
    assert_eq!(expected_player.encode_body().unwrap(), player);
    assert_body_boundaries(&player, SmsgTalentsInfo::decode_body);

    let pet = fixture(include_str!("fixtures/spec_033/talents-info-pet.hex"));
    let expected_pet = SmsgTalentsInfo::try_new(
        TalentInfoType::PET,
        0xAABB_CCDD,
        TalentInfoData::Pet {
            talents: vec![
                InspectTalent {
                    talent: TalentId::new(0x1122_3344),
                    max_rank: 4,
                },
                InspectTalent {
                    talent: TalentId::new(0xAABB_CCDD),
                    max_rank: 2,
                },
            ],
        },
    )
    .unwrap();
    let decoded = SmsgTalentsInfo::decode_body(&pet).unwrap();
    assert_eq!(decoded, expected_pet);
    assert_eq!(expected_pet.encoded_body_len().unwrap(), pet.len());
    assert_eq!(expected_pet.encode_body().unwrap(), pet);
    assert_body_boundaries(&pet, SmsgTalentsInfo::decode_body);
}

#[test]
fn talent_selector_unknown_nonzero_value_and_infeasible_counts_are_preserved_or_rejected() {
    use wrath_protocol::world::messages::spellbook::{
        CmsgLearnPreviewTalents, CmsgSkillBuyRank, InspectTalent, SmsgSendUnlearnSpells,
        SmsgTalentsInfo, TalentId, TalentInfoData, TalentInfoType,
    };

    let unknown_selector = fixture(include_str!(
        "fixtures/spec_033/talents-info-pet-unknown-selector.hex"
    ));
    let expected_unknown_selector = SmsgTalentsInfo::try_new(
        TalentInfoType::new(0x80),
        0xAABB_CCDD,
        TalentInfoData::Pet {
            talents: vec![
                InspectTalent {
                    talent: TalentId::new(0x1122_3344),
                    max_rank: 4,
                },
                InspectTalent {
                    talent: TalentId::new(0xAABB_CCDD),
                    max_rank: 2,
                },
            ],
        },
    )
    .unwrap();
    let decoded = SmsgTalentsInfo::decode_body(&unknown_selector).unwrap();
    assert_eq!(decoded, expected_unknown_selector);
    assert_eq!(
        expected_unknown_selector.encode_body().unwrap(),
        unknown_selector
    );
    assert_body_boundaries(&unknown_selector, SmsgTalentsInfo::decode_body);

    let unknown_nonzero = SmsgTalentsInfo::try_new(
        TalentInfoType::new(0x80),
        0,
        TalentInfoData::Pet {
            talents: vec![InspectTalent {
                talent: TalentId::new(u32::MAX),
                max_rank: u8::MAX,
            }],
        },
    )
    .unwrap();
    assert_eq!(unknown_nonzero.talent_type().value(), 0x80);

    let impossible_count = [0xFF, 0xFF, 0xFF, 0xFF];
    let infeasible_cases = [
        (
            "unlearn list",
            SmsgSendUnlearnSpells::decode_body(&impossible_count).is_err(),
        ),
        (
            "skill-buy list",
            CmsgSkillBuyRank::decode_body(&impossible_count).is_err(),
        ),
        (
            "preview list",
            CmsgLearnPreviewTalents::decode_body(&impossible_count).is_err(),
        ),
    ];
    for (label, rejected) in infeasible_cases {
        assert!(rejected, "{label}");
    }
}

#[test]
fn u8_talent_counts_accept_maximum_and_reject_maximum_plus_one() {
    use wrath_protocol::world::messages::spellbook::{
        InspectTalent, SmsgTalentsInfo, SpellbookError, TalentId, TalentInfoData, TalentInfoType,
    };

    let talents = vec![
        InspectTalent {
            talent: TalentId::new(0x1122_3344),
            max_rank: 0xFE,
        };
        usize::from(u8::MAX)
    ];
    let valid = SmsgTalentsInfo::try_new(
        TalentInfoType::PET,
        0x8000_0000,
        TalentInfoData::Pet { talents },
    )
    .unwrap();
    assert_eq!(
        valid.encoded_body_len().unwrap(),
        5 + 1 + usize::from(u8::MAX) * 5
    );
    let bytes = valid.encode_body().unwrap();
    assert_eq!(bytes.len(), valid.encoded_body_len().unwrap());
    assert_eq!(SmsgTalentsInfo::decode_body(&bytes).unwrap(), valid);

    let too_many = vec![
        InspectTalent {
            talent: TalentId::new(0),
            max_rank: 0,
        };
        usize::from(u8::MAX) + 1
    ];
    assert!(matches!(
        SmsgTalentsInfo::try_new(
            TalentInfoType::PET,
            0,
            TalentInfoData::Pet { talents: too_many },
        ),
        Err(SpellbookError::CountOverflow {
            field: "pet talent-info talents",
            count: 256,
            maximum: 255,
        })
    ));
}

#[test]
fn player_talent_info_u8_counts_accept_maximum_and_reject_maximum_plus_one() {
    use wrath_protocol::world::messages::spellbook::{
        SmsgTalentsInfo, SpellbookError, TalentInfoData, TalentInfoSpec, TalentInfoType,
    };

    let maximum_specs = vec![TalentInfoSpec::default(); usize::from(u8::MAX)];
    let valid_specs = SmsgTalentsInfo::try_new(
        TalentInfoType::PLAYER,
        0,
        TalentInfoData::Player {
            active_spec: 0xFE,
            specs: maximum_specs,
        },
    )
    .unwrap();
    let specs_bytes = valid_specs.encode_body().unwrap();
    assert_eq!(specs_bytes.len(), 7 + usize::from(u8::MAX) * 2);
    assert_eq!(
        SmsgTalentsInfo::decode_body(&specs_bytes).unwrap(),
        valid_specs
    );

    let too_many_specs = vec![TalentInfoSpec::default(); usize::from(u8::MAX) + 1];
    assert!(matches!(
        SmsgTalentsInfo::try_new(
            TalentInfoType::PLAYER,
            0,
            TalentInfoData::Player {
                active_spec: 0,
                specs: too_many_specs,
            },
        ),
        Err(SpellbookError::CountOverflow {
            field: "talent-info specs",
            count: 256,
            maximum: 255,
        })
    ));
}

#[test]
fn player_talent_info_nested_record_counts_accept_maximum_and_reject_maximum_plus_one() {
    use wrath_protocol::world::messages::spellbook::{
        InspectTalent, SmsgTalentsInfo, SpellbookError, TalentId, TalentInfoData, TalentInfoSpec,
        TalentInfoType,
    };

    let maximum_nested_spec = TalentInfoSpec {
        talents: vec![
            InspectTalent {
                talent: TalentId::new(0xAABB_CCDD),
                max_rank: u8::MAX,
            };
            usize::from(u8::MAX)
        ],
        glyphs: vec![u16::MAX; usize::from(u8::MAX)],
    };
    let valid_nested = SmsgTalentsInfo::try_new(
        TalentInfoType::PLAYER,
        0,
        TalentInfoData::Player {
            active_spec: 0,
            specs: vec![maximum_nested_spec],
        },
    )
    .unwrap();
    let nested_bytes = valid_nested.encode_body().unwrap();
    assert_eq!(nested_bytes.len(), 7 + 2 + 255 * 5 + 255 * 2);
    assert_eq!(nested_bytes.get(7), Some(&u8::MAX));
    assert_eq!(nested_bytes.get(1283), Some(&u8::MAX));
    assert_eq!(
        SmsgTalentsInfo::decode_body(&nested_bytes).unwrap(),
        valid_nested
    );

    let too_many_nested_talents = TalentInfoSpec {
        talents: vec![
            InspectTalent {
                talent: TalentId::new(0),
                max_rank: 0,
            };
            usize::from(u8::MAX) + 1
        ],
        glyphs: vec![],
    };
    assert!(matches!(
        SmsgTalentsInfo::try_new(
            TalentInfoType::PLAYER,
            0,
            TalentInfoData::Player {
                active_spec: 0,
                specs: vec![too_many_nested_talents],
            },
        ),
        Err(SpellbookError::CountOverflow {
            field: "talent-info talents",
            count: 256,
            maximum: 255,
        })
    ));

    let too_many_glyphs = TalentInfoSpec {
        talents: vec![],
        glyphs: vec![u16::MAX; usize::from(u8::MAX) + 1],
    };
    assert!(matches!(
        SmsgTalentsInfo::try_new(
            TalentInfoType::PLAYER,
            0,
            TalentInfoData::Player {
                active_spec: 0,
                specs: vec![too_many_glyphs],
            },
        ),
        Err(SpellbookError::CountOverflow {
            field: "talent-info glyphs",
            count: 256,
            maximum: 255,
        })
    ));
}

#[test]
fn player_talent_info_nested_counts_are_feasible_before_allocation() {
    use wrath_protocol::world::messages::spellbook::{SmsgTalentsInfo, SpellbookError};

    let cases = [
        ("spec minimum records", vec![0, 0, 0, 0, 0, 0xFF, 0]),
        ("nested talent records", vec![0, 0, 0, 0, 0, 1, 0, 0xFF, 0]),
        ("nested glyph records", vec![0, 0, 0, 0, 0, 1, 0, 0, 0xFF]),
    ];
    for (label, bytes) in cases {
        assert!(
            matches!(
                SmsgTalentsInfo::decode_body(&bytes),
                Err(SpellbookError::Read(_))
            ),
            "{label}"
        );
    }
}

#[test]
fn inspect_talent_literals_cover_nested_glyphs_and_sparse_gear_masks() {
    use wrath_protocol::types::Guid;
    use wrath_protocol::world::messages::spellbook::{
        InspectTalent, InspectTalentGear, InspectTalentGearSet, InspectTalentSpec,
        SmsgInspectTalent, SpellbookError, TalentId,
    };

    let empty = fixture(include_str!("fixtures/spec_033/inspect-talent-empty.hex"));
    let empty_gear = InspectTalentGearSet::try_new(0, [None; 19]).unwrap();
    let expected_empty =
        SmsgInspectTalent::try_new(Guid::new(0), 0, 0, vec![], empty_gear).unwrap();
    let decoded_empty = SmsgInspectTalent::decode_body(&empty).unwrap();
    assert_eq!(decoded_empty, expected_empty);
    assert_eq!(expected_empty.encoded_body_len().unwrap(), empty.len());
    assert_eq!(expected_empty.encode_body().unwrap(), empty);
    assert_body_boundaries(&empty, SmsgInspectTalent::decode_body);

    let multiple = fixture(include_str!(
        "fixtures/spec_033/inspect-talent-multiple.hex"
    ));
    let mut first_enchantments = [None; 16];
    first_enchantments[0] = Some(0x0102);
    first_enchantments[2] = Some(0xA0B0);
    first_enchantments[15] = Some(0xCAFE);
    let first_gear = InspectTalentGear::new(
        0x1122_3344,
        first_enchantments,
        0xFFFE,
        Guid::new(0x1234_5678),
        0xDEAD_BEEF,
    );
    let second_gear = InspectTalentGear::new(0xAABB_CCDD, [None; 16], 1, Guid::new(0), 0x1020_3040);
    let mut slots = [None; 19];
    slots[0] = Some(first_gear);
    slots[18] = Some(second_gear);
    let gear = InspectTalentGearSet::try_new(0x8004_0001, slots).unwrap();
    let expected = SmsgInspectTalent::try_new(
        Guid::new(0x1122_3344_5566_7788),
        0x0102_0304,
        1,
        vec![
            InspectTalentSpec {
                talents: vec![
                    InspectTalent {
                        talent: TalentId::new(0x1122_3344),
                        max_rank: 3,
                    },
                    InspectTalent {
                        talent: TalentId::new(0xAABB_CCDD),
                        max_rank: 4,
                    },
                ],
                glyphs: vec![0x1234, 0xABCD],
            },
            InspectTalentSpec {
                talents: vec![InspectTalent {
                    talent: TalentId::new(0x5566_7788),
                    max_rank: 5,
                }],
                glyphs: vec![0x3344],
            },
        ],
        gear,
    )
    .unwrap();
    let decoded = SmsgInspectTalent::decode_body(&multiple).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.gear().raw_slot_mask(), 0x8004_0001);
    assert_eq!(decoded.gear().slots()[0], Some(first_gear));
    assert_eq!(decoded.gear().slots()[18], Some(second_gear));
    assert_eq!(expected.encoded_body_len().unwrap(), multiple.len());
    assert_eq!(expected.encode_body().unwrap(), multiple);
    assert_body_boundaries(&multiple, SmsgInspectTalent::decode_body);

    assert!(matches!(
        InspectTalentGearSet::try_new(1, [None; 19]),
        Err(SpellbookError::MaskMismatch {
            raw_mask: 1,
            expected_mask: 0,
            ..
        })
    ));
}

#[test]
fn inspect_talent_mask_mismatch_reports_full_raw_mask() {
    use wrath_protocol::world::messages::spellbook::{InspectTalentGearSet, SpellbookError};

    assert!(matches!(
        InspectTalentGearSet::try_new(0x8000_0001, [None; 19]),
        Err(SpellbookError::MaskMismatch {
            raw_mask: 0x8000_0001,
            expected_mask: 0,
            ..
        })
    ));
}

#[test]
fn inspect_talent_enchantment_mask_preserves_all_selected_values() {
    use wrath_protocol::types::Guid;
    use wrath_protocol::world::messages::spellbook::{
        InspectTalentGear, InspectTalentGearSet, SmsgInspectTalent,
    };

    let all_enchants = fixture(include_str!(
        "fixtures/spec_033/inspect-talent-enchant-mask.hex"
    ));
    let expected_enchantments = [
        Some(0x1000),
        Some(0x1001),
        Some(0x1002),
        Some(0x1003),
        Some(0x1004),
        Some(0x1005),
        Some(0x1006),
        Some(0x1007),
        Some(0x1008),
        Some(0x1009),
        Some(0x100A),
        Some(0x100B),
        Some(0x100C),
        Some(0x100D),
        Some(0x100E),
        Some(0x100F),
    ];
    let all_enchant_gear = InspectTalentGear::new(
        0x0102_0304,
        expected_enchantments,
        u16::MAX,
        Guid::new(0),
        0xAABB_CCDD,
    );
    let mut all_enchant_slots = [None; 19];
    all_enchant_slots[0] = Some(all_enchant_gear);
    let expected = SmsgInspectTalent::try_new(
        Guid::new(0),
        0,
        0,
        vec![],
        InspectTalentGearSet::try_new(1, all_enchant_slots).unwrap(),
    )
    .unwrap();
    let decoded = SmsgInspectTalent::decode_body(&all_enchants).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(
        decoded.gear().slots()[0].unwrap().enchantments(),
        &expected_enchantments
    );
    assert_eq!(expected.encode_body().unwrap(), all_enchants);
    assert_body_boundaries(&all_enchants, SmsgInspectTalent::decode_body);
}

#[test]
fn inspect_talent_gear_mask_covers_each_native_slot_bit_independently() {
    use wrath_protocol::types::Guid;
    use wrath_protocol::world::messages::spellbook::{
        InspectTalentGear, InspectTalentGearSet, SmsgInspectTalent,
    };

    let slot_masks = [
        0x0000_0001,
        0x0000_0002,
        0x0000_0004,
        0x0000_0008,
        0x0000_0010,
        0x0000_0020,
        0x0000_0040,
        0x0000_0080,
        0x0000_0100,
        0x0000_0200,
        0x0000_0400,
        0x0000_0800,
        0x0000_1000,
        0x0000_2000,
        0x0000_4000,
        0x0000_8000,
        0x0001_0000,
        0x0002_0000,
        0x0004_0000,
    ];
    let bodies = fixture_rows(include_str!(
        "fixtures/spec_033/inspect-talent-gear-slot-masks.hex"
    ));
    assert_eq!(bodies.len(), slot_masks.len());

    let gear = InspectTalentGear::new(0x1122_3344, [None; 16], 0x5566, Guid::new(0), 0x7788_99AA);
    for (slot, (raw_mask, bytes)) in slot_masks.iter().copied().zip(&bodies).enumerate() {
        let mut slots = [None; 19];
        slots[slot] = Some(gear);
        let expected = SmsgInspectTalent::try_new(
            Guid::new(0),
            0x0102_0304,
            0,
            vec![],
            InspectTalentGearSet::try_new(raw_mask, slots).unwrap(),
        )
        .unwrap();
        let decoded = SmsgInspectTalent::decode_body(bytes).unwrap();
        assert_eq!(decoded, expected, "gear slot {slot}");
        assert_eq!(expected.encode_body().unwrap(), *bytes, "gear slot {slot}");
        assert_body_boundaries(bytes, SmsgInspectTalent::decode_body);
    }
}

#[test]
fn inspect_talent_u8_counts_accept_maximum_and_reject_maximum_plus_one() {
    use wrath_protocol::types::Guid;
    use wrath_protocol::world::messages::spellbook::{
        InspectTalent, InspectTalentGearSet, InspectTalentSpec, SmsgInspectTalent, SpellbookError,
        TalentId,
    };

    let gear = InspectTalentGearSet::try_new(0, [None; 19]).unwrap();
    let maximum_specs = vec![InspectTalentSpec::default(); usize::from(u8::MAX)];
    let valid = SmsgInspectTalent::try_new(Guid::new(0), 0, u8::MAX, maximum_specs, gear).unwrap();
    let bytes = valid.encode_body().unwrap();
    assert_eq!(bytes.len(), 1 + 6 + 2 * usize::from(u8::MAX) + 4);
    assert_eq!(SmsgInspectTalent::decode_body(&bytes).unwrap(), valid);

    let too_many_specs = vec![InspectTalentSpec::default(); usize::from(u8::MAX) + 1];
    assert!(matches!(
        SmsgInspectTalent::try_new(
            Guid::new(0),
            0,
            0,
            too_many_specs,
            InspectTalentGearSet::try_new(0, [None; 19]).unwrap(),
        ),
        Err(SpellbookError::CountOverflow {
            field: "inspect talent specs",
            count: 256,
            maximum: 255,
        })
    ));

    let maximum_nested = InspectTalentSpec {
        talents: vec![
            InspectTalent {
                talent: TalentId::new(u32::MAX),
                max_rank: u8::MAX,
            };
            usize::from(u8::MAX)
        ],
        glyphs: vec![u16::MAX; usize::from(u8::MAX)],
    };
    let valid_nested = SmsgInspectTalent::try_new(
        Guid::new(0),
        0,
        0,
        vec![maximum_nested],
        InspectTalentGearSet::try_new(0, [None; 19]).unwrap(),
    )
    .unwrap();
    let nested_bytes = valid_nested.encode_body().unwrap();
    assert_eq!(
        SmsgInspectTalent::decode_body(&nested_bytes).unwrap(),
        valid_nested
    );

    let too_many_talents = InspectTalentSpec {
        talents: vec![
            InspectTalent {
                talent: TalentId::new(0),
                max_rank: 0,
            };
            usize::from(u8::MAX) + 1
        ],
        glyphs: vec![],
    };
    assert!(matches!(
        SmsgInspectTalent::try_new(
            Guid::new(0),
            0,
            0,
            vec![too_many_talents],
            InspectTalentGearSet::try_new(0, [None; 19]).unwrap(),
        ),
        Err(SpellbookError::CountOverflow {
            field: "talent-info talents",
            count: 256,
            maximum: 255,
        })
    ));

    let too_many_glyphs = InspectTalentSpec {
        talents: vec![],
        glyphs: vec![u16::MAX; usize::from(u8::MAX) + 1],
    };
    assert!(matches!(
        SmsgInspectTalent::try_new(
            Guid::new(0),
            0,
            0,
            vec![too_many_glyphs],
            InspectTalentGearSet::try_new(0, [None; 19]).unwrap(),
        ),
        Err(SpellbookError::CountOverflow {
            field: "talent-info glyphs",
            count: 256,
            maximum: 255,
        })
    ));
}

proptest! {
    #[test]
    fn arbitrary_new_spellbook_bodies_do_not_escape_checked_decode(bytes in collection::vec(proptest::prelude::any::<u8>(), 0..2048)) {
        use wrath_protocol::world::messages::spellbook::{
            CmsgLearnPreviewTalents, CmsgLearnPreviewTalentsPet, CmsgLearnTalent, CmsgSkillBuyRank,
            CmsgSkillBuyStep, CmsgTalentWipeConfirmClient, CmsgUnlearnSkill, SmsgLearnedSpell,
            SmsgRemovedSpell, SmsgTalentWipeConfirmServer, SmsgInspectTalent, SmsgSendUnlearnSpells,
            SmsgSetProficiency, SmsgSupercededSpell, SmsgTalentsInfo,
        };

        if let Ok(value) = SmsgSetProficiency::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len());
            prop_assert_eq!(SmsgSetProficiency::decode_body(&body).unwrap(), value);
        }
        if let Ok(value) = SmsgLearnedSpell::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len());
            prop_assert_eq!(SmsgLearnedSpell::decode_body(&body).unwrap(), value);
        }
        if let Ok(value) = SmsgSupercededSpell::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len());
            prop_assert_eq!(SmsgSupercededSpell::decode_body(&body).unwrap(), value);
        }
        if let Ok(value) = CmsgUnlearnSkill::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len());
            prop_assert_eq!(CmsgUnlearnSkill::decode_body(&body).unwrap(), value);
        }
        if let Ok(value) = SmsgRemovedSpell::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len());
            prop_assert_eq!(SmsgRemovedSpell::decode_body(&body).unwrap(), value);
        }
        if let Ok(value) = CmsgSkillBuyStep::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len());
            prop_assert_eq!(CmsgSkillBuyStep::decode_body(&body).unwrap(), value);
        }
        if let Ok(value) = CmsgLearnTalent::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len());
            prop_assert_eq!(CmsgLearnTalent::decode_body(&body).unwrap(), value);
        }
        if let Ok(value) = CmsgTalentWipeConfirmClient::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len());
            prop_assert_eq!(CmsgTalentWipeConfirmClient::decode_body(&body).unwrap(), value);
        }
        if let Ok(value) = SmsgTalentWipeConfirmServer::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len());
            prop_assert_eq!(SmsgTalentWipeConfirmServer::decode_body(&body).unwrap(), value);
        }

        if let Ok(value) = CmsgLearnPreviewTalents::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len().unwrap());
            prop_assert_eq!(CmsgLearnPreviewTalents::decode_body(&body).is_ok(), true);
        }
        if let Ok(value) = CmsgLearnPreviewTalentsPet::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len().unwrap());
            prop_assert_eq!(CmsgLearnPreviewTalentsPet::decode_body(&body).is_ok(), true);
        }
        if let Ok(value) = CmsgSkillBuyRank::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len().unwrap());
            prop_assert_eq!(CmsgSkillBuyRank::decode_body(&body).is_ok(), true);
        }
        if let Ok(value) = SmsgSendUnlearnSpells::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len().unwrap());
            prop_assert_eq!(SmsgSendUnlearnSpells::decode_body(&body).is_ok(), true);
        }
        if let Ok(value) = SmsgTalentsInfo::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len().unwrap());
            prop_assert_eq!(SmsgTalentsInfo::decode_body(&body).unwrap(), value);
        }
        if let Ok(value) = SmsgInspectTalent::decode_body(&bytes) {
            let body = value.encode_body().unwrap();
            prop_assert_eq!(body.len(), value.encoded_body_len().unwrap());
            prop_assert_eq!(SmsgInspectTalent::decode_body(&body).unwrap(), value);
        }
    }
}
