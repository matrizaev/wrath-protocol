//! SPEC-051 independent native-layout body fixtures and regressions.

use proptest::prelude::{any, proptest};
use proptest::prop_assert;
use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, PrimitiveError, WireCString};
use wrath_protocol::world::messages::battleground::{
    ArenaPvpScore, ArenaTeamInfo, ArenaTeamRatings, BattlefieldListRandom, BattlefieldQueueData,
    BattlefieldRandomRewards, BattlefieldStatusDetails, BattlefieldStatusState, BattlegroundError,
    BattlegroundPvpScore, CmsgAreaSpiritHealerQueue, CmsgBattlefieldList,
    CmsgBattlefieldMgrEntryInviteResponse, CmsgBattlefieldMgrExitRequest,
    CmsgBattlefieldMgrQueueInviteResponse, CmsgBattlefieldMgrQueueRequest, CmsgBattlefieldPort,
    CmsgBattlefieldStatus, CmsgBattlegroundPlayerPositions, CmsgBattlemasterHello,
    CmsgBattlemasterJoin, CmsgBattlemasterJoinArena, CmsgInspectHonorStats, CmsgLeaveBattlefield,
    CmsgPvpLogData, CmsgReportPvpAfk, CmsgTogglePvp, PvpScore, SmsgAreaSpiritHealerTime,
    SmsgBattlefieldList, SmsgBattlefieldMgrEjectPending, SmsgBattlefieldMgrEjected,
    SmsgBattlefieldMgrEntered, SmsgBattlefieldMgrEntryInvite, SmsgBattlefieldMgrQueueInvite,
    SmsgBattlefieldMgrQueueRequestResponse, SmsgBattlefieldMgrStateChange,
    SmsgBattlefieldPortDenied, SmsgBattlefieldStatus, SmsgBattlegroundInfoThrottled,
    SmsgBattlegroundPlayerJoined, SmsgBattlegroundPlayerLeft, SmsgBattlegroundPlayerPositions,
    SmsgInspectHonorStats, SmsgPvpCredit, SmsgPvpLogData, SmsgRemovedFromPvpQueue,
    SmsgReportPvpAfkResult,
};
use wrath_protocol::world::messages::quest::SmsgQuestUpdateAddPvpKill;

#[test]
fn public_opcode_constants_match_values_and_directional_widths() {
    assert_eq!(CmsgBattlefieldList::OPCODE, 0x023C_u32);
    assert_eq!(SmsgBattlefieldList::OPCODE, 0x023D_u16);
    assert_eq!(CmsgTogglePvp::OPCODE, 0x0253_u32);
    assert_eq!(SmsgPvpCredit::OPCODE, 0x028C_u16);
    assert_eq!(CmsgBattlefieldStatus::OPCODE, 0x02D3_u32);
    assert_eq!(SmsgBattlefieldStatus::OPCODE, 0x02D4_u16);
    assert_eq!(CmsgBattlefieldPort::OPCODE, 0x02D5_u32);
    assert_eq!(CmsgInspectHonorStats::OPCODE, 0x02D6_u32);
    assert_eq!(SmsgInspectHonorStats::OPCODE, 0x02D6_u16);
    assert_eq!(CmsgBattlemasterHello::OPCODE, 0x02D7_u32);
    assert_eq!(CmsgPvpLogData::OPCODE, 0x02E0_u32);
    assert_eq!(SmsgPvpLogData::OPCODE, 0x02E0_u16);
    assert_eq!(CmsgLeaveBattlefield::OPCODE, 0x02E1_u32);
    assert_eq!(CmsgAreaSpiritHealerQueue::OPCODE, 0x02E3_u32);
    assert_eq!(SmsgAreaSpiritHealerTime::OPCODE, 0x02E4_u16);
    assert_eq!(CmsgBattlegroundPlayerPositions::OPCODE, 0x02E9_u32);
    assert_eq!(SmsgBattlegroundPlayerPositions::OPCODE, 0x02E9_u16);
    assert_eq!(SmsgBattlegroundPlayerJoined::OPCODE, 0x02EC_u16);
    assert_eq!(SmsgBattlegroundPlayerLeft::OPCODE, 0x02ED_u16);
    assert_eq!(CmsgBattlemasterJoin::OPCODE, 0x02EE_u32);
    assert_eq!(CmsgBattlemasterJoinArena::OPCODE, 0x0358_u32);
    assert_eq!(CmsgReportPvpAfk::OPCODE, 0x03E4_u32);
    assert_eq!(SmsgReportPvpAfkResult::OPCODE, 0x03E5_u16);
    assert_eq!(SmsgBattlefieldPortDenied::OPCODE, 0x014B_u16);
    assert_eq!(SmsgRemovedFromPvpQueue::OPCODE, 0x0170_u16);
    assert_eq!(SmsgBattlegroundInfoThrottled::OPCODE, 0x04A6_u16);
    assert_eq!(SmsgBattlefieldMgrEntryInvite::OPCODE, 0x04DE_u16);
    assert_eq!(CmsgBattlefieldMgrEntryInviteResponse::OPCODE, 0x04DF_u32);
    assert_eq!(SmsgBattlefieldMgrEntered::OPCODE, 0x04E0_u16);
    assert_eq!(SmsgBattlefieldMgrQueueInvite::OPCODE, 0x04E1_u16);
    assert_eq!(CmsgBattlefieldMgrQueueInviteResponse::OPCODE, 0x04E2_u32);
    assert_eq!(CmsgBattlefieldMgrQueueRequest::OPCODE, 0x04E3_u32);
    assert_eq!(SmsgBattlefieldMgrQueueRequestResponse::OPCODE, 0x04E4_u16);
    assert_eq!(SmsgBattlefieldMgrEjectPending::OPCODE, 0x04E5_u16);
    assert_eq!(SmsgBattlefieldMgrEjected::OPCODE, 0x04E6_u16);
    assert_eq!(CmsgBattlefieldMgrExitRequest::OPCODE, 0x04E7_u32);
    assert_eq!(SmsgBattlefieldMgrStateChange::OPCODE, 0x04E8_u16);
    assert_eq!(SmsgQuestUpdateAddPvpKill::OPCODE, 0x046F_u16);
}

#[expect(
    clippy::unwrap_used,
    reason = "checked-in independent fixture literals contain valid hexadecimal octets"
)]
fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

#[expect(
    clippy::unwrap_used,
    reason = "each strict prefix is bounded by the literal fixture length"
)]
fn assert_boundaries<T, E>(bytes: &[u8], decode: fn(&[u8]) -> Result<T, E>) {
    for end in 0..bytes.len() {
        let prefix = bytes.get(..end).unwrap();
        assert!(
            decode(prefix).is_err(),
            "strict prefix {end} unexpectedly decoded"
        );
    }
    let mut trailing = bytes.to_vec();
    trailing.push(0xEE);
    assert!(
        decode(&trailing).is_err(),
        "complete body accepted trailing byte"
    );
}

#[test]
fn battlefield_list_and_toggle_preserve_native_order_and_raw_selectors() {
    let bytes = fixture(include_str!("fixtures/spec_051/cmsg-battlefield-list.hex"));
    let message = CmsgBattlefieldList {
        battleground_type: 0x1122_3344,
        location: 0x7F,
        can_gain_exp: 0xFF,
    };
    assert_eq!(CmsgBattlefieldList::decode_body(&bytes).unwrap(), message);
    assert_eq!(message.encode_body().unwrap(), bytes);
    assert_eq!(message.encoded_body_len().unwrap(), bytes.len());
    assert_boundaries(&bytes, CmsgBattlefieldList::decode_body);

    let empty = fixture(include_str!("fixtures/spec_051/cmsg-toggle-pvp-empty.hex"));
    let toggle = CmsgTogglePvp { enable_pvp: None };
    assert_eq!(CmsgTogglePvp::decode_body(&empty).unwrap(), toggle);
    assert_eq!(toggle.encode_body().unwrap(), empty);
    assert_eq!(toggle.encoded_body_len().unwrap(), empty.len());

    let set = fixture(include_str!("fixtures/spec_051/cmsg-toggle-pvp-raw.hex"));
    let toggle = CmsgTogglePvp {
        enable_pvp: Some(0xFF),
    };
    assert_eq!(CmsgTogglePvp::decode_body(&set).unwrap(), toggle);
    assert_eq!(toggle.encode_body().unwrap(), set);
    assert_eq!(toggle.encoded_body_len().unwrap(), set.len());
    assert!(matches!(
        CmsgTogglePvp::decode_body(&[1, 2]),
        Err(BattlegroundError::BodyLength { .. })
    ));
}

#[test]
fn battlefield_list_decodes_both_random_shapes_and_multiple_instances() {
    let bytes = fixture(include_str!(
        "fixtures/spec_051/smsg-battlefield-list-multiple.hex"
    ));
    let expected = SmsgBattlefieldList::new(
        Guid::new(0x0807_0605_0403_0201),
        0xAA,
        0x1122_3344,
        10,
        80,
        1,
        0x0102_0304,
        0x1122_3344,
        0x5566_7788,
        BattlefieldListRandom::not_random(0).unwrap(),
        vec![0xAABB_CCDD, 0x1020_3040],
    );
    let decoded = SmsgBattlefieldList::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.instances(), &[0xAABB_CCDD, 0x1020_3040]);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_boundaries(&bytes, SmsgBattlefieldList::decode_body);

    let random_bytes = fixture(include_str!(
        "fixtures/spec_051/smsg-battlefield-list-random.hex"
    ));
    let random = BattlefieldListRandom::random(
        0x7F,
        BattlefieldRandomRewards {
            has_win: 0xFE,
            honor: 1,
            arena_points: 2,
            honor_lost: 3,
        },
    )
    .unwrap();
    let expected = SmsgBattlefieldList::new(
        Guid::new(0x0807_0605_0403_0201),
        0,
        0x1122_3344,
        10,
        80,
        1,
        0x0102_0304,
        0x1122_3344,
        0x5566_7788,
        random,
        Vec::new(),
    );
    let decoded = SmsgBattlefieldList::decode_body(&random_bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encode_body().unwrap(), random_bytes);
    assert_eq!(decoded.encoded_body_len().unwrap(), random_bytes.len());
    assert_boundaries(&random_bytes, SmsgBattlefieldList::decode_body);
    assert!(matches!(
        BattlefieldListRandom::random(0, BattlefieldRandomRewards::default()),
        Err(BattlegroundError::ConditionalMismatch { .. })
    ));
    assert!(matches!(
        BattlefieldListRandom::not_random(1),
        Err(BattlegroundError::ConditionalMismatch { .. })
    ));

    let mut impossible = bytes;
    let count_offset = impossible.len().checked_sub(12).unwrap();
    impossible.splice(count_offset..count_offset + 4, [0xFF, 0xFF, 0xFF, 0xFF]);
    assert!(matches!(
        SmsgBattlefieldList::decode_body(&impossible),
        Err(BattlegroundError::Read(
            ReadError::Truncated { .. } | ReadError::LengthOverflow { .. }
        ))
    ));
}

#[test]
fn battlefield_status_uses_u32_selector_and_distinct_timer_branches() {
    let empty_bytes = fixture(include_str!(
        "fixtures/spec_051/smsg-battlefield-status-none.hex"
    ));
    let no_status = SmsgBattlefieldStatus::new(1, BattlefieldQueueData::default(), None).unwrap();
    assert_eq!(
        SmsgBattlefieldStatus::decode_body(&empty_bytes).unwrap(),
        no_status
    );
    assert_eq!(no_status.encode_body().unwrap(), empty_bytes);
    assert_eq!(no_status.encoded_body_len().unwrap(), empty_bytes.len());
    assert_boundaries(&empty_bytes, SmsgBattlefieldStatus::decode_body);

    let queue_data = BattlefieldQueueData::new(0x1F90_0102_0304_0E02);
    let cases = [
        (
            include_str!("fixtures/spec_051/smsg-battlefield-status-wait-queue.hex"),
            BattlefieldStatusState::WaitQueue {
                average_wait_ms: 0xAABB_CCDD,
                time_in_queue_ms: 0x0102_0304,
            },
        ),
        (
            include_str!("fixtures/spec_051/smsg-battlefield-status-wait-join.hex"),
            BattlefieldStatusState::WaitJoin {
                map: 0x1122_3344,
                joined_queue_data: 0x8877_6655_4433_2211,
                time_to_remove_ms: 0xAABB_CCDD,
            },
        ),
        (
            include_str!("fixtures/spec_051/smsg-battlefield-status-in-progress.hex"),
            BattlefieldStatusState::InProgress {
                map: 0x1122_3344,
                joined_queue_data: 0x8877_6655_4433_2211,
                time_to_autoleave_ms: 0xAABB_CCDD,
                time_from_start_ms: 0x0102_0304,
                faction: 0xFE,
            },
        ),
        (
            include_str!("fixtures/spec_051/smsg-battlefield-status-unknown.hex"),
            BattlefieldStatusState::Other {
                selector: 0xDEAD_BEEF,
            },
        ),
    ];
    for (literal, state) in cases {
        let bytes = fixture(literal);
        let expected = SmsgBattlefieldStatus::new(
            0x0102_0304,
            queue_data,
            Some(BattlefieldStatusDetails {
                minimum_level: 10,
                maximum_level: 80,
                client_instance_id: 0x1122_3344,
                rated: 0xFF,
                state,
            }),
        )
        .unwrap();
        let decoded = SmsgBattlefieldStatus::decode_body(&bytes).unwrap();
        assert_eq!(decoded, expected);
        assert_eq!(decoded.encode_body().unwrap(), bytes);
        assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
        assert_boundaries(&bytes, SmsgBattlefieldStatus::decode_body);
    }
    assert!(matches!(
        SmsgBattlefieldStatus::new(
            0,
            BattlefieldQueueData::default(),
            Some(BattlefieldStatusDetails {
                minimum_level: 0,
                maximum_level: 0,
                client_instance_id: 0,
                rated: 0,
                state: BattlefieldStatusState::Other { selector: 4 },
            }),
        ),
        Err(BattlegroundError::ConditionalMismatch { .. })
    ));
}

#[test]
fn battlefield_requests_and_spirit_healer_bodies_match_independent_literals() {
    let queue_data = BattlefieldQueueData::new(0x1F90_0102_0304_0E02);
    let port_bytes = fixture(include_str!("fixtures/spec_051/cmsg-battlefield-port.hex"));
    let queue_data_bytes = port_bytes.get(..8).unwrap().to_vec();
    assert_eq!(
        BattlefieldQueueData::decode(&queue_data_bytes).unwrap(),
        queue_data
    );
    assert_eq!(queue_data.encode().unwrap(), queue_data_bytes);
    assert_boundaries(&queue_data_bytes, BattlefieldQueueData::decode);
    let port = CmsgBattlefieldPort {
        queue_data,
        action: 0xFE,
    };
    assert_eq!(CmsgBattlefieldPort::decode_body(&port_bytes).unwrap(), port);
    assert_eq!(port.encode_body().unwrap(), port_bytes);
    assert_eq!(port.encoded_body_len().unwrap(), port_bytes.len());
    assert_eq!(queue_data.encoded_len(), queue_data_bytes.len());
    assert_boundaries(&port_bytes, CmsgBattlefieldPort::decode_body);

    let leave_bytes = fixture(include_str!("fixtures/spec_051/cmsg-leave-battlefield.hex"));
    let leave = CmsgLeaveBattlefield { queue_data };
    assert_eq!(
        CmsgLeaveBattlefield::decode_body(&leave_bytes).unwrap(),
        leave
    );
    assert_eq!(leave.encode_body().unwrap(), leave_bytes);
    assert_eq!(leave.encoded_body_len().unwrap(), leave_bytes.len());
    assert_boundaries(&leave_bytes, CmsgLeaveBattlefield::decode_body);

    let request_bytes = fixture(include_str!(
        "fixtures/spec_051/cmsg-area-spirit-healer-queue.hex"
    ));
    let request = CmsgAreaSpiritHealerQueue {
        healer: Guid::new(0x0102_0304_0506_0708),
    };
    assert_eq!(
        CmsgAreaSpiritHealerQueue::decode_body(&request_bytes).unwrap(),
        request
    );
    assert_eq!(request.encode_body().unwrap(), request_bytes);
    assert_eq!(request.encoded_body_len().unwrap(), request_bytes.len());
    assert_boundaries(&request_bytes, CmsgAreaSpiritHealerQueue::decode_body);

    let time_bytes = fixture(include_str!(
        "fixtures/spec_051/smsg-area-spirit-healer-time.hex"
    ));
    let time = SmsgAreaSpiritHealerTime {
        healer: Guid::new(0x0102_0304_0506_0708),
        next_resurrect_time: 0x1122_3344,
    };
    assert_eq!(
        SmsgAreaSpiritHealerTime::decode_body(&time_bytes).unwrap(),
        time
    );
    assert_eq!(time.encode_body().unwrap(), time_bytes);
    assert_eq!(time.encoded_body_len().unwrap(), time_bytes.len());
    assert_boundaries(&time_bytes, SmsgAreaSpiritHealerTime::decode_body);
}

#[test]
fn inspect_honor_server_uses_native_mixed_width_reads_not_reference_words() {
    let request_bytes = fixture(include_str!(
        "fixtures/spec_051/msg-inspect-honor-client.hex"
    ));
    let request = CmsgInspectHonorStats {
        target: Guid::new(0x0102_0304_0506_0708),
    };
    assert_eq!(
        CmsgInspectHonorStats::decode_body(&request_bytes).unwrap(),
        request
    );
    assert_eq!(request.encode_body().unwrap(), request_bytes);
    assert_eq!(request.encoded_body_len().unwrap(), request_bytes.len());
    assert_boundaries(&request_bytes, CmsgInspectHonorStats::decode_body);

    let response_bytes = fixture(include_str!(
        "fixtures/spec_051/msg-inspect-honor-server-native-mixed-width.hex"
    ));
    let response = SmsgInspectHonorStats {
        player: Guid::new(0x0102_0304_0506_0708),
        lifetime_highest_rank: 1,
        honorable_kills_today: 0x3344,
        honorable_kills_yesterday: 0x7788,
        honor_today: 0xAABB_CCDD,
        honor_yesterday: 0x0102_0304,
        lifetime_honorable_kills: 0xFEED_BEEF,
    };
    assert_eq!(
        SmsgInspectHonorStats::decode_body(&response_bytes).unwrap(),
        response
    );
    assert_eq!(response.encode_body().unwrap(), response_bytes);
    assert_eq!(response.encoded_body_len().unwrap(), 25);
    assert_boundaries(&response_bytes, SmsgInspectHonorStats::decode_body);
    let mut old_six_u32_candidate = response_bytes;
    old_six_u32_candidate.extend_from_slice(&[0xAA; 7]);
    assert!(matches!(
        SmsgInspectHonorStats::decode_body(&old_six_u32_candidate),
        Err(BattlegroundError::Read(ReadError::TrailingBytes { .. }))
    ));

    let credit_bytes = fixture(include_str!("fixtures/spec_051/smsg-pvp-credit.hex"));
    let credit = SmsgPvpCredit {
        honor_points: 0x1122_3344,
        victim: Guid::new(0x0102_0304_0506_0708),
        rank: 0xAABB_CCDD,
    };
    assert_eq!(SmsgPvpCredit::decode_body(&credit_bytes).unwrap(), credit);
    assert_eq!(credit.encode_body().unwrap(), credit_bytes);
    assert_eq!(credit.encoded_body_len().unwrap(), credit_bytes.len());
    assert_boundaries(&credit_bytes, SmsgPvpCredit::decode_body);
}

#[test]
fn pvp_log_client_empty_and_both_server_record_variants_round_trip_literals() {
    let empty = fixture(include_str!(
        "fixtures/spec_051/msg-pvp-log-client-empty.hex"
    ));
    let request = CmsgPvpLogData;
    assert_eq!(CmsgPvpLogData::decode_body(&empty).unwrap(), request);
    assert_eq!(request.encode_body().unwrap(), empty);
    assert_eq!(request.encoded_body_len().unwrap(), empty.len());
    assert_boundaries(&empty, CmsgPvpLogData::decode_body);

    let bg_bytes = fixture(include_str!(
        "fixtures/spec_051/smsg-pvp-log-battleground.hex"
    ));
    let bg = SmsgPvpLogData::new(
        0,
        None,
        1,
        Some(1),
        vec![
            PvpScore::Battleground(BattlegroundPvpScore {
                player: Guid::new(0x0102_0304_0506_0708),
                killing_blows: 1,
                honorable_kills: 2,
                deaths: 3,
                bonus_honor: 4,
                damage_done: 5,
                healing_done: 6,
                objectives: Vec::new(),
            }),
            PvpScore::Battleground(BattlegroundPvpScore {
                player: Guid::new(0x1112_1314_1516_1718),
                killing_blows: 7,
                honorable_kills: 8,
                deaths: 9,
                bonus_honor: 10,
                damage_done: 11,
                healing_done: 12,
                objectives: vec![0xAABB_CCDD, 0x1020_3040],
            }),
        ],
    )
    .unwrap();
    let decoded = SmsgPvpLogData::decode_body(&bg_bytes).unwrap();
    assert_eq!(decoded, bg);
    assert_eq!(decoded.encode_body().unwrap(), bg_bytes);
    assert_eq!(decoded.encoded_body_len().unwrap(), bg_bytes.len());
    assert_boundaries(&bg_bytes, SmsgPvpLogData::decode_body);
}

#[test]
fn arena_pvp_log_preserves_team_strings_and_selected_score_variant() {
    let arena_bytes = fixture(include_str!("fixtures/spec_051/smsg-pvp-log-arena.hex"));
    let teams = [
        ArenaTeamInfo {
            ratings: ArenaTeamRatings {
                team_rating: 1,
                new_team_rating: 2,
                average_matchmaking_rating: 3,
            },
            name: WireCString::try_from_bytes(b"Blue").unwrap(),
        },
        ArenaTeamInfo {
            ratings: ArenaTeamRatings {
                team_rating: 4,
                new_team_rating: 5,
                average_matchmaking_rating: 6,
            },
            name: WireCString::try_from_bytes(b"Red").unwrap(),
        },
    ];
    let arena = SmsgPvpLogData::new(
        1,
        Some(teams.clone()),
        0,
        None,
        vec![PvpScore::Arena(ArenaPvpScore {
            player: Guid::new(0x0102_0304_0506_0708),
            killing_blows: 3,
            team: 0xFF,
            damage_done: 0x1122_3344,
            healing_done: 0x5566_7788,
            objectives: vec![0xDEAD_BEEF],
        })],
    )
    .unwrap();
    let decoded = SmsgPvpLogData::decode_body(&arena_bytes).unwrap();
    assert_eq!(decoded, arena);
    assert_eq!(decoded.encode_body().unwrap(), arena_bytes);
    assert_eq!(decoded.encoded_body_len().unwrap(), arena_bytes.len());
    assert_boundaries(&arena_bytes, SmsgPvpLogData::decode_body);
    assert!(matches!(
        SmsgPvpLogData::new(0, Some(teams), 0, None, Vec::new()),
        Err(BattlegroundError::ConditionalMismatch { .. })
    ));
    assert!(matches!(
        SmsgPvpLogData::new(
            0,
            None,
            0,
            None,
            vec![PvpScore::Arena(ArenaPvpScore {
                player: Guid::default(),
                killing_blows: 0,
                team: 0,
                damage_done: 0,
                healing_done: 0,
                objectives: Vec::new(),
            })]
        ),
        Err(BattlegroundError::VariantMismatch { .. })
    ));
}

#[test]
fn pvp_objective_count_reserves_later_score_before_allocating_values() {
    let body = fixture(include_str!(
        "fixtures/spec_051/malformed-pvp-objective-count-consumes-later-score.hex"
    ));

    assert!(matches!(
        SmsgPvpLogData::decode_body(&body),
        Err(BattlegroundError::Read(ReadError::Truncated {
            needed: 76,
            remaining: 56,
            ..
        }))
    ));

    let arena_body = fixture(include_str!(
        "fixtures/spec_051/malformed-pvp-arena-objective-count-consumes-later-score.hex"
    ));
    assert!(matches!(
        SmsgPvpLogData::decode_body(&arena_body),
        Err(BattlegroundError::Read(ReadError::Truncated {
            needed: 65,
            remaining: 56,
            ..
        }))
    ));
}

#[test]
fn maximum_objective_counts_reject_before_array_allocation() {
    let battleground = fixture(include_str!(
        "fixtures/spec_051/malformed-pvp-bg-objective-count-u32-max.hex"
    ));
    assert_eq!(battleground.len(), 42);
    assert!(matches!(
        SmsgPvpLogData::decode_body(&battleground),
        Err(BattlegroundError::Read(
            ReadError::Truncated { remaining: 0, .. } | ReadError::LengthOverflow { .. }
        ))
    ));

    let arena = fixture(include_str!(
        "fixtures/spec_051/malformed-pvp-arena-objective-count-u32-max.hex"
    ));
    assert_eq!(arena.len(), 57);
    assert!(matches!(
        SmsgPvpLogData::decode_body(&arena),
        Err(BattlegroundError::Read(
            ReadError::Truncated { remaining: 0, .. } | ReadError::LengthOverflow { .. }
        ))
    ));
}

#[test]
fn arena_team_names_accept_native_capacity_and_reject_capacity_plus_one() {
    let maximum_name = WireCString::try_from_bytes(&[b'a'; 95]).unwrap();
    let teams = [
        ArenaTeamInfo {
            ratings: ArenaTeamRatings::default(),
            name: maximum_name.clone(),
        },
        ArenaTeamInfo {
            ratings: ArenaTeamRatings::default(),
            name: maximum_name,
        },
    ];
    let log = SmsgPvpLogData::new(1, Some(teams), 0, None, Vec::new()).unwrap();
    let bytes = log.encode_body().unwrap();
    assert_eq!(log.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(bytes.len(), 222);
    assert_eq!(SmsgPvpLogData::decode_body(&bytes).unwrap(), log);

    let overlong = WireCString::try_from_bytes(&[b'a'; 96]).unwrap();
    assert!(matches!(
        SmsgPvpLogData::new(
            1,
            Some([
                ArenaTeamInfo {
                    ratings: ArenaTeamRatings::default(),
                    name: overlong.clone(),
                },
                ArenaTeamInfo {
                    ratings: ArenaTeamRatings::default(),
                    name: overlong,
                },
            ]),
            0,
            None,
            Vec::new(),
        ),
        Err(BattlegroundError::StringTooLong { maximum: 96, .. })
    ));

    let malformed = fixture(include_str!(
        "fixtures/spec_051/malformed-pvp-arena-team-name-96-content.hex"
    ));
    assert_eq!(malformed.len(), 128);
    assert_eq!(malformed.get(25..121).unwrap(), &[b'a'; 96]);
    assert_eq!(malformed.get(121), Some(&0));
    assert!(matches!(
        SmsgPvpLogData::decode_body(&malformed),
        Err(BattlegroundError::Primitive(PrimitiveError::Read(
            ReadError::MissingTerminator { offset: 25 }
        )))
    ));
}

#[test]
fn player_position_counts_use_u32_and_native_array_bounds() {
    let empty = fixture(include_str!(
        "fixtures/spec_051/msg-player-positions-server-empty.hex"
    ));
    let update = SmsgBattlegroundPlayerPositions::new(Vec::new(), Vec::new()).unwrap();
    assert_eq!(
        SmsgBattlegroundPlayerPositions::decode_body(&empty).unwrap(),
        update
    );
    assert_eq!(update.encode_body().unwrap(), empty);
    assert_eq!(update.encoded_body_len().unwrap(), empty.len());
    assert_boundaries(&empty, SmsgBattlegroundPlayerPositions::decode_body);

    let bytes = fixture(include_str!(
        "fixtures/spec_051/msg-player-positions-server-multiple.hex"
    ));
    let expected = SmsgBattlegroundPlayerPositions::new(
        vec![
            wrath_protocol::world::messages::battleground::PlayerPosition {
                player: Guid::new(0x0102_0304_0506_0708),
                x: F32Bits::from_bits(0x3F80_0000),
                y: F32Bits::from_bits(0x8000_0000),
            },
            wrath_protocol::world::messages::battleground::PlayerPosition {
                player: Guid::new(0x1112_1314_1516_1718),
                x: F32Bits::from_bits(0x7FC0_0001),
                y: F32Bits::from_bits(0xFF80_0000),
            },
        ],
        vec![
            wrath_protocol::world::messages::battleground::PlayerPosition {
                player: Guid::new(0x2122_2324_2526_2728),
                x: F32Bits::from_bits(0),
                y: F32Bits::from_bits(0),
            },
            wrath_protocol::world::messages::battleground::PlayerPosition {
                player: Guid::new(0x3132_3334_3536_3738),
                x: F32Bits::from_bits(0x4000_0000),
                y: F32Bits::from_bits(0x4040_0000),
            },
        ],
    )
    .unwrap();
    let decoded = SmsgBattlegroundPlayerPositions::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encode_body().unwrap(), bytes);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_boundaries(&bytes, SmsgBattlegroundPlayerPositions::decode_body);

    assert!(matches!(
        SmsgBattlegroundPlayerPositions::decode_body(&[41, 0, 0, 0]),
        Err(BattlegroundError::CountLimitExceeded { maximum: 40, .. })
    ));
    assert!(matches!(
        SmsgBattlegroundPlayerPositions::decode_body(&[0, 0, 0, 0, 3, 0, 0, 0]),
        Err(BattlegroundError::CountLimitExceeded { maximum: 2, .. })
    ));
    assert!(matches!(
        SmsgBattlegroundPlayerPositions::decode_body(&[1, 0, 0, 0]),
        Err(BattlegroundError::CountInfeasible { .. })
    ));
}

#[test]
fn teammate_count_requires_carrier_count_before_reserving_records() {
    let body = fixture(include_str!(
        "fixtures/spec_051/malformed-teammate-count-missing-carrier-count.hex"
    ));

    assert!(matches!(
        SmsgBattlegroundPlayerPositions::decode_body(&body),
        Err(BattlegroundError::CountInfeasible {
            field: "teammate positions",
            count: 1,
            required: 20,
            available: 16,
        })
    ));
}

#[test]
fn teammate_position_native_capacity_accepts_forty_records() {
    let mut bytes = vec![0_u8; 648];
    bytes[..4].copy_from_slice(&[40, 0, 0, 0]);
    let decoded = SmsgBattlegroundPlayerPositions::decode_body(&bytes).unwrap();
    assert_eq!(decoded.teammates().len(), 40);
    assert_eq!(decoded.carriers(), &[]);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(decoded.encode_body().unwrap(), bytes);
}

#[test]
fn manager_messages_and_join_requests_match_exact_fixed_width_bodies() {
    let entry = fixture(include_str!(
        "fixtures/spec_051/smsg-battlefield-mgr-entry-invite.hex"
    ));
    let expected = SmsgBattlefieldMgrEntryInvite {
        battle_id: 0x1122_3344,
        area_id: 0x5566_7788,
        accept_time: 0x99AA_BBCC,
    };
    assert_eq!(
        SmsgBattlefieldMgrEntryInvite::decode_body(&entry).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), entry);
    assert_eq!(expected.encoded_body_len().unwrap(), entry.len());
    assert_boundaries(&entry, SmsgBattlefieldMgrEntryInvite::decode_body);

    let entry_response = fixture(include_str!(
        "fixtures/spec_051/cmsg-battlefield-mgr-entry-response.hex"
    ));
    let expected = CmsgBattlefieldMgrEntryInviteResponse {
        battle_id: 0x1122_3344,
        accepted: 0xFE,
    };
    assert_eq!(
        CmsgBattlefieldMgrEntryInviteResponse::decode_body(&entry_response).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), entry_response);
    assert_eq!(expected.encoded_body_len().unwrap(), entry_response.len());
    assert_boundaries(
        &entry_response,
        CmsgBattlefieldMgrEntryInviteResponse::decode_body,
    );

    let entered = fixture(include_str!(
        "fixtures/spec_051/smsg-battlefield-mgr-entered.hex"
    ));
    let expected = SmsgBattlefieldMgrEntered {
        battle_id: 0x1122_3344,
        invited: 0xFE,
        on_offense: 2,
        cleared_afk: 0xFF,
    };
    assert_eq!(
        SmsgBattlefieldMgrEntered::decode_body(&entered).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), entered);
    assert_eq!(expected.encoded_body_len().unwrap(), entered.len());
    assert_boundaries(&entered, SmsgBattlefieldMgrEntered::decode_body);

    let queue_invite = fixture(include_str!(
        "fixtures/spec_051/smsg-battlefield-mgr-queue-invite.hex"
    ));
    let expected = SmsgBattlefieldMgrQueueInvite {
        battle_id: 0x1122_3344,
        warmup: 0xFE,
    };
    assert_eq!(
        SmsgBattlefieldMgrQueueInvite::decode_body(&queue_invite).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), queue_invite);
    assert_eq!(expected.encoded_body_len().unwrap(), queue_invite.len());
    assert_boundaries(&queue_invite, SmsgBattlefieldMgrQueueInvite::decode_body);

    let queue_response = fixture(include_str!(
        "fixtures/spec_051/cmsg-battlefield-mgr-queue-response.hex"
    ));
    let expected = CmsgBattlefieldMgrQueueInviteResponse {
        battle_id: 0x1122_3344,
        accepted: 1,
    };
    assert_eq!(
        CmsgBattlefieldMgrQueueInviteResponse::decode_body(&queue_response).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), queue_response);
    assert_eq!(expected.encoded_body_len().unwrap(), queue_response.len());
    assert_boundaries(
        &queue_response,
        CmsgBattlefieldMgrQueueInviteResponse::decode_body,
    );
}

#[test]
fn battlefield_manager_request_response_and_ejection_messages_are_exact() {
    let queue_request_response = fixture(include_str!(
        "fixtures/spec_051/smsg-battlefield-mgr-queue-request-response.hex"
    ));
    let expected = SmsgBattlefieldMgrQueueRequestResponse {
        battle_id: 0x1122_3344,
        area_id: 0x5566_7788,
        accepted: 0xFE,
        logging_in: 2,
        warmup: 0xFF,
    };
    assert_eq!(
        SmsgBattlefieldMgrQueueRequestResponse::decode_body(&queue_request_response).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), queue_request_response);
    assert_eq!(
        expected.encoded_body_len().unwrap(),
        queue_request_response.len()
    );
    assert_boundaries(
        &queue_request_response,
        SmsgBattlefieldMgrQueueRequestResponse::decode_body,
    );

    let pending = fixture(include_str!(
        "fixtures/spec_051/smsg-battlefield-mgr-eject-pending.hex"
    ));
    let expected = SmsgBattlefieldMgrEjectPending {
        battle_id: 0x1122_3344,
        remove: 0xFE,
    };
    assert_eq!(
        SmsgBattlefieldMgrEjectPending::decode_body(&pending).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), pending);
    assert_eq!(expected.encoded_body_len().unwrap(), pending.len());
    assert_boundaries(&pending, SmsgBattlefieldMgrEjectPending::decode_body);

    let ejected = fixture(include_str!(
        "fixtures/spec_051/smsg-battlefield-mgr-ejected.hex"
    ));
    let expected = SmsgBattlefieldMgrEjected {
        battle_id: 0x1122_3344,
        reason: 0xFE,
        battle_status: 2,
        relocated: 0xFF,
    };
    assert_eq!(
        SmsgBattlefieldMgrEjected::decode_body(&ejected).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), ejected);
    assert_eq!(expected.encoded_body_len().unwrap(), ejected.len());
    assert_boundaries(&ejected, SmsgBattlefieldMgrEjected::decode_body);
}

#[test]
fn battlefield_manager_exit_state_and_queue_request_are_exact() {
    let exit = fixture(include_str!(
        "fixtures/spec_051/cmsg-battlefield-mgr-exit-request.hex"
    ));
    let expected = CmsgBattlefieldMgrExitRequest {
        battle_id: 0x1122_3344,
    };
    assert_eq!(
        CmsgBattlefieldMgrExitRequest::decode_body(&exit).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), exit);
    assert_eq!(expected.encoded_body_len().unwrap(), exit.len());
    assert_boundaries(&exit, CmsgBattlefieldMgrExitRequest::decode_body);

    let state = fixture(include_str!(
        "fixtures/spec_051/smsg-battlefield-mgr-state-change.hex"
    ));
    let expected = SmsgBattlefieldMgrStateChange {
        old_state: 0x1122_3344,
        new_state: 0x5566_7788,
    };
    assert_eq!(
        SmsgBattlefieldMgrStateChange::decode_body(&state).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), state);
    assert_eq!(expected.encoded_body_len().unwrap(), state.len());
    assert_boundaries(&state, SmsgBattlefieldMgrStateChange::decode_body);

    let request = fixture(include_str!(
        "fixtures/spec_051/cmsg-battlefield-mgr-queue-request.hex"
    ));
    let expected = CmsgBattlefieldMgrQueueRequest {
        battle_id: 0x1122_3344,
    };
    assert_eq!(
        CmsgBattlefieldMgrQueueRequest::decode_body(&request).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), request);
    assert_eq!(expected.encoded_body_len().unwrap(), request.len());
    assert_boundaries(&request, CmsgBattlefieldMgrQueueRequest::decode_body);
}

#[test]
fn battlemaster_greeting_and_join_requests_match_exact_widths() {
    let hello = fixture(include_str!(
        "fixtures/spec_051/cmsg-battlemaster-hello.hex"
    ));
    let expected = CmsgBattlemasterHello {
        battlemaster: Guid::new(0x0102_0304_0506_0708),
    };
    assert_eq!(
        CmsgBattlemasterHello::decode_body(&hello).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), hello);
    assert_eq!(expected.encoded_body_len().unwrap(), hello.len());
    assert_boundaries(&hello, CmsgBattlemasterHello::decode_body);

    let bg_join = fixture(include_str!("fixtures/spec_051/cmsg-battlemaster-join.hex"));
    let expected = CmsgBattlemasterJoin {
        battlemaster: Guid::new(0x0102_0304_0506_0708),
        battleground_type: 0x1122_3344,
        instance_id: 0xAABB_CCDD,
        join_as_group: 0xFF,
    };
    assert_eq!(
        CmsgBattlemasterJoin::decode_body(&bg_join).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), bg_join);
    assert_eq!(expected.encoded_body_len().unwrap(), bg_join.len());
    assert_boundaries(&bg_join, CmsgBattlemasterJoin::decode_body);

    let arena_join = fixture(include_str!(
        "fixtures/spec_051/cmsg-battlemaster-join-arena.hex"
    ));
    let expected = CmsgBattlemasterJoinArena {
        battlemaster: Guid::new(0x0102_0304_0506_0708),
        arena_index: 3,
        as_group: 0xFE,
        rated: 1,
    };
    assert_eq!(
        CmsgBattlemasterJoinArena::decode_body(&arena_join).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), arena_join);
    assert_eq!(expected.encoded_body_len().unwrap(), arena_join.len());
    assert_boundaries(&arena_join, CmsgBattlemasterJoinArena::decode_body);
}

#[test]
fn quest_pvp_kill_decodes_exact_three_word_body() {
    let bytes = fixture(include_str!(
        "fixtures/spec_051/smsg-quest-pvp-kill-three-u32.hex"
    ));
    let expected = SmsgQuestUpdateAddPvpKill {
        quest_id: 0x0102_0304,
        kill_count: 0xA1B2_C3D4,
        required_count: 0x5566_7788,
    };
    let decoded = SmsgQuestUpdateAddPvpKill::decode_body(&bytes).unwrap();
    assert_eq!(decoded, expected);
    assert_eq!(decoded.encoded_body_len().unwrap(), 12);
    assert_eq!(decoded.encoded_body_len().unwrap(), bytes.len());
    assert_eq!(expected.encode_body().unwrap(), bytes);
    assert_boundaries(&bytes, SmsgQuestUpdateAddPvpKill::decode_body);
}

#[test]
fn pvp_afk_queue_removed_and_empty_handlers_have_exact_layouts() {
    let report = fixture(include_str!("fixtures/spec_051/cmsg-report-pvp-afk.hex"));
    let expected = CmsgReportPvpAfk {
        player: Guid::new(0x0102_0304_0506_0708),
    };
    assert_eq!(CmsgReportPvpAfk::decode_body(&report).unwrap(), expected);
    assert_eq!(expected.encode_body().unwrap(), report);
    assert_eq!(expected.encoded_body_len().unwrap(), report.len());
    assert_boundaries(&report, CmsgReportPvpAfk::decode_body);

    let result = fixture(include_str!(
        "fixtures/spec_051/smsg-report-pvp-afk-result.hex"
    ));
    let expected = SmsgReportPvpAfkResult {
        result: 5,
        unknown1: 6,
        unknown2: 7,
        player: Guid::new(0x0102_0304_0506_0708),
    };
    assert_eq!(
        SmsgReportPvpAfkResult::decode_body(&result).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), result);
    assert_eq!(expected.encoded_body_len().unwrap(), result.len());
    assert_boundaries(&result, SmsgReportPvpAfkResult::decode_body);

    let removed = fixture(include_str!(
        "fixtures/spec_051/smsg-removed-from-pvp-queue.hex"
    ));
    let expected = SmsgRemovedFromPvpQueue {
        reason: 0xA1B2_C3D4,
    };
    assert_eq!(
        SmsgRemovedFromPvpQueue::decode_body(&removed).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), removed);
    assert_eq!(expected.encoded_body_len().unwrap(), removed.len());
    assert_boundaries(&removed, SmsgRemovedFromPvpQueue::decode_body);
    let zero = fixture(include_str!(
        "fixtures/spec_051/smsg-removed-from-pvp-queue-zero.hex"
    ));
    let expected = SmsgRemovedFromPvpQueue { reason: 0 };
    assert_eq!(
        SmsgRemovedFromPvpQueue::decode_body(&zero).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), zero);
    assert_eq!(expected.encoded_body_len().unwrap(), zero.len());

    let reason_one = fixture(include_str!("fixtures/spec_051/smsg-pvp-queue-removed.hex"));
    let expected = SmsgRemovedFromPvpQueue { reason: 1 };
    assert_eq!(
        SmsgRemovedFromPvpQueue::decode_body(&reason_one).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), reason_one);
    assert_eq!(expected.encoded_body_len().unwrap(), reason_one.len());
}

#[test]
fn pvp_score_array_accepts_eighty_records_and_rejects_eighty_one() {
    let mut maximum_body = vec![0_u8; 2_886];
    maximum_body[2..6].copy_from_slice(&[80, 0, 0, 0]);
    let decoded = SmsgPvpLogData::decode_body(&maximum_body).unwrap();
    assert_eq!(decoded.scores().len(), 80);
    assert_eq!(decoded.encoded_body_len().unwrap(), maximum_body.len());
    assert_eq!(decoded.encode_body().unwrap(), maximum_body);

    assert!(matches!(
        SmsgPvpLogData::decode_body(&[0, 0, 81, 0, 0, 0]),
        Err(BattlegroundError::CountLimitExceeded { maximum: 80, .. })
    ));
}

#[test]
fn active_empty_battleground_handlers_require_empty_bodies() {
    let empty_denied = fixture(include_str!(
        "fixtures/spec_051/smsg-battlefield-port-denied-empty.hex"
    ));
    assert_eq!(
        SmsgBattlefieldPortDenied::decode_body(&empty_denied).unwrap(),
        SmsgBattlefieldPortDenied
    );
    assert_eq!(
        SmsgBattlefieldPortDenied.encode_body().unwrap(),
        empty_denied
    );
    assert_eq!(
        SmsgBattlefieldPortDenied.encoded_body_len().unwrap(),
        empty_denied.len()
    );
    assert_boundaries(&empty_denied, SmsgBattlefieldPortDenied::decode_body);

    let throttled = fixture(include_str!(
        "fixtures/spec_051/smsg-battleground-info-throttled-empty.hex"
    ));
    assert_eq!(
        SmsgBattlegroundInfoThrottled::decode_body(&throttled).unwrap(),
        SmsgBattlegroundInfoThrottled
    );
    assert_eq!(
        SmsgBattlegroundInfoThrottled.encode_body().unwrap(),
        throttled
    );
    assert_eq!(
        SmsgBattlegroundInfoThrottled.encoded_body_len().unwrap(),
        throttled.len()
    );
    assert_boundaries(&throttled, SmsgBattlegroundInfoThrottled::decode_body);

    let status = fixture(include_str!(
        "fixtures/spec_051/cmsg-battlefield-status-empty.hex"
    ));
    assert_eq!(
        CmsgBattlefieldStatus::decode_body(&status).unwrap(),
        CmsgBattlefieldStatus
    );
    assert_eq!(CmsgBattlefieldStatus.encode_body().unwrap(), status);
    assert_eq!(
        CmsgBattlefieldStatus.encoded_body_len().unwrap(),
        status.len()
    );
    assert_boundaries(&status, CmsgBattlefieldStatus::decode_body);

    let joined = fixture(include_str!("fixtures/spec_051/smsg-player-joined.hex"));
    let expected = SmsgBattlegroundPlayerJoined {
        player: Guid::new(0x0102_0304_0506_0708),
    };
    assert_eq!(
        SmsgBattlegroundPlayerJoined::decode_body(&joined).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), joined);
    assert_eq!(expected.encoded_body_len().unwrap(), joined.len());
    assert_boundaries(&joined, SmsgBattlegroundPlayerJoined::decode_body);

    let left = fixture(include_str!("fixtures/spec_051/smsg-player-left.hex"));
    let expected = SmsgBattlegroundPlayerLeft {
        player: Guid::new(0x1112_1314_1516_1718),
    };
    assert_eq!(
        SmsgBattlegroundPlayerLeft::decode_body(&left).unwrap(),
        expected
    );
    assert_eq!(expected.encode_body().unwrap(), left);
    assert_eq!(expected.encoded_body_len().unwrap(), left.len());
    assert_boundaries(&left, SmsgBattlegroundPlayerLeft::decode_body);

    let positions = fixture(include_str!(
        "fixtures/spec_051/msg-player-positions-client-empty.hex"
    ));
    assert_eq!(
        CmsgBattlegroundPlayerPositions::decode_body(&positions).unwrap(),
        CmsgBattlegroundPlayerPositions
    );
    assert_eq!(
        CmsgBattlegroundPlayerPositions.encode_body().unwrap(),
        positions
    );
    assert_eq!(
        CmsgBattlegroundPlayerPositions.encoded_body_len().unwrap(),
        positions.len()
    );
    assert_boundaries(&positions, CmsgBattlegroundPlayerPositions::decode_body);
}

#[test]
fn arbitrary_inputs_never_panic_and_successful_decodes_reencode_exactly() {
    proptest!(|(bytes in proptest::collection::vec(any::<u8>(), 0..2048))| {
        let checks = [
            verify_arbitrary_decode(&bytes, BattlefieldQueueData::decode(&bytes), BattlefieldQueueData::encode),
            verify_arbitrary_decode(&bytes, CmsgBattlefieldList::decode_body(&bytes), CmsgBattlefieldList::encode_body),
            verify_arbitrary_decode(&bytes, CmsgTogglePvp::decode_body(&bytes), CmsgTogglePvp::encode_body),
            verify_arbitrary_decode(&bytes, CmsgBattlefieldStatus::decode_body(&bytes), CmsgBattlefieldStatus::encode_body),
            verify_arbitrary_decode(&bytes, CmsgBattlefieldPort::decode_body(&bytes), CmsgBattlefieldPort::encode_body),
            verify_arbitrary_decode(&bytes, CmsgInspectHonorStats::decode_body(&bytes), CmsgInspectHonorStats::encode_body),
            verify_arbitrary_decode(&bytes, CmsgBattlemasterHello::decode_body(&bytes), CmsgBattlemasterHello::encode_body),
            verify_arbitrary_decode(&bytes, CmsgPvpLogData::decode_body(&bytes), CmsgPvpLogData::encode_body),
            verify_arbitrary_decode(&bytes, CmsgLeaveBattlefield::decode_body(&bytes), CmsgLeaveBattlefield::encode_body),
            verify_arbitrary_decode(&bytes, CmsgAreaSpiritHealerQueue::decode_body(&bytes), CmsgAreaSpiritHealerQueue::encode_body),
            verify_arbitrary_decode(&bytes, CmsgBattlegroundPlayerPositions::decode_body(&bytes), CmsgBattlegroundPlayerPositions::encode_body),
            verify_arbitrary_decode(&bytes, CmsgBattlemasterJoin::decode_body(&bytes), CmsgBattlemasterJoin::encode_body),
            verify_arbitrary_decode(&bytes, CmsgBattlemasterJoinArena::decode_body(&bytes), CmsgBattlemasterJoinArena::encode_body),
            verify_arbitrary_decode(&bytes, CmsgReportPvpAfk::decode_body(&bytes), CmsgReportPvpAfk::encode_body),
            verify_arbitrary_decode(&bytes, CmsgBattlefieldMgrQueueRequest::decode_body(&bytes), CmsgBattlefieldMgrQueueRequest::encode_body),
            verify_arbitrary_decode(&bytes, SmsgBattlegroundPlayerPositions::decode_body(&bytes), SmsgBattlegroundPlayerPositions::encode_body),
            verify_arbitrary_decode(&bytes, SmsgAreaSpiritHealerTime::decode_body(&bytes), SmsgAreaSpiritHealerTime::encode_body),
            verify_arbitrary_decode(&bytes, SmsgBattlegroundPlayerJoined::decode_body(&bytes), SmsgBattlegroundPlayerJoined::encode_body),
            verify_arbitrary_decode(&bytes, SmsgBattlegroundPlayerLeft::decode_body(&bytes), SmsgBattlegroundPlayerLeft::encode_body),
            verify_arbitrary_decode(&bytes, SmsgBattlefieldPortDenied::decode_body(&bytes), SmsgBattlefieldPortDenied::encode_body),
            verify_arbitrary_decode(&bytes, SmsgRemovedFromPvpQueue::decode_body(&bytes), SmsgRemovedFromPvpQueue::encode_body),
            verify_arbitrary_decode(&bytes, SmsgPvpCredit::decode_body(&bytes), SmsgPvpCredit::encode_body),
            verify_arbitrary_decode(&bytes, SmsgPvpLogData::decode_body(&bytes), SmsgPvpLogData::encode_body),
            verify_arbitrary_decode(&bytes, SmsgReportPvpAfkResult::decode_body(&bytes), SmsgReportPvpAfkResult::encode_body),
            verify_arbitrary_decode(&bytes, SmsgQuestUpdateAddPvpKill::decode_body(&bytes), SmsgQuestUpdateAddPvpKill::encode_body),
            verify_arbitrary_decode(&bytes, SmsgBattlegroundInfoThrottled::decode_body(&bytes), SmsgBattlegroundInfoThrottled::encode_body),
            verify_arbitrary_decode(&bytes, SmsgBattlefieldMgrEntryInvite::decode_body(&bytes), SmsgBattlefieldMgrEntryInvite::encode_body),
            verify_arbitrary_decode(&bytes, CmsgBattlefieldMgrEntryInviteResponse::decode_body(&bytes), CmsgBattlefieldMgrEntryInviteResponse::encode_body),
            verify_arbitrary_decode(&bytes, SmsgBattlefieldMgrEntered::decode_body(&bytes), SmsgBattlefieldMgrEntered::encode_body),
            verify_arbitrary_decode(&bytes, SmsgBattlefieldMgrQueueInvite::decode_body(&bytes), SmsgBattlefieldMgrQueueInvite::encode_body),
            verify_arbitrary_decode(&bytes, CmsgBattlefieldMgrQueueInviteResponse::decode_body(&bytes), CmsgBattlefieldMgrQueueInviteResponse::encode_body),
            verify_arbitrary_decode(&bytes, SmsgBattlefieldMgrQueueRequestResponse::decode_body(&bytes), SmsgBattlefieldMgrQueueRequestResponse::encode_body),
            verify_arbitrary_decode(&bytes, SmsgBattlefieldMgrEjectPending::decode_body(&bytes), SmsgBattlefieldMgrEjectPending::encode_body),
            verify_arbitrary_decode(&bytes, SmsgBattlefieldMgrEjected::decode_body(&bytes), SmsgBattlefieldMgrEjected::encode_body),
            verify_arbitrary_decode(&bytes, CmsgBattlefieldMgrExitRequest::decode_body(&bytes), CmsgBattlefieldMgrExitRequest::encode_body),
            verify_arbitrary_decode(&bytes, SmsgBattlefieldMgrStateChange::decode_body(&bytes), SmsgBattlefieldMgrStateChange::encode_body),
            verify_arbitrary_decode(&bytes, SmsgInspectHonorStats::decode_body(&bytes), SmsgInspectHonorStats::encode_body),
            verify_arbitrary_decode(&bytes, SmsgBattlefieldList::decode_body(&bytes), SmsgBattlefieldList::encode_body),
            verify_arbitrary_decode(&bytes, SmsgBattlefieldStatus::decode_body(&bytes), SmsgBattlefieldStatus::encode_body),
        ];
        prop_assert!(checks.into_iter().all(|preserves| preserves));
    });
}

fn verify_arbitrary_decode<T, E>(
    input: &[u8],
    decoded: Result<T, E>,
    encode: fn(&T) -> Result<Vec<u8>, E>,
) -> bool {
    match decoded {
        Ok(value) => encode(&value).is_ok_and(|encoded| encoded.as_slice() == input),
        Err(_) => true,
    }
}
