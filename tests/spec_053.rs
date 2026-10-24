//! SPEC-053 exact-body fixtures, truncation, and arbitrary-input checks.

use std::fmt::Debug;

use wrath_protocol::codec::ReadError;
use wrath_protocol::types::{F32Bits, Guid, WireCString};
use wrath_protocol::world::messages::lfg::LfgError;
use wrath_protocol::world::messages::lfg::{
    CmsgLfdPlayerLockInfoRequest, CmsgLfgGetStatus, CmsgLfgJoin, CmsgLfgLeave,
    CmsgLfgProposalResult, CmsgLfgSetBootVote, CmsgLfgSetRoles, CmsgSearchLfgJoin,
    CmsgSearchLfgLeave, CmsgSetLfgComment, KickReasonContext, LfgListCharacterInfo, LfgListGroup,
    LfgListPlayer, LfgLock, LfgPartyMemberLocks, LfgPartyQueueState, LfgPlayerDungeonInfo,
    LfgPlayerQueueState, LfgProposalMember, LfgQueueStatus, LfgRewardItem, LfgRoleCheckMember,
    SmsgKickReason, SmsgLfgBootProposalUpdate, SmsgLfgDisabled, SmsgLfgJoinResult,
    SmsgLfgOfferContinue, SmsgLfgPartyInfo, SmsgLfgPlayerInfo, SmsgLfgPlayerReward,
    SmsgLfgProposalUpdate, SmsgLfgQueueStatus, SmsgLfgRoleCheckUpdate, SmsgLfgRoleChosen,
    SmsgLfgUpdateParty, SmsgLfgUpdatePlayer, SmsgLfgUpdateSearch, SmsgOpenLfgDungeonFinder,
    SmsgUpdateLfgList,
};

const FIXTURES: &str = include_str!("fixtures/spec_053/bodies.hex");

#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture rows contain valid hexadecimal octets"
)]
#[expect(
    clippy::panic,
    reason = "a missing fixture is a test-definition failure"
)]
fn fixture(name: &str) -> Vec<u8> {
    FIXTURES
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(fixture_id, _)| {
            fixture_id
                .split_once('|')
                .map_or(*fixture_id, |(canonical, _)| canonical)
                == name
        })
        .map_or_else(
            || panic!("missing fixture {name}"),
            |(_, hex)| {
                hex.split_whitespace()
                    .map(|octet| u8::from_str_radix(octet, 16).unwrap())
                    .collect()
            },
        )
}

#[expect(clippy::expect_used, reason = "test strings contain no interior NUL")]
fn wire_string(value: &[u8]) -> WireCString {
    WireCString::try_from_bytes(value).expect("fixture string has no interior NUL")
}

#[expect(
    clippy::expect_used,
    reason = "fixture bytes are independent, reviewed valid layouts"
)]
fn verify<T, D, E, L>(
    fixture_id: &str,
    decode: D,
    encode: E,
    encoded_len: L,
    valid_short_prefixes: &[usize],
) where
    T: Debug,
    D: Fn(&[u8]) -> Result<T, LfgError>,
    E: Fn(&T) -> Result<Vec<u8>, LfgError>,
    L: Fn(&T) -> Result<usize, LfgError>,
{
    let body = fixture(fixture_id);
    let decoded = decode(&body).expect("independent fixture matches native layout");
    assert_eq!(
        encoded_len(&decoded).expect("body size is representable"),
        body.len(),
        "encoded length for {fixture_id}"
    );
    assert_eq!(
        encode(&decoded).expect("decoded value encodes"),
        body,
        "encoded bytes match independent fixture {fixture_id}"
    );

    for end in 0..body.len() {
        if valid_short_prefixes.contains(&end) {
            continue;
        }
        let prefix = body.get(..end).expect("prefix boundary is within fixture");
        assert!(
            decode(prefix).is_err(),
            "truncated {fixture_id} prefix of {end} bytes unexpectedly decoded"
        );
    }
    let mut trailing = body;
    trailing.extend_from_slice(&[0xEE, 0xEE]);
    assert!(
        decode(&trailing).is_err(),
        "complete-body decoder accepted suffix for {fixture_id}"
    );
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one fixture registry runs each body through exact-byte and boundary checks"
)]
fn every_admitted_lfg_direction_has_an_independent_body_fixture() {
    verify::<CmsgLfgGetStatus, _, _, _>(
        "S053-0296-CS-GET-STATUS-EMPTY",
        CmsgLfgGetStatus::decode_body,
        |m| (*m).encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
    verify::<CmsgLfgJoin, _, _, _>(
        "S053-035C-CS-JOIN-MIXED",
        CmsgLfgJoin::decode_body,
        CmsgLfgJoin::encode_body,
        CmsgLfgJoin::encoded_body_len,
        &[],
    );
    verify::<CmsgLfgJoin, _, _, _>(
        "S053-035C-CS-JOIN-ZERO-SLOTS",
        CmsgLfgJoin::decode_body,
        CmsgLfgJoin::encode_body,
        CmsgLfgJoin::encoded_body_len,
        &[],
    );
    verify::<CmsgLfgLeave, _, _, _>(
        "S053-035D-CS-LEAVE-EMPTY",
        CmsgLfgLeave::decode_body,
        |m| (*m).encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
    verify::<CmsgSearchLfgJoin, _, _, _>(
        "S053-035E-CS-SEARCH-JOIN",
        CmsgSearchLfgJoin::decode_body,
        |m| (*m).encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
    verify::<CmsgSearchLfgLeave, _, _, _>(
        "S053-035F-CS-SEARCH-LEAVE",
        CmsgSearchLfgLeave::decode_body,
        |m| (*m).encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
    verify::<CmsgLfgProposalResult, _, _, _>(
        "S053-0362-CS-PROPOSAL-RESULT-RAW",
        CmsgLfgProposalResult::decode_body,
        |m| (*m).encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
    verify::<CmsgSetLfgComment, _, _, _>(
        "S053-0366-CS-SET-COMMENT",
        CmsgSetLfgComment::decode_body,
        CmsgSetLfgComment::encode_body,
        CmsgSetLfgComment::encoded_body_len,
        &[],
    );
    verify::<CmsgLfgSetRoles, _, _, _>(
        "S053-036A-CS-SET-ROLES-UNKNOWN-BITS",
        CmsgLfgSetRoles::decode_body,
        |m| (*m).encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
    verify::<CmsgLfgSetBootVote, _, _, _>(
        "S053-036C-CS-BOOT-VOTE-NO",
        CmsgLfgSetBootVote::decode_body,
        |m| (*m).encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
    verify::<CmsgLfdPlayerLockInfoRequest, _, _, _>(
        "S053-036E-CS-PLAYER-LOCK-REQUEST-EMPTY",
        CmsgLfdPlayerLockInfoRequest::decode_body,
        |m| (*m).encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );

    verify::<SmsgLfgPlayerReward, _, _, _>(
        "S053-01FF-SC-PLAYER-REWARD-ONE-ITEM",
        SmsgLfgPlayerReward::decode_body,
        SmsgLfgPlayerReward::encode_body,
        SmsgLfgPlayerReward::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgPlayerReward, _, _, _>(
        "S053-01FF-SC-PLAYER-REWARD-ZERO-ITEMS",
        SmsgLfgPlayerReward::decode_body,
        SmsgLfgPlayerReward::encode_body,
        SmsgLfgPlayerReward::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgOfferContinue, _, _, _>(
        "S053-0293-SC-OFFER-CONTINUE",
        SmsgLfgOfferContinue::decode_body,
        |m| (*m).encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
    verify::<SmsgLfgRoleChosen, _, _, _>(
        "S053-02BB-SC-ROLE-CHOSEN-RAW",
        SmsgLfgRoleChosen::decode_body,
        |m| (*m).encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
    verify::<SmsgUpdateLfgList, _, _, _>(
        "S053-0360-SC-UPDATE-LIST-FULL-EMPTY",
        SmsgUpdateLfgList::decode_body,
        SmsgUpdateLfgList::encode_body,
        SmsgUpdateLfgList::encoded_body_len,
        &[],
    );
    verify::<SmsgUpdateLfgList, _, _, _>(
        "S053-0360-SC-UPDATE-LIST-FULL-GROUP-PLAYER-ALL-FLAGS",
        SmsgUpdateLfgList::decode_body,
        SmsgUpdateLfgList::encode_body,
        SmsgUpdateLfgList::encoded_body_len,
        &[],
    );
    verify::<SmsgUpdateLfgList, _, _, _>(
        "S053-0360-SC-UPDATE-LIST-INCREMENTAL-DELETE",
        SmsgUpdateLfgList::decode_body,
        SmsgUpdateLfgList::encode_body,
        SmsgUpdateLfgList::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgProposalUpdate, _, _, _>(
        "S053-0361-SC-PROPOSAL-ONE-MEMBER",
        SmsgLfgProposalUpdate::decode_body,
        SmsgLfgProposalUpdate::encode_body,
        SmsgLfgProposalUpdate::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgProposalUpdate, _, _, _>(
        "S053-0361-SC-PROPOSAL-ZERO-MEMBERS",
        SmsgLfgProposalUpdate::decode_body,
        SmsgLfgProposalUpdate::encode_body,
        SmsgLfgProposalUpdate::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgProposalUpdate, _, _, _>(
        "S053-0361-SC-PROPOSAL-FIVE-MEMBERS",
        SmsgLfgProposalUpdate::decode_body,
        SmsgLfgProposalUpdate::encode_body,
        SmsgLfgProposalUpdate::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgRoleCheckUpdate, _, _, _>(
        "S053-0363-SC-ROLE-CHECK-ONE-MEMBER",
        SmsgLfgRoleCheckUpdate::decode_body,
        SmsgLfgRoleCheckUpdate::encode_body,
        SmsgLfgRoleCheckUpdate::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgRoleCheckUpdate, _, _, _>(
        "S053-0363-SC-ROLE-CHECK-ZERO-COUNTS",
        SmsgLfgRoleCheckUpdate::decode_body,
        SmsgLfgRoleCheckUpdate::encode_body,
        SmsgLfgRoleCheckUpdate::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgJoinResult, _, _, _>(
        "S053-0364-SC-JOIN-RESULT-PLAIN",
        SmsgLfgJoinResult::decode_body,
        SmsgLfgJoinResult::encode_body,
        SmsgLfgJoinResult::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgJoinResult, _, _, _>(
        "S053-0364-SC-JOIN-RESULT-LOCK-TAIL",
        SmsgLfgJoinResult::decode_body,
        SmsgLfgJoinResult::encode_body,
        SmsgLfgJoinResult::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgJoinResult, _, _, _>(
        "S053-0364-SC-JOIN-RESULT-LOCK-TAIL-ZERO-MEMBERS",
        SmsgLfgJoinResult::decode_body,
        SmsgLfgJoinResult::encode_body,
        SmsgLfgJoinResult::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgQueueStatus, _, _, _>(
        "S053-0365-SC-QUEUE-STATUS-NATIVE-ORDER",
        SmsgLfgQueueStatus::decode_body,
        |m| (*m).encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
    verify::<SmsgLfgUpdatePlayer, _, _, _>(
        "S053-0367-SC-UPDATE-PLAYER-NOT-JOINED",
        SmsgLfgUpdatePlayer::decode_body,
        SmsgLfgUpdatePlayer::encode_body,
        SmsgLfgUpdatePlayer::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgUpdatePlayer, _, _, _>(
        "S053-0367-SC-UPDATE-PLAYER-JOINED",
        SmsgLfgUpdatePlayer::decode_body,
        SmsgLfgUpdatePlayer::encode_body,
        SmsgLfgUpdatePlayer::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgUpdatePlayer, _, _, _>(
        "S053-0367-SC-UPDATE-PLAYER-JOINED-ZERO-STATE",
        SmsgLfgUpdatePlayer::decode_body,
        SmsgLfgUpdatePlayer::encode_body,
        SmsgLfgUpdatePlayer::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgUpdateParty, _, _, _>(
        "S053-0368-SC-UPDATE-PARTY-NOT-JOINED",
        SmsgLfgUpdateParty::decode_body,
        SmsgLfgUpdateParty::encode_body,
        SmsgLfgUpdateParty::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgUpdateParty, _, _, _>(
        "S053-0368-SC-UPDATE-PARTY-JOINED-THREE-ROLES",
        SmsgLfgUpdateParty::decode_body,
        SmsgLfgUpdateParty::encode_body,
        SmsgLfgUpdateParty::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgUpdateParty, _, _, _>(
        "S053-0368-SC-UPDATE-PARTY-JOINED-ZERO-STATE",
        SmsgLfgUpdateParty::decode_body,
        SmsgLfgUpdateParty::encode_body,
        SmsgLfgUpdateParty::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgUpdateSearch, _, _, _>(
        "S053-0369-SC-UPDATE-SEARCH-RAW",
        SmsgLfgUpdateSearch::decode_body,
        |m| (*m).encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
    verify::<SmsgLfgBootProposalUpdate, _, _, _>(
        "S053-036D-SC-BOOT-PROPOSAL",
        SmsgLfgBootProposalUpdate::decode_body,
        SmsgLfgBootProposalUpdate::encode_body,
        SmsgLfgBootProposalUpdate::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgPlayerInfo, _, _, _>(
        "S053-036F-SC-PLAYER-INFO-ZERO-COUNTS",
        SmsgLfgPlayerInfo::decode_body,
        SmsgLfgPlayerInfo::encode_body,
        SmsgLfgPlayerInfo::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgPlayerInfo, _, _, _>(
        "S053-036F-SC-PLAYER-INFO-NESTED-REWARD-LOCK",
        SmsgLfgPlayerInfo::decode_body,
        SmsgLfgPlayerInfo::encode_body,
        SmsgLfgPlayerInfo::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgPlayerInfo, _, _, _>(
        "S053-036F-SC-PLAYER-INFO-MULTI-REWARDS-LOCKS",
        SmsgLfgPlayerInfo::decode_body,
        SmsgLfgPlayerInfo::encode_body,
        SmsgLfgPlayerInfo::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgPartyInfo, _, _, _>(
        "S053-0372-SC-PARTY-INFO-NESTED-LOCK",
        SmsgLfgPartyInfo::decode_body,
        SmsgLfgPartyInfo::encode_body,
        SmsgLfgPartyInfo::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgPartyInfo, _, _, _>(
        "S053-0372-SC-PARTY-INFO-MULTI-MEMBER-LOCKS",
        SmsgLfgPartyInfo::decode_body,
        SmsgLfgPartyInfo::encode_body,
        SmsgLfgPartyInfo::encoded_body_len,
        &[],
    );
    verify::<SmsgLfgDisabled, _, _, _>(
        "S053-0398-SC-LFG-DISABLED-EMPTY",
        SmsgLfgDisabled::decode_body,
        |m| (*m).encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
    verify::<SmsgKickReason, _, _, _>(
        "S053-03C5-SC-KICK-REASON-EMPTY",
        |body| SmsgKickReason::decode_body(body, KickReasonContext::InactiveOrSuspended),
        |m| (*m).encode_body(),
        |message| (*message).encoded_body_len(),
        &[],
    );
    verify::<SmsgKickReason, _, _, _>(
        "S053-03C5-SC-KICK-REASON-BYTE",
        |body| SmsgKickReason::decode_body(body, KickReasonContext::InactiveOrSuspended),
        |m| (*m).encode_body(),
        |message| (*message).encoded_body_len(),
        &[0],
    );
    verify::<SmsgKickReason, _, _, _>(
        "S053-03C5-SC-KICK-REASON-SEED",
        |body| SmsgKickReason::decode_body(body, KickReasonContext::Active),
        |m| (*m).encode_body(),
        |message| (*message).encoded_body_len(),
        &[0, 1],
    );

    verify::<SmsgOpenLfgDungeonFinder, _, _, _>(
        "S053-0515-SC-OPEN-FROM-GOSSIP-SLOT-0x01020304-READ",
        SmsgOpenLfgDungeonFinder::decode_body,
        |m| m.encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
    verify::<SmsgOpenLfgDungeonFinder, _, _, _>(
        "S053-0515-SC-OPEN-FROM-GOSSIP-SLOT-ZERO-READ",
        SmsgOpenLfgDungeonFinder::decode_body,
        |m| m.encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
    verify::<SmsgOpenLfgDungeonFinder, _, _, _>(
        "S053-0515-SC-OPEN-FROM-GOSSIP-SLOT-U32-MAX-READ",
        SmsgOpenLfgDungeonFinder::decode_body,
        |m| m.encode_body(),
        |m| Ok(m.encoded_body_len()),
        &[],
    );
}

#[test]
fn corrected_native_layouts_keep_distinct_fields() {
    let join = CmsgLfgJoin::decode_body(&fixture("S053-035C-CS-JOIN-MIXED"))
        .expect("native join request decodes");
    assert_eq!(join.roles, 0x0102_0304);
    assert_eq!(join.slots, vec![0x1122_3344, 0xAABB_CCDD]);
    assert_eq!(join.needs_count, 3);
    assert_eq!(join.needs, [0x10, 0x20, 0x40]);

    let result = SmsgLfgJoinResult::decode_body(&fixture("S053-0364-SC-JOIN-RESULT-LOCK-TAIL"))
        .expect("result six contains explicit party-lock count");
    let members = result.party_members.expect("result six selects party tail");
    assert_eq!(members.len(), 1);
    assert_eq!(members.first().expect("one member").locks.len(), 1);

    let five_proposals =
        SmsgLfgProposalUpdate::decode_body(&fixture("S053-0361-SC-PROPOSAL-FIVE-MEMBERS"))
            .expect("native fixed proposal array accepts five members");
    assert_eq!(five_proposals.members.len(), 5);

    let queue = SmsgLfgQueueStatus::decode_body(&fixture("S053-0365-SC-QUEUE-STATUS-NATIVE-ORDER"))
        .expect("queue fields decode in native order");
    assert_eq!(queue.status.average_wait, -2);
    assert_eq!(queue.status.tank_wait, 0x1122_3344);
    assert_eq!(queue.status.healer_wait, -4);
    assert_eq!(queue.status.damage_wait, 0x5566_7788);
    assert_eq!(queue.status.player_wait, -6);

    let party =
        SmsgLfgUpdateParty::decode_body(&fixture("S053-0368-SC-UPDATE-PARTY-JOINED-THREE-ROLES"))
            .expect("native party update includes three role bytes");
    assert_eq!(
        party.queue_state.expect("joined state present").roles,
        [6, 7, 8]
    );

    let list = SmsgUpdateLfgList::decode_body(&fixture(
        "S053-0360-SC-UPDATE-LIST-FULL-GROUP-PLAYER-ALL-FLAGS",
    ))
    .expect("native list record has conditional fields");
    assert_eq!(list.update_type, 0);
    assert_eq!(
        list.groups.first().expect("group present").flags,
        0x8000_0092
    );
    assert_eq!(
        list.players.first().expect("player present").flags,
        0x8000_00FF
    );
    let character = list
        .players
        .first()
        .expect("player present")
        .character_info
        .expect("character bit set");
    assert_eq!(character.mp5.bits(), 0x7FC0_1234);
    assert_eq!(character.mp5_combat.bits(), 0x8000_0000);
    assert_eq!(character.average_item_level.bits(), 0xFFC0_DEAD);

    let kick = SmsgKickReason::decode_body(
        &fixture("S053-03C5-SC-KICK-REASON-SEED"),
        KickReasonContext::Active,
    )
    .expect("active glue form carries fixed seed");
    assert_eq!(kick.reason, Some(7));
    assert_eq!(
        kick.token_seed,
        Some([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15])
    );
    let kick_debug = format!("{kick:?}");
    assert!(kick_debug.contains("token_seed_present: true"));
    assert!(!kick_debug.contains("0, 1, 2, 3"));
}

#[test]
fn lfg_count_and_string_width_boundaries_are_checked() {
    let maximum_slots: Vec<u32> = (0..u32::from(u8::MAX)).collect();
    let join = CmsgLfgJoin {
        roles: 0x0102_0304,
        no_partial_clear: 0,
        achievements: 0,
        slots: maximum_slots,
        needs_count: 3,
        needs: [1, 2, 3],
        comment: wire_string(b""),
    };
    let encoded = join.encode_body().expect("255 slots fit one-byte count");
    assert_eq!(join.encoded_body_len().expect("body width checked"), 1032);
    assert_eq!(encoded.get(6), Some(&u8::MAX));
    assert_eq!(
        CmsgLfgJoin::decode_body(&encoded).expect("maximum count decodes"),
        join
    );

    let too_many_slots = CmsgLfgJoin {
        slots: vec![0; 256],
        ..join
    };
    assert!(too_many_slots.encode_body().is_err());

    let max_comment_bytes = vec![b'x'; 255];
    let max_comment = WireCString::try_from_bytes(&max_comment_bytes)
        .expect("stored string excludes its terminator");
    let max_message = CmsgSetLfgComment {
        comment: max_comment,
    };
    let mut expected = max_comment_bytes;
    expected.push(0);
    assert_eq!(
        max_message.encode_body().expect("256 wire bytes fit"),
        expected
    );
    assert_eq!(
        CmsgSetLfgComment::decode_body(&expected).expect("maximum string decodes"),
        max_message
    );

    let overlong =
        WireCString::try_from_bytes(&vec![b'x'; 256]).expect("test bytes contain no interior NUL");
    assert!(
        CmsgSetLfgComment {
            comment: overlong.clone()
        }
        .encode_body()
        .is_err()
    );
    assert!(
        CmsgSetLfgComment::decode_body(&overlong.encode_nul().expect("test allocation")).is_err()
    );

    assert!(SmsgLfgPlayerInfo::decode_body(&[0, 0xFF, 0xFF, 0xFF, 0xFF]).is_err());
    let mut oversized_groups = fixture("S053-0360-SC-UPDATE-LIST-FULL-GROUP-PLAYER-ALL-FLAGS");
    oversized_groups
        .get_mut(9..13)
        .expect("group count bytes in fixture")
        .copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(SmsgUpdateLfgList::decode_body(&oversized_groups).is_err());

    let invalid_optional_tail = SmsgLfgUpdatePlayer {
        update_type: 0,
        joined: 0,
        queue_state: Some(LfgPlayerQueueState {
            queued: 0,
            no_partial: 0,
            achievements: 0,
            dungeons: vec![],
            comment: wire_string(b""),
        }),
    };
    assert!(invalid_optional_tail.encode_body().is_err());
}

fn assert_count_truncation<T: Debug>(result: &Result<T, LfgError>, fixture_id: &str) {
    assert!(
        matches!(
            result,
            Err(LfgError::Read(ReadError::Truncated { .. })
                | LfgError::Primitive(wrath_protocol::types::PrimitiveError::Read(
                    ReadError::Truncated { .. }
                )))
        ),
        "malformed count/string boundary in {fixture_id} must fail feasibility: {result:?}"
    );
}

#[test]
fn nested_counts_reserve_mandatory_suffixes_and_sibling_minimums() {
    assert_count_truncation(
        &SmsgUpdateLfgList::decode_body(&fixture(
            "S053-0360-SC-UPDATE-LIST-DELETED-GUID-MISSING-HEADERS",
        )),
        "S053-0360-SC-UPDATE-LIST-DELETED-GUID-MISSING-HEADERS",
    );
    assert_count_truncation(
        &SmsgUpdateLfgList::decode_body(&fixture(
            "S053-0360-SC-UPDATE-LIST-GROUP-MISSING-PLAYER-HEADERS",
        )),
        "S053-0360-SC-UPDATE-LIST-GROUP-MISSING-PLAYER-HEADERS",
    );
    assert_count_truncation(
        &SmsgLfgPlayerInfo::decode_body(&fixture("S053-036F-SC-PLAYER-INFO-MISSING-LOCK-COUNT")),
        "S053-036F-SC-PLAYER-INFO-MISSING-LOCK-COUNT",
    );
    assert_count_truncation(
        &SmsgLfgPlayerInfo::decode_body(&fixture(
            "S053-036F-SC-PLAYER-INFO-REWARD-MISSING-LOCK-COUNT",
        )),
        "S053-036F-SC-PLAYER-INFO-REWARD-MISSING-LOCK-COUNT",
    );
    assert_count_truncation(
        &SmsgLfgPlayerInfo::decode_body(&fixture(
            "S053-036F-SC-PLAYER-INFO-REWARD-MISSING-SIBLING-AND-LOCK-COUNT",
        )),
        "S053-036F-SC-PLAYER-INFO-REWARD-MISSING-SIBLING-AND-LOCK-COUNT",
    );
    assert_count_truncation(
        &SmsgLfgPlayerInfo::decode_body(&fixture(
            "S053-036F-SC-PLAYER-INFO-LOCK-COUNT-RECORD-TRUNCATED",
        )),
        "S053-036F-SC-PLAYER-INFO-LOCK-COUNT-RECORD-TRUNCATED",
    );
    assert_count_truncation(
        &SmsgLfgPartyInfo::decode_body(&fixture("S053-0372-SC-PARTY-INFO-LOCKS-OVERLAP-SIBLING")),
        "S053-0372-SC-PARTY-INFO-LOCKS-OVERLAP-SIBLING",
    );
    assert_count_truncation(
        &SmsgUpdateLfgList::decode_body(&fixture(
            "S053-0360-SC-UPDATE-LIST-GROUP-COMMENT-OVERLAPS-SIBLING-MINIMUM",
        )),
        "S053-0360-SC-UPDATE-LIST-GROUP-COMMENT-OVERLAPS-SIBLING-MINIMUM",
    );
    assert_count_truncation(
        &SmsgUpdateLfgList::decode_body(&fixture(
            "S053-0360-SC-UPDATE-LIST-PLAYER-COMMENT-OVERLAPS-SIBLING-MINIMUM",
        )),
        "S053-0360-SC-UPDATE-LIST-PLAYER-COMMENT-OVERLAPS-SIBLING-MINIMUM",
    );
}

#[test]
fn proposal_count_above_native_storage_is_unsupported() {
    let mut too_many_proposals = vec![0; 15];
    *too_many_proposals.get_mut(14).expect("proposal count byte") = 6;
    assert!(matches!(
        SmsgLfgProposalUpdate::decode_body(&too_many_proposals),
        Err(LfgError::UnsupportedLayout {
            field: "proposal member count",
            value: 6
        })
    ));
    let oversized_proposal = SmsgLfgProposalUpdate {
        dungeon_id: 0,
        state: 0,
        proposal_id: 0,
        encounters_finished: 0,
        silent: 0,
        members: vec![
            LfgProposalMember {
                roles: 0,
                is_current_player: 0,
                in_dungeon: 0,
                in_same_group: 0,
                answered: 0,
                accepted: 0,
            };
            6
        ],
    };
    assert!(matches!(
        oversized_proposal.encoded_body_len(),
        Err(LfgError::UnsupportedLayout {
            field: "proposal member count",
            value: 6
        })
    ));
}

#[expect(
    clippy::expect_used,
    reason = "fixture assertion helper must fail immediately if independent expected message cannot encode"
)]
fn verify_independent_write<T, E, L>(fixture_id: &str, expected: &T, encode: E, encoded_len: L)
where
    E: Fn(&T) -> Result<Vec<u8>, LfgError>,
    L: Fn(&T) -> Result<usize, LfgError>,
{
    let body = fixture(fixture_id);
    assert_eq!(
        encode(expected).expect("separately constructed message encodes"),
        body,
        "independent write fixture {fixture_id}"
    );
    assert_eq!(
        encoded_len(expected).expect("separately constructed size is valid"),
        body.len(),
        "independent encoded length {fixture_id}"
    );
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one public API test independently constructs each admitted wire direction and branch"
)]
fn every_lfg_writer_matches_independent_literal_bytes() {
    verify_independent_write(
        "S053-0296-CS-GET-STATUS-EMPTY",
        &CmsgLfgGetStatus,
        |message| (*message).encode_body(),
        |message| Ok(message.encoded_body_len()),
    );
    verify_independent_write(
        "S053-035C-CS-JOIN-MIXED",
        &CmsgLfgJoin {
            roles: 0x0102_0304,
            no_partial_clear: 1,
            achievements: 0,
            slots: vec![0x1122_3344, 0xAABB_CCDD],
            needs_count: 3,
            needs: [0x10, 0x20, 0x40],
            comment: wire_string(b"ok"),
        },
        CmsgLfgJoin::encode_body,
        CmsgLfgJoin::encoded_body_len,
    );
    verify_independent_write(
        "S053-035C-CS-JOIN-ZERO-SLOTS",
        &CmsgLfgJoin {
            roles: 0,
            no_partial_clear: 0,
            achievements: 0,
            slots: vec![],
            needs_count: 3,
            needs: [0, 0, 0],
            comment: wire_string(b""),
        },
        CmsgLfgJoin::encode_body,
        CmsgLfgJoin::encoded_body_len,
    );
    verify_independent_write(
        "S053-035D-CS-LEAVE-EMPTY",
        &CmsgLfgLeave,
        |message| (*message).encode_body(),
        |message| Ok(message.encoded_body_len()),
    );
    verify_independent_write(
        "S053-035E-CS-SEARCH-JOIN",
        &CmsgSearchLfgJoin {
            dungeon_id: 0x0102_0304,
        },
        |message| (*message).encode_body(),
        |message| Ok(message.encoded_body_len()),
    );
    verify_independent_write(
        "S053-035F-CS-SEARCH-LEAVE",
        &CmsgSearchLfgLeave {
            dungeon_id: 0xDEAD_BEEF,
        },
        |message| (*message).encode_body(),
        |message| Ok(message.encoded_body_len()),
    );
    verify_independent_write(
        "S053-0362-CS-PROPOSAL-RESULT-RAW",
        &CmsgLfgProposalResult {
            proposal_id: 0x1122_3344,
            accept: 2,
        },
        |message| (*message).encode_body(),
        |message| Ok(message.encoded_body_len()),
    );
    verify_independent_write(
        "S053-0366-CS-SET-COMMENT",
        &CmsgSetLfgComment {
            comment: wire_string(b"hi"),
        },
        CmsgSetLfgComment::encode_body,
        CmsgSetLfgComment::encoded_body_len,
    );
    verify_independent_write(
        "S053-036A-CS-SET-ROLES-UNKNOWN-BITS",
        &CmsgLfgSetRoles { roles: 0xF5 },
        |message| (*message).encode_body(),
        |message| Ok(message.encoded_body_len()),
    );
    verify_independent_write(
        "S053-036C-CS-BOOT-VOTE-NO",
        &CmsgLfgSetBootVote { vote: 0 },
        |message| (*message).encode_body(),
        |message| Ok(message.encoded_body_len()),
    );
    verify_independent_write(
        "S053-036E-CS-PLAYER-LOCK-REQUEST-EMPTY",
        &CmsgLfdPlayerLockInfoRequest,
        |message| (*message).encode_body(),
        |message| Ok(message.encoded_body_len()),
    );

    verify_independent_write(
        "S053-01FF-SC-PLAYER-REWARD-ONE-ITEM",
        &SmsgLfgPlayerReward {
            random_slot: 0x0102_0304,
            actual_slot: 0xAABB_CCDD,
            done: 2,
            strangers: 0x1122_3344,
            base_money: 0x5566_7788,
            base_experience: 0x99AA_BBCC,
            variable_money: 0xDDEE_FF00,
            variable_experience: 0x1234_5678,
            rewards: vec![LfgRewardItem {
                item_id: 0x0102_0304,
                display_id: 0x5566_7788,
                quantity: 2,
            }],
        },
        SmsgLfgPlayerReward::encode_body,
        SmsgLfgPlayerReward::encoded_body_len,
    );
    verify_independent_write(
        "S053-01FF-SC-PLAYER-REWARD-ZERO-ITEMS",
        &SmsgLfgPlayerReward {
            random_slot: 0,
            actual_slot: 0,
            done: 0,
            strangers: 0,
            base_money: 0,
            base_experience: 0,
            variable_money: 0,
            variable_experience: 0,
            rewards: vec![],
        },
        SmsgLfgPlayerReward::encode_body,
        SmsgLfgPlayerReward::encoded_body_len,
    );
    verify_independent_write(
        "S053-0293-SC-OFFER-CONTINUE",
        &SmsgLfgOfferContinue {
            dungeon_entry: 0x0102_0304,
        },
        |message| (*message).encode_body(),
        |message| Ok(message.encoded_body_len()),
    );
    verify_independent_write(
        "S053-02BB-SC-ROLE-CHOSEN-RAW",
        &SmsgLfgRoleChosen {
            guid: Guid::new(0x1122_3344_5566_7788),
            ready: 2,
            roles: 0xAABB_CCDD,
        },
        |message| (*message).encode_body(),
        |message| Ok(message.encoded_body_len()),
    );

    let character_info = LfgListCharacterInfo {
        level: 80,
        class: 4,
        race: 1,
        talents: [1, 2, 3],
        armor: 100,
        spell_damage: 101,
        spell_heal: 102,
        crit_melee: 103,
        crit_ranged: 104,
        crit_spell: 105,
        mp5: F32Bits::from_bits(0x7FC0_1234),
        mp5_combat: F32Bits::from_bits(0x8000_0000),
        attack_power: 106,
        agility: 107,
        max_health: 108,
        max_mana: 109,
        online: 110,
        average_item_level: F32Bits::from_bits(0xFFC0_DEAD),
        defense_skill: 111,
        dodge_rating: 112,
        block_rating: 113,
        parry_rating: 114,
        haste_rating: 115,
        expertise_rating: 116,
    };
    verify_independent_write(
        "S053-0360-SC-UPDATE-LIST-FULL-EMPTY",
        &SmsgUpdateLfgList {
            lfg_type: 2,
            dungeon_id: 3,
            update_type: 0,
            deleted_guids: vec![],
            group_unknown: 0,
            groups: vec![],
            player_unknown: 0,
            players: vec![],
        },
        SmsgUpdateLfgList::encode_body,
        SmsgUpdateLfgList::encoded_body_len,
    );
    verify_independent_write(
        "S053-0360-SC-UPDATE-LIST-FULL-GROUP-PLAYER-ALL-FLAGS",
        &SmsgUpdateLfgList {
            lfg_type: 2,
            dungeon_id: 0x1122_3344,
            update_type: 0,
            deleted_guids: vec![],
            group_unknown: 0x5566_7788,
            groups: vec![LfgListGroup {
                guid: Guid::new(0x0102_0304_0506_0708),
                flags: 0x8000_0092,
                comment: Some(wire_string(b"g")),
                roles: Some([0x11, 0x22, 0x33]),
                instance_guid: Some(Guid::new(0x1112_1314_1516_1718)),
                encounter_mask: Some(0xAABB_CCDD),
            }],
            player_unknown: 0x99AA_BBCC,
            players: vec![LfgListPlayer {
                guid: Guid::new(0x2122_2324_2526_2728),
                flags: 0x8000_00FF,
                character_info: Some(character_info),
                comment: Some(wire_string(b"p")),
                leader: Some(2),
                group_guid: Some(Guid::new(0x3132_3334_3536_3738)),
                roles: Some(0xA5),
                area: Some(0x4142_4344),
                status: Some(0x7F),
                instance_guid: Some(Guid::new(0x5152_5354_5556_5758)),
                encounter_mask: Some(0x6162_6364),
            }],
        },
        SmsgUpdateLfgList::encode_body,
        SmsgUpdateLfgList::encoded_body_len,
    );
    verify_independent_write(
        "S053-0360-SC-UPDATE-LIST-INCREMENTAL-DELETE",
        &SmsgUpdateLfgList {
            lfg_type: 2,
            dungeon_id: 0x1122_3344,
            update_type: 7,
            deleted_guids: vec![Guid::new(0xFFEE_DDCC_BBAA_9988)],
            group_unknown: 4,
            groups: vec![],
            player_unknown: 5,
            players: vec![],
        },
        SmsgUpdateLfgList::encode_body,
        SmsgUpdateLfgList::encoded_body_len,
    );
    verify_independent_write(
        "S053-0361-SC-PROPOSAL-ZERO-MEMBERS",
        &SmsgLfgProposalUpdate {
            dungeon_id: 0,
            state: 0,
            proposal_id: 0,
            encounters_finished: 0,
            silent: 0,
            members: vec![],
        },
        SmsgLfgProposalUpdate::encode_body,
        SmsgLfgProposalUpdate::encoded_body_len,
    );
    verify_independent_write(
        "S053-0361-SC-PROPOSAL-ONE-MEMBER",
        &SmsgLfgProposalUpdate {
            dungeon_id: 0x0102_0304,
            state: 5,
            proposal_id: 0x1122_3344,
            encounters_finished: 0xAABB_CCDD,
            silent: 2,
            members: vec![LfgProposalMember {
                roles: 0x5566_7788,
                is_current_player: 1,
                in_dungeon: 2,
                in_same_group: 3,
                answered: 4,
                accepted: 5,
            }],
        },
        SmsgLfgProposalUpdate::encode_body,
        SmsgLfgProposalUpdate::encoded_body_len,
    );
    verify_independent_write(
        "S053-0361-SC-PROPOSAL-FIVE-MEMBERS",
        &SmsgLfgProposalUpdate {
            dungeon_id: 1,
            state: 2,
            proposal_id: 3,
            encounters_finished: 4,
            silent: 5,
            members: vec![
                LfgProposalMember {
                    roles: 0x10,
                    is_current_player: 0,
                    in_dungeon: 1,
                    in_same_group: 2,
                    answered: 3,
                    accepted: 4,
                },
                LfgProposalMember {
                    roles: 0x11,
                    is_current_player: 1,
                    in_dungeon: 2,
                    in_same_group: 3,
                    answered: 4,
                    accepted: 5,
                },
                LfgProposalMember {
                    roles: 0x12,
                    is_current_player: 2,
                    in_dungeon: 3,
                    in_same_group: 4,
                    answered: 5,
                    accepted: 6,
                },
                LfgProposalMember {
                    roles: 0x13,
                    is_current_player: 3,
                    in_dungeon: 4,
                    in_same_group: 5,
                    answered: 6,
                    accepted: 7,
                },
                LfgProposalMember {
                    roles: 0x14,
                    is_current_player: 4,
                    in_dungeon: 5,
                    in_same_group: 6,
                    answered: 7,
                    accepted: 8,
                },
            ],
        },
        SmsgLfgProposalUpdate::encode_body,
        SmsgLfgProposalUpdate::encoded_body_len,
    );
    verify_independent_write(
        "S053-0363-SC-ROLE-CHECK-ONE-MEMBER",
        &SmsgLfgRoleCheckUpdate {
            state: 0x0102_0304,
            beginning: 1,
            slots: vec![0x1122_3344, 0x5566_7788],
            members: vec![LfgRoleCheckMember {
                guid: Guid::new(0x0123_4567_89AB_CDEF),
                confirmed: 2,
                roles: 0xAABB_CCDD,
                level: 0x50,
            }],
        },
        SmsgLfgRoleCheckUpdate::encode_body,
        SmsgLfgRoleCheckUpdate::encoded_body_len,
    );
    verify_independent_write(
        "S053-0363-SC-ROLE-CHECK-ZERO-COUNTS",
        &SmsgLfgRoleCheckUpdate {
            state: 0,
            beginning: 0,
            slots: vec![],
            members: vec![],
        },
        SmsgLfgRoleCheckUpdate::encode_body,
        SmsgLfgRoleCheckUpdate::encoded_body_len,
    );
    verify_independent_write(
        "S053-0364-SC-JOIN-RESULT-PLAIN",
        &SmsgLfgJoinResult {
            result: 1,
            reason: 2,
            party_members: None,
        },
        SmsgLfgJoinResult::encode_body,
        SmsgLfgJoinResult::encoded_body_len,
    );
    verify_independent_write(
        "S053-0364-SC-JOIN-RESULT-LOCK-TAIL",
        &SmsgLfgJoinResult {
            result: 6,
            reason: 7,
            party_members: Some(vec![LfgPartyMemberLocks {
                guid: Guid::new(0x0123_4567_89AB_CDEF),
                locks: vec![LfgLock {
                    dungeon: 0x1234_5678,
                    reason: 0x9ABC_DEF0,
                }],
            }]),
        },
        SmsgLfgJoinResult::encode_body,
        SmsgLfgJoinResult::encoded_body_len,
    );
    verify_independent_write(
        "S053-0364-SC-JOIN-RESULT-LOCK-TAIL-ZERO-MEMBERS",
        &SmsgLfgJoinResult {
            result: 6,
            reason: 7,
            party_members: Some(vec![]),
        },
        SmsgLfgJoinResult::encode_body,
        SmsgLfgJoinResult::encoded_body_len,
    );
    verify_independent_write(
        "S053-0365-SC-QUEUE-STATUS-NATIVE-ORDER",
        &SmsgLfgQueueStatus {
            status: LfgQueueStatus {
                dungeon: 0x0102_0304,
                average_wait: -2,
                tank_wait: 0x1122_3344,
                healer_wait: -4,
                damage_wait: 0x5566_7788,
                player_wait: -6,
                tanks_needed: 1,
                healers_needed: 2,
                damage_needed: 3,
                queued_time: 0xAABB_CCDD,
            },
        },
        |message| (*message).encode_body(),
        |message| Ok(message.encoded_body_len()),
    );
    verify_independent_write(
        "S053-0367-SC-UPDATE-PLAYER-NOT-JOINED",
        &SmsgLfgUpdatePlayer {
            update_type: 7,
            joined: 0,
            queue_state: None,
        },
        SmsgLfgUpdatePlayer::encode_body,
        SmsgLfgUpdatePlayer::encoded_body_len,
    );
    verify_independent_write(
        "S053-0367-SC-UPDATE-PLAYER-JOINED",
        &SmsgLfgUpdatePlayer {
            update_type: 7,
            joined: 2,
            queue_state: Some(LfgPlayerQueueState {
                queued: 3,
                no_partial: 4,
                achievements: 5,
                dungeons: vec![0x0102_0304, 0xAABB_CCDD],
                comment: wire_string(b"p"),
            }),
        },
        SmsgLfgUpdatePlayer::encode_body,
        SmsgLfgUpdatePlayer::encoded_body_len,
    );
    verify_independent_write(
        "S053-0367-SC-UPDATE-PLAYER-JOINED-ZERO-STATE",
        &SmsgLfgUpdatePlayer {
            update_type: 0x0A,
            joined: 1,
            queue_state: Some(LfgPlayerQueueState {
                queued: 0,
                no_partial: 0,
                achievements: 0,
                dungeons: vec![],
                comment: wire_string(b""),
            }),
        },
        SmsgLfgUpdatePlayer::encode_body,
        SmsgLfgUpdatePlayer::encoded_body_len,
    );
    verify_independent_write(
        "S053-0368-SC-UPDATE-PARTY-NOT-JOINED",
        &SmsgLfgUpdateParty {
            update_type: 0x10,
            joined: 0,
            queue_state: None,
        },
        SmsgLfgUpdateParty::encode_body,
        SmsgLfgUpdateParty::encoded_body_len,
    );
    verify_independent_write(
        "S053-0368-SC-UPDATE-PARTY-JOINED-THREE-ROLES",
        &SmsgLfgUpdateParty {
            update_type: 0x10,
            joined: 1,
            queue_state: Some(LfgPartyQueueState {
                lfg_joined: 2,
                queued: 3,
                no_partial: 4,
                achievements: 5,
                roles: [6, 7, 8],
                dungeons: vec![0x1234_5678],
                comment: wire_string(b"x"),
            }),
        },
        SmsgLfgUpdateParty::encode_body,
        SmsgLfgUpdateParty::encoded_body_len,
    );
    verify_independent_write(
        "S053-0368-SC-UPDATE-PARTY-JOINED-ZERO-STATE",
        &SmsgLfgUpdateParty {
            update_type: 0x0A,
            joined: 1,
            queue_state: Some(LfgPartyQueueState {
                lfg_joined: 0,
                queued: 0,
                no_partial: 0,
                achievements: 0,
                roles: [0; 3],
                dungeons: vec![],
                comment: wire_string(b""),
            }),
        },
        SmsgLfgUpdateParty::encode_body,
        SmsgLfgUpdateParty::encoded_body_len,
    );
    verify_independent_write(
        "S053-0369-SC-UPDATE-SEARCH-RAW",
        &SmsgLfgUpdateSearch { joined: 7 },
        |message| (*message).encode_body(),
        |message| Ok(message.encoded_body_len()),
    );
    verify_independent_write(
        "S053-036D-SC-BOOT-PROPOSAL",
        &SmsgLfgBootProposalUpdate {
            in_progress: 1,
            did_vote: 2,
            my_vote: 3,
            target: Guid::new(0x0123_4567_89AB_CDEF),
            total_votes: 4,
            agree_votes: 5,
            time_left: 6,
            votes_needed: 7,
            reason: wire_string(b"no"),
        },
        SmsgLfgBootProposalUpdate::encode_body,
        SmsgLfgBootProposalUpdate::encoded_body_len,
    );
    verify_independent_write(
        "S053-036F-SC-PLAYER-INFO-NESTED-REWARD-LOCK",
        &SmsgLfgPlayerInfo {
            dungeons: vec![LfgPlayerDungeonInfo {
                dungeon: 0x0102_0304,
                reward_done: 1,
                base_money: 2,
                base_experience: 3,
                variable_money: 4,
                variable_experience: 5,
                rewards: vec![LfgRewardItem {
                    item_id: 6,
                    display_id: 7,
                    quantity: 8,
                }],
            }],
            locks: vec![LfgLock {
                dungeon: 9,
                reason: 10,
            }],
        },
        SmsgLfgPlayerInfo::encode_body,
        SmsgLfgPlayerInfo::encoded_body_len,
    );
    verify_independent_write(
        "S053-036F-SC-PLAYER-INFO-ZERO-COUNTS",
        &SmsgLfgPlayerInfo {
            dungeons: vec![],
            locks: vec![],
        },
        SmsgLfgPlayerInfo::encode_body,
        SmsgLfgPlayerInfo::encoded_body_len,
    );
    verify_independent_write(
        "S053-036F-SC-PLAYER-INFO-MULTI-REWARDS-LOCKS",
        &SmsgLfgPlayerInfo {
            dungeons: vec![
                LfgPlayerDungeonInfo {
                    dungeon: 0x0102_0304,
                    reward_done: 1,
                    base_money: 2,
                    base_experience: 3,
                    variable_money: 4,
                    variable_experience: 5,
                    rewards: vec![
                        LfgRewardItem {
                            item_id: 6,
                            display_id: 7,
                            quantity: 8,
                        },
                        LfgRewardItem {
                            item_id: 9,
                            display_id: 10,
                            quantity: 11,
                        },
                    ],
                },
                LfgPlayerDungeonInfo {
                    dungeon: 0x1122_3344,
                    reward_done: 0,
                    base_money: 0,
                    base_experience: 0,
                    variable_money: 0,
                    variable_experience: 0,
                    rewards: vec![],
                },
            ],
            locks: vec![
                LfgLock {
                    dungeon: 12,
                    reason: 13,
                },
                LfgLock {
                    dungeon: 14,
                    reason: 15,
                },
            ],
        },
        SmsgLfgPlayerInfo::encode_body,
        SmsgLfgPlayerInfo::encoded_body_len,
    );
    verify_independent_write(
        "S053-0372-SC-PARTY-INFO-NESTED-LOCK",
        &SmsgLfgPartyInfo {
            members: vec![LfgPartyMemberLocks {
                guid: Guid::new(0x0123_4567_89AB_CDEF),
                locks: vec![LfgLock {
                    dungeon: 0x1234_5678,
                    reason: 0x9ABC_DEF0,
                }],
            }],
        },
        SmsgLfgPartyInfo::encode_body,
        SmsgLfgPartyInfo::encoded_body_len,
    );
    verify_independent_write(
        "S053-0372-SC-PARTY-INFO-MULTI-MEMBER-LOCKS",
        &SmsgLfgPartyInfo {
            members: vec![
                LfgPartyMemberLocks {
                    guid: Guid::new(1),
                    locks: vec![
                        LfgLock {
                            dungeon: 2,
                            reason: 3,
                        },
                        LfgLock {
                            dungeon: 4,
                            reason: 5,
                        },
                    ],
                },
                LfgPartyMemberLocks {
                    guid: Guid::new(6),
                    locks: vec![],
                },
            ],
        },
        SmsgLfgPartyInfo::encode_body,
        SmsgLfgPartyInfo::encoded_body_len,
    );
    verify_independent_write(
        "S053-0398-SC-LFG-DISABLED-EMPTY",
        &SmsgLfgDisabled,
        |message| (*message).encode_body(),
        |message| Ok(message.encoded_body_len()),
    );
    verify_independent_write(
        "S053-03C5-SC-KICK-REASON-SEED",
        &SmsgKickReason {
            reason: Some(7),
            token_seed: Some([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
        },
        |message| (*message).encode_body(),
        |message| message.encoded_body_len(),
    );
    verify_independent_write(
        "S053-03C5-SC-KICK-REASON-EMPTY",
        &SmsgKickReason {
            reason: None,
            token_seed: None,
        },
        |message| (*message).encode_body(),
        |message| message.encoded_body_len(),
    );
    verify_independent_write(
        "S053-03C5-SC-KICK-REASON-BYTE",
        &SmsgKickReason {
            reason: Some(3),
            token_seed: None,
        },
        |message| (*message).encode_body(),
        |message| message.encoded_body_len(),
    );
    verify_independent_write(
        "S053-0515-SC-OPEN-FROM-GOSSIP-SLOT-ZERO-READ",
        &SmsgOpenLfgDungeonFinder::new(0),
        |message| message.encode_body(),
        |message| Ok(message.encoded_body_len()),
    );
    verify_independent_write(
        "S053-0515-SC-OPEN-FROM-GOSSIP-SLOT-U32-MAX-READ",
        &SmsgOpenLfgDungeonFinder::new(u32::MAX),
        |message| message.encode_body(),
        |message| Ok(message.encoded_body_len()),
    );
    verify_independent_write(
        "S053-0515-SC-OPEN-FROM-GOSSIP-SLOT-0x01020304-READ",
        &SmsgOpenLfgDungeonFinder::new(0x0102_0304),
        |message| message.encode_body(),
        |message| Ok(message.encoded_body_len()),
    );
}

#[test]
fn u8_reward_count_covers_maximum_and_maximum_plus_one() {
    let maximum = usize::from(u8::MAX);
    let empty_reward = LfgRewardItem {
        item_id: 1,
        display_id: 2,
        quantity: 3,
    };

    let reward = SmsgLfgPlayerReward {
        random_slot: 0,
        actual_slot: 0,
        done: 0,
        strangers: 0,
        base_money: 0,
        base_experience: 0,
        variable_money: 0,
        variable_experience: 0,
        rewards: vec![empty_reward; maximum],
    };
    let encoded = reward
        .encode_body()
        .expect("255 reward records fit u8 count");
    assert_eq!(
        SmsgLfgPlayerReward::decode_body(&encoded).expect("max reward count decodes"),
        reward
    );
    assert!(
        SmsgLfgPlayerReward {
            rewards: vec![empty_reward; maximum + 1],
            ..reward
        }
        .encode_body()
        .is_err()
    );
}

#[test]
fn u8_role_check_counts_cover_maximum_and_maximum_plus_one() {
    let maximum = usize::from(u8::MAX);
    let too_many_slots = 256_usize;
    let role_check_slots = SmsgLfgRoleCheckUpdate {
        state: 0,
        beginning: 0,
        slots: vec![0; maximum],
        members: vec![],
    };
    let encoded = role_check_slots
        .encode_body()
        .expect("255 role-check slots fit");
    assert_eq!(
        SmsgLfgRoleCheckUpdate::decode_body(&encoded).expect("max slots decode"),
        role_check_slots
    );
    assert!(
        SmsgLfgRoleCheckUpdate {
            slots: vec![0; too_many_slots],
            ..role_check_slots
        }
        .encode_body()
        .is_err()
    );

    let role_check_members = SmsgLfgRoleCheckUpdate {
        state: 0,
        beginning: 0,
        slots: vec![],
        members: vec![
            LfgRoleCheckMember {
                guid: Guid::new(0),
                confirmed: 0,
                roles: 0,
                level: 0,
            };
            maximum
        ],
    };
    let encoded = role_check_members
        .encode_body()
        .expect("255 role-check members fit");
    assert_eq!(
        SmsgLfgRoleCheckUpdate::decode_body(&encoded).expect("max members decode"),
        role_check_members
    );
    assert!(
        SmsgLfgRoleCheckUpdate {
            members: vec![
                LfgRoleCheckMember {
                    guid: Guid::new(0),
                    confirmed: 0,
                    roles: 0,
                    level: 0,
                };
                too_many_slots
            ],
            ..role_check_members
        }
        .encode_body()
        .is_err()
    );
}

#[test]
fn u8_join_result_member_count_covers_maximum_and_maximum_plus_one() {
    let maximum = usize::from(u8::MAX);
    let party_member = LfgPartyMemberLocks {
        guid: Guid::new(0),
        locks: vec![],
    };
    let join_result = SmsgLfgJoinResult {
        result: 6,
        reason: 0,
        party_members: Some(vec![party_member.clone(); maximum]),
    };
    let encoded = join_result
        .encode_body()
        .expect("255 result members fit u8 count");
    assert_eq!(
        SmsgLfgJoinResult::decode_body(&encoded).expect("max result members decode"),
        join_result
    );
    assert!(
        SmsgLfgJoinResult {
            party_members: Some(vec![party_member; maximum + 1]),
            ..join_result
        }
        .encode_body()
        .is_err()
    );
}

#[test]
fn u8_player_update_dungeon_count_covers_maximum_and_maximum_plus_one() {
    let maximum = usize::from(u8::MAX);
    let player_update = SmsgLfgUpdatePlayer {
        update_type: 0,
        joined: 1,
        queue_state: Some(LfgPlayerQueueState {
            queued: 0,
            no_partial: 0,
            achievements: 0,
            dungeons: vec![0; maximum],
            comment: wire_string(b""),
        }),
    };
    let encoded = player_update
        .encode_body()
        .expect("255 player dungeons fit u8 count");
    assert_eq!(
        SmsgLfgUpdatePlayer::decode_body(&encoded).expect("max player dungeons decode"),
        player_update
    );
    let oversized_player_update = SmsgLfgUpdatePlayer {
        queue_state: Some(LfgPlayerQueueState {
            dungeons: vec![0; maximum + 1],
            ..player_update.queue_state.clone().expect("state is present")
        }),
        ..player_update
    };
    assert!(oversized_player_update.encode_body().is_err());
}

#[test]
fn u8_party_update_dungeon_count_covers_maximum_and_maximum_plus_one() {
    let maximum = usize::from(u8::MAX);
    let party_update = SmsgLfgUpdateParty {
        update_type: 0,
        joined: 1,
        queue_state: Some(LfgPartyQueueState {
            lfg_joined: 0,
            queued: 0,
            no_partial: 0,
            achievements: 0,
            roles: [0; 3],
            dungeons: vec![0; maximum],
            comment: wire_string(b""),
        }),
    };
    let encoded = party_update
        .encode_body()
        .expect("255 party dungeons fit u8 count");
    assert_eq!(
        SmsgLfgUpdateParty::decode_body(&encoded).expect("max party dungeons decode"),
        party_update
    );
    let oversized_party_update = SmsgLfgUpdateParty {
        queue_state: Some(LfgPartyQueueState {
            dungeons: vec![0; maximum + 1],
            ..party_update.queue_state.clone().expect("state is present")
        }),
        ..party_update
    };
    assert!(oversized_party_update.encode_body().is_err());
}

#[test]
fn u8_player_info_counts_cover_maximum_and_maximum_plus_one() {
    let maximum = usize::from(u8::MAX);
    let empty_reward = LfgRewardItem {
        item_id: 1,
        display_id: 2,
        quantity: 3,
    };
    let player_info = SmsgLfgPlayerInfo {
        dungeons: vec![LfgPlayerDungeonInfo {
            dungeon: 0,
            reward_done: 0,
            base_money: 0,
            base_experience: 0,
            variable_money: 0,
            variable_experience: 0,
            rewards: vec![empty_reward; maximum],
        }],
        locks: vec![],
    };
    let encoded = player_info
        .encode_body()
        .expect("255 nested player rewards fit u8 count");
    assert_eq!(
        SmsgLfgPlayerInfo::decode_body(&encoded).expect("max nested rewards decode"),
        player_info
    );
    let oversized_player_rewards = SmsgLfgPlayerInfo {
        dungeons: vec![LfgPlayerDungeonInfo {
            rewards: vec![empty_reward; maximum + 1],
            ..player_info.dungeons.first().expect("one dungeon").clone()
        }],
        ..player_info
    };
    assert!(oversized_player_rewards.encode_body().is_err());

    let max_dungeons = SmsgLfgPlayerInfo {
        dungeons: vec![
            LfgPlayerDungeonInfo {
                dungeon: 0,
                reward_done: 0,
                base_money: 0,
                base_experience: 0,
                variable_money: 0,
                variable_experience: 0,
                rewards: vec![],
            };
            maximum
        ],
        locks: vec![],
    };
    let encoded = max_dungeons
        .encode_body()
        .expect("255 player-info dungeons fit");
    assert_eq!(
        SmsgLfgPlayerInfo::decode_body(&encoded).expect("max player-info dungeons decode"),
        max_dungeons
    );
    assert!(
        SmsgLfgPlayerInfo {
            dungeons: vec![
                LfgPlayerDungeonInfo {
                    dungeon: 0,
                    reward_done: 0,
                    base_money: 0,
                    base_experience: 0,
                    variable_money: 0,
                    variable_experience: 0,
                    rewards: vec![],
                };
                maximum + 1
            ],
            locks: vec![],
        }
        .encode_body()
        .is_err()
    );
}

#[test]
fn u8_party_info_member_count_covers_maximum_and_maximum_plus_one() {
    let maximum = usize::from(u8::MAX);
    let party_member = LfgPartyMemberLocks {
        guid: Guid::new(0),
        locks: vec![],
    };
    let party_info = SmsgLfgPartyInfo {
        members: vec![party_member.clone(); maximum],
    };
    let encoded = party_info
        .encode_body()
        .expect("255 party-info members fit u8 count");
    assert_eq!(
        SmsgLfgPartyInfo::decode_body(&encoded).expect("max party-info members decode"),
        party_info
    );
    assert!(
        SmsgLfgPartyInfo {
            members: vec![party_member; maximum + 1],
        }
        .encode_body()
        .is_err()
    );
}

#[test]
fn kick_reason_decoder_requires_explicit_glue_context_for_seed() {
    let body = fixture("S053-03C5-SC-KICK-REASON-SEED");
    assert!(SmsgKickReason::decode_body(&body, KickReasonContext::InactiveOrSuspended).is_err());
    assert_eq!(
        SmsgKickReason::decode_body(&body, KickReasonContext::Active)
            .expect("active glue context selects fixed seed")
            .token_seed,
        Some([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
    );
    assert!(SmsgKickReason::decode_body(&[7, 1], KickReasonContext::Active).is_err());
}

#[test]
fn opcode_constants_use_directional_wire_widths() {
    let client_opcodes: [u32; 10] = [
        CmsgLfgGetStatus::OPCODE,
        CmsgLfgJoin::OPCODE,
        CmsgLfgLeave::OPCODE,
        CmsgSearchLfgJoin::OPCODE,
        CmsgSearchLfgLeave::OPCODE,
        CmsgLfgProposalResult::OPCODE,
        CmsgSetLfgComment::OPCODE,
        CmsgLfgSetRoles::OPCODE,
        CmsgLfgSetBootVote::OPCODE,
        CmsgLfdPlayerLockInfoRequest::OPCODE,
    ];
    let server_opcodes: [u16; 17] = [
        SmsgLfgPlayerReward::OPCODE,
        SmsgLfgOfferContinue::OPCODE,
        SmsgLfgRoleChosen::OPCODE,
        SmsgUpdateLfgList::OPCODE,
        SmsgLfgProposalUpdate::OPCODE,
        SmsgLfgRoleCheckUpdate::OPCODE,
        SmsgLfgJoinResult::OPCODE,
        SmsgLfgQueueStatus::OPCODE,
        SmsgLfgUpdatePlayer::OPCODE,
        SmsgLfgUpdateParty::OPCODE,
        SmsgLfgUpdateSearch::OPCODE,
        SmsgLfgBootProposalUpdate::OPCODE,
        SmsgLfgPlayerInfo::OPCODE,
        SmsgLfgPartyInfo::OPCODE,
        SmsgLfgDisabled::OPCODE,
        SmsgKickReason::OPCODE,
        SmsgOpenLfgDungeonFinder::OPCODE,
    ];
    assert_eq!(
        client_opcodes,
        [
            0x0296, 0x035C, 0x035D, 0x035E, 0x035F, 0x0362, 0x0366, 0x036A, 0x036C, 0x036E,
        ],
        "every client-originated LFG codec must expose its reviewed u32 opcode",
    );
    assert_eq!(
        server_opcodes,
        [
            0x01FF, 0x0293, 0x02BB, 0x0360, 0x0361, 0x0363, 0x0364, 0x0365, 0x0367, 0x0368, 0x0369,
            0x036D, 0x036F, 0x0372, 0x0398, 0x03C5, 0x0515,
        ],
        "every server-originated LFG codec must expose its reviewed u16 opcode",
    );
}

#[expect(
    clippy::expect_used,
    reason = "successful decoder outputs must remain encodable and decodable"
)]
fn check_arbitrary_decode<T: Debug + PartialEq>(
    input: &[u8],
    decode: impl Fn(&[u8]) -> Result<T, LfgError>,
    encode: impl Fn(&T) -> Result<Vec<u8>, LfgError>,
    encoded_len: impl Fn(&T) -> Result<usize, LfgError>,
) {
    let Ok(message) = decode(input) else {
        return;
    };
    let encoded = encode(&message).expect("successfully decoded message must encode");
    let expected_length = encoded_len(&message).expect("successfully decoded message has a length");
    assert_eq!(
        encoded.len(),
        expected_length,
        "encoded LFG body length must match its public length observation",
    );
    assert_eq!(
        encoded.as_slice(),
        input,
        "successful LFG body decode and encode must preserve exact wire bytes",
    );
    assert_eq!(
        decode(&encoded).expect("encoded LFG body must decode again"),
        message,
        "successful LFG body decode must survive an encode/decode cycle",
    );
}

proptest::proptest! {
    #[test]
    fn arbitrary_lfg_bodies_reencode_successful_decodes(input in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..1024)) {
        check_arbitrary_decode(&input, CmsgLfgGetStatus::decode_body,
            |message| message.encode_body(), |message| Ok(message.encoded_body_len()));
        check_arbitrary_decode(&input, CmsgLfgJoin::decode_body,
            CmsgLfgJoin::encode_body, CmsgLfgJoin::encoded_body_len);
        check_arbitrary_decode(&input, CmsgLfgLeave::decode_body,
            |message| message.encode_body(), |message| Ok(message.encoded_body_len()));
        check_arbitrary_decode(&input, CmsgSearchLfgJoin::decode_body,
            |message| message.encode_body(), |message| Ok(message.encoded_body_len()));
        check_arbitrary_decode(&input, CmsgSearchLfgLeave::decode_body,
            |message| message.encode_body(), |message| Ok(message.encoded_body_len()));
        check_arbitrary_decode(&input, CmsgLfgProposalResult::decode_body,
            |message| message.encode_body(), |message| Ok(message.encoded_body_len()));
        check_arbitrary_decode(&input, CmsgSetLfgComment::decode_body,
            CmsgSetLfgComment::encode_body, CmsgSetLfgComment::encoded_body_len);
        check_arbitrary_decode(&input, CmsgLfgSetRoles::decode_body,
            |message| message.encode_body(), |message| Ok(message.encoded_body_len()));
        check_arbitrary_decode(&input, CmsgLfgSetBootVote::decode_body,
            |message| message.encode_body(), |message| Ok(message.encoded_body_len()));
        check_arbitrary_decode(&input, CmsgLfdPlayerLockInfoRequest::decode_body,
            |message| message.encode_body(), |message| Ok(message.encoded_body_len()));
        check_arbitrary_decode(&input, SmsgLfgPlayerReward::decode_body,
            SmsgLfgPlayerReward::encode_body, SmsgLfgPlayerReward::encoded_body_len);
        check_arbitrary_decode(&input, SmsgLfgOfferContinue::decode_body,
            |message| message.encode_body(), |message| Ok(message.encoded_body_len()));
        check_arbitrary_decode(&input, SmsgLfgRoleChosen::decode_body,
            |message| message.encode_body(), |message| Ok(message.encoded_body_len()));
        check_arbitrary_decode(&input, SmsgUpdateLfgList::decode_body,
            SmsgUpdateLfgList::encode_body, SmsgUpdateLfgList::encoded_body_len);
        check_arbitrary_decode(&input, SmsgLfgProposalUpdate::decode_body,
            SmsgLfgProposalUpdate::encode_body, SmsgLfgProposalUpdate::encoded_body_len);
        check_arbitrary_decode(&input, SmsgLfgRoleCheckUpdate::decode_body,
            SmsgLfgRoleCheckUpdate::encode_body, SmsgLfgRoleCheckUpdate::encoded_body_len);
        check_arbitrary_decode(&input, SmsgLfgJoinResult::decode_body,
            SmsgLfgJoinResult::encode_body, SmsgLfgJoinResult::encoded_body_len);
        check_arbitrary_decode(&input, SmsgLfgQueueStatus::decode_body,
            |message| message.encode_body(), |message| Ok(message.encoded_body_len()));
        check_arbitrary_decode(&input, SmsgLfgUpdatePlayer::decode_body,
            SmsgLfgUpdatePlayer::encode_body, SmsgLfgUpdatePlayer::encoded_body_len);
        check_arbitrary_decode(&input, SmsgLfgUpdateParty::decode_body,
            SmsgLfgUpdateParty::encode_body, SmsgLfgUpdateParty::encoded_body_len);
        check_arbitrary_decode(&input, SmsgLfgUpdateSearch::decode_body,
            |message| message.encode_body(), |message| Ok(message.encoded_body_len()));
        check_arbitrary_decode(&input, SmsgLfgBootProposalUpdate::decode_body,
            SmsgLfgBootProposalUpdate::encode_body, SmsgLfgBootProposalUpdate::encoded_body_len);
        check_arbitrary_decode(&input, SmsgLfgPlayerInfo::decode_body,
            SmsgLfgPlayerInfo::encode_body, SmsgLfgPlayerInfo::encoded_body_len);
        check_arbitrary_decode(&input, SmsgLfgPartyInfo::decode_body,
            SmsgLfgPartyInfo::encode_body, SmsgLfgPartyInfo::encoded_body_len);
        check_arbitrary_decode(&input, SmsgLfgDisabled::decode_body,
            |message| message.encode_body(), |message| Ok(message.encoded_body_len()));
        check_arbitrary_decode(&input,
            |bytes| SmsgKickReason::decode_body(bytes, KickReasonContext::InactiveOrSuspended),
            |message| message.encode_body(), |message| message.encoded_body_len());
        check_arbitrary_decode(&input,
            |bytes| SmsgKickReason::decode_body(bytes, KickReasonContext::Active),
            |message| message.encode_body(), |message| message.encoded_body_len());
        check_arbitrary_decode(&input, SmsgOpenLfgDungeonFinder::decode_body,
            |message| message.encode_body(), |message| Ok(message.encoded_body_len()));
    }
}
