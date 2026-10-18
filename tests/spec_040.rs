//! SPEC-040 provisional SPEC-070 quest-message regressions.

use proptest::{collection, prop_assert_eq, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PrimitiveError, Vector2, WireCString};
use wrath_protocol::world::messages::quest::{
    CmsgQuestQuery, CmsgQuestgiverAcceptQuest, CmsgQuestgiverChooseReward,
    CmsgQuestgiverCompleteQuest, CmsgQuestgiverHello, CmsgQuestgiverQueryQuest,
    CmsgQuestgiverRequestReward, CmsgQuestgiverStatusQuery, QuestDetailsEmote, QuestError,
    QuestGiverReward, QuestItemRequirement, QuestItemReward, QuestListEntry, QuestObjective,
    QuestOfferEmote, SmsgQuestQueryResponse, SmsgQuestUpdateAddKill, SmsgQuestUpdateComplete,
    SmsgQuestgiverOfferReward, SmsgQuestgiverQuestComplete, SmsgQuestgiverQuestDetails,
    SmsgQuestgiverQuestList, SmsgQuestgiverStatus,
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

fn is_incomplete(error: &QuestError) -> bool {
    matches!(
        error,
        QuestError::Read(ReadError::Truncated { .. })
            | QuestError::CountInfeasible { .. }
            | QuestError::Primitive(PrimitiveError::Read(
                ReadError::Truncated { .. } | ReadError::MissingTerminator { .. }
            ))
    )
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture string literals are checked for NUL exclusion by constructor"
)]
fn wire_string(bytes: &[u8]) -> WireCString {
    WireCString::try_from_bytes(bytes).unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture prefix slices are bounded by their explicit lengths"
)]
fn assert_quest_query_boundaries(bytes: &[u8]) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            SmsgQuestQueryResponse::decode_body(prefix).is_err_and(|error| is_incomplete(&error)),
            "prefix {end}"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        SmsgQuestQueryResponse::decode_body(&trailing),
        Err(QuestError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture prefix slices are bounded by their explicit lengths"
)]
fn assert_fixed_boundaries<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, QuestError>) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            decode(prefix).is_err_and(|error| is_incomplete(&error)),
            "prefix {end}"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(matches!(
        decode(&trailing),
        Err(QuestError::Read(ReadError::TrailingBytes { .. }))
    ));
}

#[test]
fn fixed_quest_requests_match_independent_literals() {
    let bytes = fixture(include_str!("fixtures/spec_040/quest-query-request.hex"));
    let expected = CmsgQuestQuery {
        quest_id: 0x1234_5678,
    };
    let decoded = CmsgQuestQuery::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestQuery::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-status-query.hex"
    ));
    let expected = CmsgQuestgiverStatusQuery {
        guid: Guid::new(0x1122_3344_5566_7788),
    };
    let decoded = CmsgQuestgiverStatusQuery::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestgiverStatusQuery::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_040/questgiver-hello.hex"));
    let expected = CmsgQuestgiverHello {
        guid: Guid::new(0x8877_6655_4433_2211),
    };
    let decoded = CmsgQuestgiverHello::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestgiverHello::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-query-quest-raw-byte.hex"
    ));
    let expected = CmsgQuestgiverQueryQuest {
        guid: Guid::new(0x0102_0304_0506_0708),
        quest_id: 0xA1B2_C3D4,
        unknown: 0xFE,
    };
    let decoded = CmsgQuestgiverQueryQuest::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestgiverQueryQuest::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-accept-raw-word.hex"
    ));
    let expected = CmsgQuestgiverAcceptQuest {
        guid: Guid::new(0x0102_0304_0506_0708),
        quest_id: 0x1122_3344,
        unknown: 0xDEAD_BEEF,
    };
    let decoded = CmsgQuestgiverAcceptQuest::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestgiverAcceptQuest::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-complete-request.hex"
    ));
    let expected = CmsgQuestgiverCompleteQuest {
        guid: Guid::new(0x1122_3344_5566_7788),
        quest_id: 0x5566_7788,
    };
    let decoded = CmsgQuestgiverCompleteQuest::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestgiverCompleteQuest::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-request-reward.hex"
    ));
    let expected = CmsgQuestgiverRequestReward {
        guid: Guid::new(0x8877_6655_4433_2211),
        quest_id: 0xA1B2_C3D4,
    };
    let decoded = CmsgQuestgiverRequestReward::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestgiverRequestReward::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-choose-reward-raw-index.hex"
    ));
    let expected = CmsgQuestgiverChooseReward {
        guid: Guid::new(0x0102_0304_0506_0708),
        quest_id: 0x1122_3344,
        reward: u32::MAX,
    };
    let decoded = CmsgQuestgiverChooseReward::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, CmsgQuestgiverChooseReward::decode_body);
}

#[test]
fn fixed_quest_result_literals_match_native_widths() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-status-raw-byte.hex"
    ));
    let expected = SmsgQuestgiverStatus {
        guid: Guid::new(0x1122_3344_5566_7788),
        status: 0xFE,
    };
    let decoded = SmsgQuestgiverStatus::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverStatus::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-quest-complete-rewards.hex"
    ));
    let expected = SmsgQuestgiverQuestComplete {
        quest_id: 0x0102_0304,
        experience_reward: 0x5566_7788,
        money_reward: 0x99AA_BBCC,
        honor_reward: 0x8000_0000,
        talent_reward: 0x1122_3344,
        arena_point_reward: 1,
    };
    let decoded = SmsgQuestgiverQuestComplete::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverQuestComplete::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_040/quest-update-complete.hex"));
    let expected = SmsgQuestUpdateComplete {
        quest_id: 0x1234_5678,
    };
    let decoded = SmsgQuestUpdateComplete::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestUpdateComplete::decode_body);

    let bytes = fixture(include_str!("fixtures/spec_040/quest-update-add-kill.hex"));
    let expected = SmsgQuestUpdateAddKill {
        quest_id: 0x0102_0304,
        creature_id: 0x1122_3344,
        kill_count: 2,
        required_kill_count: 5,
        guid: Guid::new(0x1122_3344_5566_7788),
    };
    let decoded = SmsgQuestUpdateAddKill::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestUpdateAddKill::decode_body);
}

#[test]
fn questgiver_list_literal_covers_empty_and_counted_variable_entries() {
    let bytes = fixture(include_str!("fixtures/spec_040/questgiver-list-empty.hex"));
    let empty = SmsgQuestgiverQuestList {
        npc_guid: Guid::new(0x1122_3344_5566_7788),
        title: wire_string(b"Quest menu"),
        emote_delay: 0x1122_3344,
        emote: 0x5566_7788,
        entries: Vec::new(),
    };
    let decoded = SmsgQuestgiverQuestList::decode_body(&bytes).unwrap();
    assert_eq!(decoded, empty);
    assert_eq!(empty.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(empty.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverQuestList::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-list-two-entries.hex"
    ));
    let two = SmsgQuestgiverQuestList {
        npc_guid: Guid::new(0x0102_0304_0506_0708),
        title: wire_string(b"Menu\xFF"),
        emote_delay: 0x1111_1111,
        emote: 0x2222_2222,
        entries: vec![
            QuestListEntry {
                quest_id: 0x1000_0001,
                icon: 1,
                level: u32::MAX,
                flags: 0x8000_0000,
                repeatable: 0xFE,
                title: wire_string(b"First"),
            },
            QuestListEntry {
                quest_id: 2,
                icon: 3,
                level: 4,
                flags: 5,
                repeatable: 0,
                title: wire_string(b""),
            },
        ],
    };
    let decoded = SmsgQuestgiverQuestList::decode_body(&bytes).unwrap();
    assert_eq!(decoded, two);
    assert_eq!(two.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(two.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverQuestList::decode_body);

    let mut infeasible = bytes;
    infeasible.truncate(23);
    if let Some(count) = infeasible.last_mut() {
        *count = u8::MAX;
    }
    assert!(matches!(
        SmsgQuestgiverQuestList::decode_body(&infeasible),
        Err(QuestError::CountInfeasible {
            field: "quest-menu entries",
            count: 255,
            ..
        })
    ));
}

#[test]
fn questgiver_list_accepts_maximum_u8_entry_count() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-list-count-255-empty-entries.hex"
    ));
    assert_eq!(bytes.len(), 4608);
    assert_eq!(bytes.get(17), Some(&u8::MAX));

    let entry = QuestListEntry {
        quest_id: 0,
        icon: 0,
        level: 0,
        flags: 0,
        repeatable: 0,
        title: wire_string(b""),
    };
    let expected = SmsgQuestgiverQuestList {
        npc_guid: Guid::new(0),
        title: wire_string(b""),
        emote_delay: 0,
        emote: 0,
        entries: vec![entry.clone(); usize::from(u8::MAX)],
    };
    assert_eq!(expected.encoded_body_len().unwrap(), 4608);
    assert_eq!(expected.encode_body().unwrap(), bytes);

    let decoded = SmsgQuestgiverQuestList::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.entries.len(), usize::from(u8::MAX));

    let too_many = SmsgQuestgiverQuestList {
        npc_guid: Guid::new(0),
        title: wire_string(b""),
        emote_delay: 0,
        emote: 0,
        entries: vec![entry; 256],
    };
    assert!(matches!(
        too_many.encoded_body_len(),
        Err(QuestError::CountTooLarge {
            field: "quest-menu entries",
            count: 256,
            maximum: 255,
        })
    ));
    assert!(matches!(
        too_many.encode_body(),
        Err(QuestError::CountTooLarge {
            field: "quest-menu entries",
            count: 256,
            maximum: 255,
        })
    ));
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "explicitly compare every field across empty and populated independent detail fixtures"
)]
fn questgiver_details_empty_and_populated_literals_match_native_shape() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-details-empty.hex"
    ));
    let empty = SmsgQuestgiverQuestDetails {
        guid: Guid::new(0),
        guid2: Guid::new(0),
        quest_id: 0,
        title: wire_string(b""),
        details: wire_string(b""),
        objectives: wire_string(b""),
        auto_finish: false,
        quest_flags: 0,
        suggested_players: 0,
        is_finished: 0,
        choice_item_rewards: Vec::new(),
        item_rewards: Vec::new(),
        money_reward: 0,
        experience_reward: 0,
        honor_reward: 0,
        honor_reward_multiplier: F32Bits::from_bits(0),
        reward_spell: 0,
        casted_spell: 0,
        title_reward: 0,
        talent_reward: 0,
        arena_point_reward: 0,
        unknown2: 0,
        reward_factions: [0; 5],
        reward_reputations: [0; 5],
        reward_reputations_override: [0; 5],
        emotes: Vec::new(),
    };
    let decoded = SmsgQuestgiverQuestDetails::decode_body(&bytes).unwrap();
    assert_eq!(decoded, empty);
    assert_eq!(empty.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(empty.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverQuestDetails::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-details-all-fields.hex"
    ));
    let populated = SmsgQuestgiverQuestDetails {
        guid: Guid::new(0x0102_0304_0506_0708),
        guid2: Guid::new(0xFEDC_BA98_7654_3210),
        quest_id: 0x1122_3344,
        title: wire_string(b"Quest\xFF"),
        details: wire_string(b"Details"),
        objectives: wire_string(b"Obj\x80"),
        auto_finish: true,
        quest_flags: 0x8000_0001,
        suggested_players: u32::MAX,
        is_finished: 0xFE,
        choice_item_rewards: vec![QuestGiverReward {
            item_id: 0xA000_0001,
            item_count: 0xB000_0002,
            display_id: 0xC000_0003,
        }],
        item_rewards: vec![
            QuestGiverReward {
                item_id: 0xD000_0001,
                item_count: 2,
                display_id: 3,
            },
            QuestGiverReward {
                item_id: 0xE000_0001,
                item_count: 2,
                display_id: 3,
            },
        ],
        money_reward: 0x1122_3344,
        experience_reward: 0x2233_4455,
        honor_reward: 0x3344_5566,
        honor_reward_multiplier: F32Bits::from_bits(0x7FC1_2345),
        reward_spell: 0xFEDC_BA98,
        casted_spell: 0x89AB_CDEF,
        title_reward: 0x1020_3040,
        talent_reward: 0x5060_7080,
        arena_point_reward: 0x90A0_B0C0,
        unknown2: u32::MAX,
        reward_factions: [
            0x1100_0001,
            0x1100_0002,
            0x1100_0003,
            0x1100_0004,
            0x1100_0005,
        ],
        reward_reputations: [
            0x2200_0001,
            0x2200_0002,
            0x2200_0003,
            0x2200_0004,
            0x2200_0005,
        ],
        reward_reputations_override: [
            0x3300_0001,
            0x3300_0002,
            0x3300_0003,
            0x3300_0004,
            0x3300_0005,
        ],
        emotes: vec![QuestDetailsEmote {
            emote: 0x0102_0304,
            delay: 0x0506_0708,
        }],
    };
    let decoded = SmsgQuestgiverQuestDetails::decode_body(&bytes).unwrap();
    assert_eq!(decoded, populated);
    assert_eq!(populated.encoded_body_len().unwrap(), 206);
    assert_eq!(populated.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(populated.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverQuestDetails::decode_body);

    let mut invalid_boolean = bytes;
    if let Some(value) = invalid_boolean.get_mut(40) {
        *value = 2;
    }
    assert!(matches!(
        SmsgQuestgiverQuestDetails::decode_body(&invalid_boolean),
        Err(QuestError::InvalidBoolean {
            field: "auto_finish",
            value: 2
        })
    ));

    let mut infeasible = fixture(include_str!(
        "fixtures/spec_040/questgiver-details-empty.hex"
    ));
    infeasible.truncate(37);
    if let Some(count) = infeasible.get_mut(33..37) {
        count.copy_from_slice(&100_u32.to_le_bytes());
    }
    assert!(matches!(
        SmsgQuestgiverQuestDetails::decode_body(&infeasible),
        Err(QuestError::CountInfeasible {
            field: "choice_item_rewards",
            count: 100,
            ..
        })
    ));
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "explicitly compare every field across empty and populated independent offer fixtures"
)]
fn questgiver_offer_empty_and_populated_literals_match_native_shape() {
    let bytes = fixture(include_str!("fixtures/spec_040/questgiver-offer-empty.hex"));
    let empty = SmsgQuestgiverOfferReward {
        npc: Guid::new(0),
        quest_id: 0,
        title: wire_string(b""),
        offer_reward_text: wire_string(b""),
        auto_finish: false,
        flags1: 0,
        suggested_players: 0,
        emotes: Vec::new(),
        choice_item_rewards: Vec::new(),
        item_rewards: Vec::new(),
        money_reward: 0,
        experience_reward: 0,
        honor_reward: 0,
        honor_reward_multiplier: F32Bits::from_bits(0),
        unknown1: 0,
        reward_spell: 0,
        reward_spell_cast: 0,
        title_reward: 0,
        reward_talents: 0,
        reward_arena_points: 0,
        reward_reputation_mask: 0,
        reward_factions: [0; 5],
        reward_reputations: [0; 5],
        reward_reputations_override: [0; 5],
    };
    let decoded = SmsgQuestgiverOfferReward::decode_body(&bytes).unwrap();
    assert_eq!(decoded, empty);
    assert_eq!(empty.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(empty.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverOfferReward::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_040/questgiver-offer-all-fields.hex"
    ));
    let populated = SmsgQuestgiverOfferReward {
        npc: Guid::new(0x1122_3344_5566_7788),
        quest_id: 0x99AA_BBCC,
        title: wire_string(b"Offer\xFF"),
        offer_reward_text: wire_string(b"Text\xFF"),
        auto_finish: true,
        flags1: 0x8000_0000,
        suggested_players: u32::MAX,
        emotes: vec![
            QuestOfferEmote {
                delay: 0x1000_0001,
                emote: 0x2000_0002,
            },
            QuestOfferEmote {
                delay: 0x3000_0003,
                emote: 0x4000_0004,
            },
        ],
        choice_item_rewards: vec![QuestItemRequirement {
            item_id: 0x5000_0001,
            item_count: 2,
            item_display_id: 3,
        }],
        item_rewards: vec![
            QuestItemRequirement {
                item_id: 0x6000_0001,
                item_count: 2,
                item_display_id: 3,
            },
            QuestItemRequirement {
                item_id: 0x7000_0001,
                item_count: 4,
                item_display_id: 5,
            },
        ],
        money_reward: 0x1122_3344,
        experience_reward: 0x2233_4455,
        honor_reward: 0x3344_5566,
        honor_reward_multiplier: F32Bits::from_bits(0x7FC0_00AB),
        unknown1: u32::MAX,
        reward_spell: 0xDEAD_BEEF,
        reward_spell_cast: 0xFEDC_BA98,
        title_reward: 0x1020_3040,
        reward_talents: 0x5060_7080,
        reward_arena_points: 0x90A0_B0C0,
        reward_reputation_mask: 0xF0F1_F2F3,
        reward_factions: [
            0x1100_0001,
            0x1100_0002,
            0x1100_0003,
            0x1100_0004,
            0x1100_0005,
        ],
        reward_reputations: [
            0x2200_0001,
            0x2200_0002,
            0x2200_0003,
            0x2200_0004,
            0x2200_0005,
        ],
        reward_reputations_override: [
            0x3300_0001,
            0x3300_0002,
            0x3300_0003,
            0x3300_0004,
            0x3300_0005,
        ],
    };
    let decoded = SmsgQuestgiverOfferReward::decode_body(&bytes).unwrap();
    assert_eq!(decoded, populated);
    assert_eq!(populated.encoded_body_len().unwrap(), 202);
    assert_eq!(populated.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(populated.encode_body().unwrap(), bytes);
    assert_fixed_boundaries(&bytes, SmsgQuestgiverOfferReward::decode_body);

    let mut invalid_boolean = bytes;
    if let Some(value) = invalid_boolean.get_mut(25) {
        *value = 2;
    }
    assert!(matches!(
        SmsgQuestgiverOfferReward::decode_body(&invalid_boolean),
        Err(QuestError::InvalidBoolean {
            field: "auto_finish",
            value: 2
        })
    ));

    let mut infeasible = fixture(include_str!("fixtures/spec_040/questgiver-offer-empty.hex"));
    infeasible.truncate(27);
    if let Some(count) = infeasible.get_mut(23..27) {
        count.copy_from_slice(&100_u32.to_le_bytes());
    }
    assert!(matches!(
        SmsgQuestgiverOfferReward::decode_body(&infeasible),
        Err(QuestError::CountInfeasible {
            field: "emotes",
            count: 100,
            ..
        })
    ));

    let mut five_emotes = populated;
    five_emotes.emotes = vec![QuestOfferEmote { delay: 1, emote: 2 }; 5];
    let encoded = five_emotes.encode_body().unwrap();
    assert_eq!(
        SmsgQuestgiverOfferReward::decode_body(&encoded).unwrap(),
        five_emotes
    );
}

#[test]
fn quest_opcode_directions_are_fixed() {
    assert_eq!(CmsgQuestQuery::OPCODE, 0x005C);
    assert_eq!(SmsgQuestQueryResponse::OPCODE, 0x005D);
    assert_eq!(CmsgQuestgiverStatusQuery::OPCODE, 0x0182);
    assert_eq!(SmsgQuestgiverStatus::OPCODE, 0x0183);
    assert_eq!(CmsgQuestgiverHello::OPCODE, 0x0184);
    assert_eq!(SmsgQuestgiverQuestList::OPCODE, 0x0185);
    assert_eq!(CmsgQuestgiverQueryQuest::OPCODE, 0x0186);
    assert_eq!(SmsgQuestgiverQuestDetails::OPCODE, 0x0188);
    assert_eq!(CmsgQuestgiverAcceptQuest::OPCODE, 0x0189);
    assert_eq!(CmsgQuestgiverCompleteQuest::OPCODE, 0x018A);
    assert_eq!(CmsgQuestgiverRequestReward::OPCODE, 0x018C);
    assert_eq!(CmsgQuestgiverChooseReward::OPCODE, 0x018E);
    assert_eq!(SmsgQuestgiverOfferReward::OPCODE, 0x018D);
    assert_eq!(SmsgQuestgiverQuestComplete::OPCODE, 0x0191);
    assert_eq!(SmsgQuestUpdateComplete::OPCODE, 0x0198);
    assert_eq!(SmsgQuestUpdateAddKill::OPCODE, 0x0199);
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "explicit field-by-field expectation covers all independent fixed-array and string bytes"
)]
fn quest_query_response_literal_matches_all_fixed_arrays_strings_and_raw_words() {
    let bytes = fixture(include_str!(
        "fixtures/spec_040/quest-query-response-full-fields.hex"
    ));
    let expected = SmsgQuestQueryResponse {
        quest_id: 0x0102_0304,
        quest_method: u32::MAX,
        quest_level: 0xFFFF_FFFE,
        minimum_quest_level: u32::MAX,
        zone_or_sort: 0x8000_0001,
        quest_type: 0xFEDC_BA98,
        suggested_players: 0x0102_0304,
        reputation_objective_faction: u32::MAX,
        reputation_objective_value: 0x8000_0000,
        required_opposite_faction: u32::MAX,
        required_opposite_reputation_value: 0x7FFF_FFFF,
        next_quest_in_chain: 0x1122_3344,
        xp_id: 0x5566_7788,
        money_reward: 0x99AA_BBCC,
        max_level_money_reward: 0xDDEE_FF00,
        reward_spell: 0xAABB_CCDD,
        casted_reward_spell: 0x1020_3040,
        honor_reward: 0x5060_7080,
        honor_reward_multiplier: F32Bits::from_bits(0x7FC1_2345),
        source_item_id: 0x89AB_CDEF,
        quest_flags: 0xF0F1_F2F3,
        title_reward: 0x1357_9BDF,
        players_slain: 0x2468_ACE0,
        bonus_talents: 0x0101_0101,
        bonus_arena_points: 0x0202_0202,
        unknown: 0x0303_0303,
        rewards: [
            QuestItemReward {
                item_id: 0xA000_0001,
                item_count: 0xB000_0001,
            },
            QuestItemReward {
                item_id: 0xA000_0002,
                item_count: 0xB000_0002,
            },
            QuestItemReward {
                item_id: 0xA000_0003,
                item_count: 0xB000_0003,
            },
            QuestItemReward {
                item_id: 0xA000_0004,
                item_count: 0xB000_0004,
            },
        ],
        choice_rewards: [
            QuestItemReward {
                item_id: 0xA100_0001,
                item_count: 0xB100_0001,
            },
            QuestItemReward {
                item_id: 0xA100_0002,
                item_count: 0xB100_0002,
            },
            QuestItemReward {
                item_id: 0xA100_0003,
                item_count: 0xB100_0003,
            },
            QuestItemReward {
                item_id: 0xA100_0004,
                item_count: 0xB100_0004,
            },
            QuestItemReward {
                item_id: 0xA100_0005,
                item_count: 0xB100_0005,
            },
            QuestItemReward {
                item_id: 0xA100_0006,
                item_count: 0xB100_0006,
            },
        ],
        reputation_rewards: [
            0xC100_0001,
            0xC100_0002,
            0xC100_0003,
            0xC100_0004,
            0xC100_0005,
        ],
        reputation_reward_amounts: [
            0xC200_0001,
            0xC200_0002,
            0xC200_0003,
            0xC200_0004,
            0xC200_0005,
        ],
        reputation_reward_overrides: [
            0xC300_0001,
            0xC300_0002,
            0xC300_0003,
            0xC300_0004,
            0xC300_0005,
        ],
        point_map_id: 0x1122_3344,
        position: Vector2::new([
            F32Bits::from_bits(0x8000_0000),
            F32Bits::from_bits(0x7FC0_0001),
        ]),
        point_option: 0x99AA_BBCC,
        title: wire_string(b"Quest\xFF"),
        objective_text: wire_string(b"Obj\x80"),
        details: wire_string(b"Details"),
        end_text: wire_string(b"End"),
        completed_text: wire_string(b"Completed"),
        objectives: [
            QuestObjective {
                creature_id: 0xD100_0001,
                kill_count: 0xD100_0002,
                required_item_id: 0xD100_0003,
                required_item_count: 0xD100_0004,
            },
            QuestObjective {
                creature_id: 0xD200_0001,
                kill_count: 0xD200_0002,
                required_item_id: 0xD200_0003,
                required_item_count: 0xD200_0004,
            },
            QuestObjective {
                creature_id: 0xD300_0001,
                kill_count: 0xD300_0002,
                required_item_id: 0xD300_0003,
                required_item_count: 0xD300_0004,
            },
            QuestObjective {
                creature_id: 0xD400_0001,
                kill_count: 0xD400_0002,
                required_item_id: 0xD400_0003,
                required_item_count: 0xD400_0004,
            },
        ],
        item_requirements: [
            QuestItemRequirement {
                item_id: 0xE100_0001,
                item_count: 0xE100_0002,
                item_display_id: 0xE100_0003,
            },
            QuestItemRequirement {
                item_id: 0xE200_0001,
                item_count: 0xE200_0002,
                item_display_id: 0xE200_0003,
            },
            QuestItemRequirement {
                item_id: 0xE300_0001,
                item_count: 0xE300_0002,
                item_display_id: 0xE300_0003,
            },
            QuestItemRequirement {
                item_id: 0xE400_0001,
                item_count: 0xE400_0002,
                item_display_id: 0xE400_0003,
            },
            QuestItemRequirement {
                item_id: 0xE500_0001,
                item_count: 0xE500_0002,
                item_display_id: 0xE500_0003,
            },
            QuestItemRequirement {
                item_id: 0xE600_0001,
                item_count: 0xE600_0002,
                item_display_id: 0xE600_0003,
            },
        ],
        objective_texts: [
            wire_string(b"one"),
            wire_string(b""),
            wire_string(b"three\xFE"),
            wire_string(b"four"),
        ],
    };

    let decoded = SmsgQuestQueryResponse::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(expected.encoded_body_len().unwrap(), 447);
    assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_quest_query_boundaries(&bytes);
}

#[test]
fn quest_query_response_rejects_missing_final_terminator() {
    let mut bytes = fixture(include_str!(
        "fixtures/spec_040/quest-query-response-full-fields.hex"
    ));
    if let Some(last) = bytes.last_mut() {
        *last = 0x01;
    }
    assert!(matches!(
        SmsgQuestQueryResponse::decode_body(&bytes),
        Err(QuestError::Primitive(PrimitiveError::Read(
            ReadError::MissingTerminator { .. }
        )))
    ));
}

proptest! {
    #[test]
    fn arbitrary_quest_query_response_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestQueryResponse::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_questgiver_list_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestgiverQuestList::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_questgiver_details_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestgiverQuestDetails::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }

    #[test]
    fn arbitrary_questgiver_offer_bodies_remain_bounded(bytes in collection::vec(proptest::arbitrary::any::<u8>(), 0..512)) {
        if let Ok(value) = SmsgQuestgiverOfferReward::decode_body(&bytes) {
            let encoded = value.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
            prop_assert_eq!(value.encoded_body_len().unwrap(), bytes.len());
        }
    }
}
