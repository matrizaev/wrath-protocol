//! SPEC-050 faction, experience and reputation body tests.

use proptest::collection;
use proptest::prelude::any;
use proptest::{prop_assert, proptest};
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid};
use wrath_protocol::world::messages::progression::{
    BaseFactionId, CmsgSetFactionAtwar, CmsgSetFactionInactive, CmsgSetWatchedFaction,
    FactionInitialization, FactionStandingEntry, ForcedReaction, KillExperienceDetails,
    ProgressionError, RawToggle, ReputationListIndex, SmsgExplorationExperience,
    SmsgInitializeFactions, SmsgLevelUpInfo, SmsgLogXpGain, SmsgSetFactionAtwar,
    SmsgSetFactionStanding, SmsgSetFactionVisible, SmsgSetForcedReactions, SmsgToggleXpGain,
    StandingBits, WatchedFaction,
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

fn is_incomplete(error: &ProgressionError) -> bool {
    matches!(
        error,
        ProgressionError::Read(ReadError::Truncated { .. })
            | ProgressionError::CountInfeasible { .. }
    )
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture prefix slices are bounded by their explicit lengths"
)]
fn assert_boundaries<T>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, ProgressionError>) {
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
        Err(ProgressionError::Read(ReadError::TrailingBytes { .. }))
    ));
}

fn successful_round_trip<T>(
    input: &[u8],
    decode: fn(&[u8]) -> Result<T, ProgressionError>,
    encode: fn(&T) -> Result<Vec<u8>, ProgressionError>,
) -> bool {
    match decode(input) {
        Ok(message) => encode(&message).is_ok_and(|output| output.as_slice() == input),
        Err(_) => true,
    }
}

#[test]
fn reputation_indices_and_toggle_octets_match_independent_literals() {
    let visible_cases = [
        ("visible-zero.hex", 0),
        ("visible-127.hex", 127),
        ("visible-128.hex", 128),
        ("visible-32.hex", 257),
        ("visible-max-minus-one.hex", u32::MAX - 1),
    ];
    for (file, index) in visible_cases {
        let bytes = fixture(match file {
            "visible-zero.hex" => include_str!("fixtures/spec_050/visible-zero.hex"),
            "visible-127.hex" => include_str!("fixtures/spec_050/visible-127.hex"),
            "visible-128.hex" => include_str!("fixtures/spec_050/visible-128.hex"),
            "visible-32.hex" => include_str!("fixtures/spec_050/visible-32.hex"),
            _ => include_str!("fixtures/spec_050/visible-max-minus-one.hex"),
        });
        let expected = SmsgSetFactionVisible::new(ReputationListIndex::new(index));
        let decoded = SmsgSetFactionVisible::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "{file}");
        assert_eq!(expected.encoded_body_len(), bytes.len(), "{file}");
        assert_eq!(expected.encode_body().unwrap(), bytes, "{file}");
        assert_boundaries(&bytes, SmsgSetFactionVisible::decode_body);
    }

    let watched_bytes = fixture(include_str!("fixtures/spec_050/watch-none.hex"));
    let watched = CmsgSetWatchedFaction::new(WatchedFaction::none());
    assert_eq!(
        CmsgSetWatchedFaction::decode_body(&watched_bytes).unwrap(),
        watched
    );
    assert!(watched.watched_faction().is_none());
    assert_eq!(watched.encoded_body_len(), watched_bytes.len());
    assert_eq!(watched.encode_body().unwrap(), watched_bytes);
    assert_boundaries(&watched_bytes, CmsgSetWatchedFaction::decode_body);

    let request_cases = [
        ("atwar-zero.hex", 0, false),
        ("atwar-one.hex", 1, true),
        ("atwar-raw.hex", 2, true),
        ("atwar-ff.hex", u8::MAX, true),
    ];
    for (file, raw, is_set) in request_cases {
        let bytes = fixture(match file {
            "atwar-zero.hex" => include_str!("fixtures/spec_050/atwar-zero.hex"),
            "atwar-one.hex" => include_str!("fixtures/spec_050/atwar-one.hex"),
            "atwar-raw.hex" => include_str!("fixtures/spec_050/atwar-raw.hex"),
            _ => include_str!("fixtures/spec_050/atwar-ff.hex"),
        });
        let expected = CmsgSetFactionAtwar::new(ReputationListIndex::new(257), RawToggle::new(raw));
        let decoded = CmsgSetFactionAtwar::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected, "{file}");
        assert_eq!(decoded.at_war().raw(), raw);
        assert_eq!(decoded.at_war().is_set(), is_set);
        assert_eq!(expected.encoded_body_len(), bytes.len());
        assert_eq!(expected.encode_body().unwrap(), bytes);
        assert_boundaries(&bytes, CmsgSetFactionAtwar::decode_body);
    }

    let inactive_bytes = fixture(include_str!("fixtures/spec_050/inactive-raw.hex"));
    let inactive =
        CmsgSetFactionInactive::new(ReputationListIndex::new(257), RawToggle::new(u8::MAX));
    assert_eq!(
        CmsgSetFactionInactive::decode_body(&inactive_bytes).unwrap(),
        inactive
    );
    assert_eq!(inactive.inactive().raw(), u8::MAX);
    assert!(inactive.inactive().is_set());
    assert_eq!(inactive.encoded_body_len(), inactive_bytes.len());
    assert_eq!(inactive.encode_body().unwrap(), inactive_bytes);
    assert_boundaries(&inactive_bytes, CmsgSetFactionInactive::decode_body);

    let server_bytes = fixture(include_str!("fixtures/spec_050/atwar-server-raw.hex"));
    let server = SmsgSetFactionAtwar::new(ReputationListIndex::new(257), 0x02);
    assert_eq!(
        SmsgSetFactionAtwar::decode_body(&server_bytes).unwrap(),
        server
    );
    assert_eq!(server.state_bits(), 0x02);
    assert_eq!(server.encoded_body_len(), server_bytes.len());
    assert_eq!(server.encode_body().unwrap(), server_bytes);
    assert_boundaries(&server_bytes, SmsgSetFactionAtwar::decode_body);
}

#[test]
fn faction_initialization_counted_bodies_preserve_raw_records() {
    let empty_bytes = fixture(include_str!("fixtures/spec_050/initialize-count-zero.hex"));
    let empty = SmsgInitializeFactions::new(Vec::new());
    assert_eq!(
        SmsgInitializeFactions::decode_body(&empty_bytes).unwrap(),
        empty
    );
    assert_eq!(empty.factions().len(), 0);
    assert_eq!(empty.encoded_body_len().unwrap(), empty_bytes.len());
    assert_eq!(empty.encode_body().unwrap(), empty_bytes);
    assert_boundaries(&empty_bytes, SmsgInitializeFactions::decode_body);

    let one_bytes = fixture(include_str!("fixtures/spec_050/initialize-count-one.hex"));
    let one = SmsgInitializeFactions::new(vec![FactionInitialization::new(
        0x40,
        StandingBits::from_bits(0x1234_5678),
    )]);
    assert_eq!(
        SmsgInitializeFactions::decode_body(&one_bytes).unwrap(),
        one
    );
    assert_eq!(one.encoded_body_len().unwrap(), one_bytes.len());
    assert_eq!(one.encode_body().unwrap(), one_bytes);
    assert_boundaries(&one_bytes, SmsgInitializeFactions::decode_body);

    let standard_bytes = fixture(include_str!(
        "fixtures/spec_050/initialize-count-128-zero-records.hex"
    ));
    let standard = SmsgInitializeFactions::new(vec![
        FactionInitialization::new(
            0,
            StandingBits::from_bits(0)
        );
        128
    ]);
    let decoded = SmsgInitializeFactions::decode_body(&standard_bytes).unwrap();
    assert_eq!(decoded, standard);
    assert_eq!(decoded.factions().len(), 128);
    assert_eq!(decoded.encoded_body_len().unwrap(), 644);
    assert_eq!(decoded.encode_body().unwrap(), standard_bytes);
    assert_boundaries(&standard_bytes, SmsgInitializeFactions::decode_body);
}

#[test]
fn standing_lists_preserve_float_bits_indices_and_signed_words() {
    let single_bytes = fixture(include_str!("fixtures/spec_050/standing-32.hex"));
    let single = SmsgSetFactionStanding::new(
        F32Bits::from_bits(0),
        1,
        vec![FactionStandingEntry::new(
            ReputationListIndex::new(257),
            StandingBits::from_bits(0xFFFF_F448),
        )],
    );
    let single_decoded = SmsgSetFactionStanding::decode_body(&single_bytes).unwrap();
    assert_eq!(single_decoded, single);
    assert_eq!(single_decoded.standings()[0].standing().as_signed(), -3000);
    assert_eq!(single.encoded_body_len().unwrap(), 17);
    assert_eq!(single.encode_body().unwrap(), single_bytes);
    assert_boundaries(&single_bytes, SmsgSetFactionStanding::decode_body);

    let empty_bytes = fixture(include_str!("fixtures/spec_050/standing-empty.hex"));
    let empty = SmsgSetFactionStanding::new(F32Bits::from_bits(0x3F80_0000), 0, Vec::new());
    assert_eq!(
        SmsgSetFactionStanding::decode_body(&empty_bytes).unwrap(),
        empty
    );
    assert_eq!(empty.encoded_body_len().unwrap(), 9);
    assert_eq!(empty.encode_body().unwrap(), empty_bytes);
    assert_boundaries(&empty_bytes, SmsgSetFactionStanding::decode_body);

    let two_bytes = fixture(include_str!("fixtures/spec_050/standing-two-records.hex"));
    let two = SmsgSetFactionStanding::new(
        F32Bits::from_bits(0x3F80_0000),
        0,
        vec![
            FactionStandingEntry::new(
                ReputationListIndex::new(0),
                StandingBits::from_bits(u32::MAX),
            ),
            FactionStandingEntry::new(
                ReputationListIndex::new(128),
                StandingBits::from_bits(0x8000_0000),
            ),
        ],
    );
    let two_decoded = SmsgSetFactionStanding::decode_body(&two_bytes).unwrap();
    assert_eq!(two_decoded, two);
    assert_eq!(two.encoded_body_len().unwrap(), two_bytes.len());
    assert_eq!(two.encode_body().unwrap(), two_bytes);
    assert_boundaries(&two_bytes, SmsgSetFactionStanding::decode_body);

    let rank_byte_cases = [
        (
            include_str!("fixtures/spec_050/standing-rank-byte-02.hex"),
            0x02,
        ),
        (
            include_str!("fixtures/spec_050/standing-rank-byte-ff.hex"),
            u8::MAX,
        ),
    ];
    for (literal, raw_rank_byte) in rank_byte_cases {
        let bytes = fixture(literal);
        let expected =
            SmsgSetFactionStanding::new(F32Bits::from_bits(0x3F80_0000), raw_rank_byte, Vec::new());
        let decoded = SmsgSetFactionStanding::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected);
        assert_eq!(decoded.any_rank_increased_raw(), raw_rank_byte);
        assert_eq!(expected.encoded_body_len().unwrap(), bytes.len());
        assert_eq!(expected.encode_body().unwrap(), bytes);
        assert_boundaries(&bytes, SmsgSetFactionStanding::decode_body);
    }
}

#[test]
fn forced_reactions_use_base_faction_ids_and_u32_records() {
    let empty_bytes = fixture(include_str!("fixtures/spec_050/forced-empty.hex"));
    let empty = SmsgSetForcedReactions::new(Vec::new());
    assert_eq!(
        SmsgSetForcedReactions::decode_body(&empty_bytes).unwrap(),
        empty
    );
    assert_eq!(empty.encoded_body_len().unwrap(), empty_bytes.len());
    assert_eq!(empty.encode_body().unwrap(), empty_bytes);
    assert_boundaries(&empty_bytes, SmsgSetForcedReactions::decode_body);

    let one_bytes = fixture(include_str!("fixtures/spec_050/forced-32.hex"));
    let one = SmsgSetForcedReactions::new(vec![ForcedReaction::new(
        BaseFactionId::new(0x0001_2345),
        4,
    )]);
    let one_decoded = SmsgSetForcedReactions::decode_body(&one_bytes).unwrap();
    assert_eq!(one_decoded, one);
    assert_eq!(one_decoded.reactions()[0].faction_id().value(), 0x0001_2345);
    assert_eq!(one.encoded_body_len().unwrap(), one_bytes.len());
    assert_eq!(one.encode_body().unwrap(), one_bytes);
    assert_boundaries(&one_bytes, SmsgSetForcedReactions::decode_body);

    let two_bytes = fixture(include_str!("fixtures/spec_050/forced-two-records.hex"));
    let two = SmsgSetForcedReactions::new(vec![
        ForcedReaction::new(BaseFactionId::new(u32::MAX), 0xAABB_CCDD),
        ForcedReaction::new(BaseFactionId::new(256), 0x1122_3344),
    ]);
    let two_decoded = SmsgSetForcedReactions::decode_body(&two_bytes).unwrap();
    assert_eq!(two_decoded, two);
    assert_eq!(two.encoded_body_len().unwrap(), two_bytes.len());
    assert_eq!(two.encode_body().unwrap(), two_bytes);
    assert_boundaries(&two_bytes, SmsgSetForcedReactions::decode_body);
}

#[test]
fn xp_award_branches_and_levelup_words_match_literals() {
    let kill_bytes = fixture(include_str!("fixtures/spec_050/xp-gain-kill-raw-float.hex"));
    let kill = SmsgLogXpGain::new(
        Guid::new(0x0102_0304_0506_0708),
        0x1122_3344,
        0,
        Some(KillExperienceDetails::new(
            0x5566_7788,
            F32Bits::from_bits(0x7FC1_2345),
        )),
        RawToggle::new(1),
    )
    .unwrap();
    let kill_decoded = SmsgLogXpGain::decode_body(&kill_bytes).unwrap();
    assert_eq!(kill_decoded, kill);
    assert_eq!(
        kill_decoded.kill_details().unwrap().group_bonus().bits(),
        0x7FC1_2345
    );
    assert_eq!(kill.encoded_body_len(), 22);
    assert_eq!(kill.encode_body().unwrap(), kill_bytes);
    assert_boundaries(&kill_bytes, SmsgLogXpGain::decode_body);

    let other_bytes = fixture(include_str!(
        "fixtures/spec_050/xp-gain-unknown-nonzero.hex"
    ));
    let other = SmsgLogXpGain::new(
        Guid::new(0x8877_6655_4433_2211),
        0xAABB_CCDD,
        0xFE,
        None,
        RawToggle::new(0),
    )
    .unwrap();
    let other_decoded = SmsgLogXpGain::decode_body(&other_bytes).unwrap();
    assert_eq!(other_decoded, other);
    assert_eq!(other_decoded.award_type(), 0xFE);
    assert_eq!(other_decoded.kill_details(), None);
    assert_eq!(other.encoded_body_len(), 14);
    assert_eq!(other.encode_body().unwrap(), other_bytes);
    assert_boundaries(&other_bytes, SmsgLogXpGain::decode_body);

    assert!(SmsgLogXpGain::new(Guid::default(), 0, 0, None, RawToggle::new(0)).is_err());
    assert!(
        SmsgLogXpGain::new(
            Guid::default(),
            0,
            1,
            Some(KillExperienceDetails::new(0, F32Bits::from_bits(0))),
            RawToggle::new(0)
        )
        .is_err()
    );

    let level_bytes = fixture(include_str!("fixtures/spec_050/level-up-all-words.hex"));
    let level = SmsgLevelUpInfo::new(
        0x0102_0304,
        0x1122_3344,
        [
            0x5566_7788,
            0x99AA_BBCC,
            0xDDEE_FF00,
            0x1020_3040,
            0x5060_7080,
            0x90A0_B0C0,
            0xD0E0_F001,
        ],
        [
            0x1122_3345,
            0x5566_7789,
            0x99AA_BBCE,
            0xDDEE_FF01,
            0xA1B2_C3D4,
        ],
    );
    assert_eq!(SmsgLevelUpInfo::decode_body(&level_bytes).unwrap(), level);
    assert_eq!(level.encoded_body_len(), 56);
    assert_eq!(level.encode_body().unwrap(), level_bytes);
    assert_boundaries(&level_bytes, SmsgLevelUpInfo::decode_body);
}

#[test]
fn xp_log_recruit_a_friend_octets_are_lossless() {
    for (literal, raw_toggle) in [
        (
            include_str!("fixtures/spec_050/xp-gain-recruit-raw-02.hex"),
            2,
        ),
        (
            include_str!("fixtures/spec_050/xp-gain-recruit-raw-ff.hex"),
            u8::MAX,
        ),
    ] {
        let bytes = fixture(literal);
        let expected = SmsgLogXpGain::new(
            Guid::new(0x8877_6655_4433_2211),
            0xAABB_CCDD,
            0xFE,
            None,
            RawToggle::new(raw_toggle),
        )
        .unwrap();
        let decoded = SmsgLogXpGain::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected);
        assert_eq!(decoded.includes_recruit_a_friend_bonus().raw(), raw_toggle);
        assert!(decoded.includes_recruit_a_friend_bonus().is_set());
        assert_eq!(decoded.encoded_body_len(), bytes.len());
        assert_eq!(decoded.encode_body().unwrap(), bytes);
        assert_boundaries(&bytes, SmsgLogXpGain::decode_body);
    }
}

#[test]
fn xp_gain_toggle_preserves_raw_enabled_octets() {
    let cases = [
        (include_str!("fixtures/spec_050/xp-toggle-zero.hex"), 0),
        (include_str!("fixtures/spec_050/xp-toggle-one.hex"), 1),
        (include_str!("fixtures/spec_050/xp-toggle-raw-02.hex"), 2),
        (
            include_str!("fixtures/spec_050/xp-toggle-raw-ff.hex"),
            u8::MAX,
        ),
    ];

    for (literal, raw_enabled) in cases {
        let bytes = fixture(literal);
        let expected = SmsgToggleXpGain::new(RawToggle::new(raw_enabled));
        let decoded = SmsgToggleXpGain::decode_body(&bytes).unwrap();
        assert_eq!(SmsgToggleXpGain::OPCODE, 0x04ED);
        assert_eq!(decoded, expected);
        assert_eq!(decoded.enabled().raw(), raw_enabled);
        assert_eq!(decoded.enabled().is_set(), raw_enabled != 0);
        assert_eq!(decoded.encoded_body_len(), 1);
        assert_eq!(decoded.encode_body().unwrap(), bytes);
        assert_boundaries(&bytes, SmsgToggleXpGain::decode_body);
    }
}

#[test]
fn exploration_experience_preserves_two_raw_words() {
    for (label, text, area_id, experience) in [
        (
            "zero",
            include_str!("fixtures/spec_050/exploration-experience-zero.hex"),
            0,
            0,
        ),
        (
            "raw",
            include_str!("fixtures/spec_050/exploration-experience-raw.hex"),
            0x1234_5678,
            0xDEAD_BEEF,
        ),
        (
            "maximum",
            include_str!("fixtures/spec_050/exploration-experience-max.hex"),
            u32::MAX,
            u32::MAX,
        ),
    ] {
        let bytes = fixture(text);
        let expected = SmsgExplorationExperience::new(area_id, experience);
        let decoded = SmsgExplorationExperience::decode_body(&bytes).unwrap();
        assert_eq!(SmsgExplorationExperience::OPCODE, 0x01F8, "{label}");
        assert_eq!(decoded, expected, "{label}");
        assert_eq!(decoded.area_id(), area_id, "{label}");
        assert_eq!(decoded.experience(), experience, "{label}");
        assert_eq!(decoded.encoded_body_len(), bytes.len(), "{label}");
        assert_eq!(decoded.encode_body().unwrap(), bytes, "{label}");
        assert_boundaries(&bytes, SmsgExplorationExperience::decode_body);
    }
}

#[test]
fn reputation_message_opcodes_keep_direction_widths() {
    assert_eq!(SmsgInitializeFactions::OPCODE, 0x0122);
    assert_eq!(SmsgSetFactionVisible::OPCODE, 0x0123);
    assert_eq!(SmsgSetFactionStanding::OPCODE, 0x0124);
    assert_eq!(CmsgSetFactionAtwar::OPCODE, 0x0125);
    assert_eq!(SmsgLogXpGain::OPCODE, 0x01D0);
    assert_eq!(SmsgLevelUpInfo::OPCODE, 0x01D4);
    assert_eq!(SmsgExplorationExperience::OPCODE, 0x01F8);
    assert_eq!(SmsgSetForcedReactions::OPCODE, 0x02A5);
    assert_eq!(SmsgSetFactionAtwar::OPCODE, 0x0313);
    assert_eq!(CmsgSetFactionInactive::OPCODE, 0x0317);
    assert_eq!(CmsgSetWatchedFaction::OPCODE, 0x0318);
    assert_eq!(SmsgToggleXpGain::OPCODE, 0x04ED);
}

#[test]
fn infeasible_counts_fail_before_iteration() {
    assert!(matches!(
        SmsgInitializeFactions::decode_body(&u32::MAX.to_le_bytes()),
        Err(ProgressionError::CountInfeasible { .. })
    ));
    let mut standing_count = vec![0; 5];
    standing_count.extend_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        SmsgSetFactionStanding::decode_body(&standing_count),
        Err(ProgressionError::CountInfeasible { .. })
    ));
    assert!(matches!(
        SmsgSetForcedReactions::decode_body(&u32::MAX.to_le_bytes()),
        Err(ProgressionError::CountInfeasible { .. })
    ));
}

proptest! {
    #[test]
    fn arbitrary_progression_bodies_remain_bounded(input in collection::vec(any::<u8>(), 0..700)) {
        prop_assert!(successful_round_trip(&input, SmsgInitializeFactions::decode_body, SmsgInitializeFactions::encode_body));
        prop_assert!(successful_round_trip(&input, SmsgSetFactionVisible::decode_body, SmsgSetFactionVisible::encode_body));
        prop_assert!(successful_round_trip(&input, SmsgSetFactionStanding::decode_body, SmsgSetFactionStanding::encode_body));
        prop_assert!(successful_round_trip(&input, CmsgSetFactionAtwar::decode_body, CmsgSetFactionAtwar::encode_body));
        prop_assert!(successful_round_trip(&input, SmsgLogXpGain::decode_body, SmsgLogXpGain::encode_body));
        prop_assert!(successful_round_trip(&input, SmsgToggleXpGain::decode_body, SmsgToggleXpGain::encode_body));
        prop_assert!(successful_round_trip(&input, SmsgLevelUpInfo::decode_body, SmsgLevelUpInfo::encode_body));
        prop_assert!(successful_round_trip(&input, SmsgExplorationExperience::decode_body, SmsgExplorationExperience::encode_body));
        prop_assert!(successful_round_trip(&input, SmsgSetForcedReactions::decode_body, SmsgSetForcedReactions::encode_body));
        prop_assert!(successful_round_trip(&input, SmsgSetFactionAtwar::decode_body, SmsgSetFactionAtwar::encode_body));
        prop_assert!(successful_round_trip(&input, CmsgSetFactionInactive::decode_body, CmsgSetFactionInactive::encode_body));
        prop_assert!(successful_round_trip(&input, CmsgSetWatchedFaction::decode_body, CmsgSetWatchedFaction::encode_body));
    }
}
