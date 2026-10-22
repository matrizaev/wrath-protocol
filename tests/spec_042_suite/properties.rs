use proptest::collection;
use proptest::prelude::any;
use proptest::strategy::Strategy;
use proptest::{prop_assert, prop_assert_eq, proptest};

use super::support::{
    CmsgGroupAccept, CmsgGroupAssistantLeader, CmsgGroupChangeSubGroup, CmsgGroupDecline,
    CmsgGroupDisband, CmsgGroupInvite, CmsgGroupRaidConvert, CmsgGroupSetLeader,
    CmsgGroupSwapSubGroup, CmsgGroupUninviteGuid, CmsgInstanceLockResponse,
    CmsgLfdPartyLockInfoRequest, CmsgLootMethod, CmsgMinimapPing, CmsgPartyAssignment,
    CmsgPartySilence, CmsgPartyUnsilence, CmsgRaidReadyCheck, CmsgRaidReadyCheckFinished,
    CmsgRaidTargetUpdate, CmsgRequestPartyMemberStats, CmsgRequestRaidInfo, CmsgResetInstances,
    CmsgSetRaidDifficulty, CmsgSetSavedInstanceExtend, SmsgEchoPartySquelch, SmsgGroupCancel,
    SmsgGroupDecline, SmsgGroupInvite, SmsgGroupJoinedBattleground, SmsgGroupList,
    SmsgGroupSetLeader, SmsgInstanceDifficulty, SmsgInstanceReset, SmsgInstanceResetFailed,
    SmsgInstanceSaveCreated, SmsgMinimapPing, SmsgNotifyPartySquelch, SmsgPartyCommandResult,
    SmsgPartyMemberStats, SmsgPartyMemberStatsFull, SmsgRaidGroupOnly, SmsgRaidInstanceInfo,
    SmsgRaidInstanceMessage, SmsgRaidReadyCheck, SmsgRaidReadyCheckConfirm,
    SmsgRaidReadyCheckFinished, SmsgRaidTargetUpdate, SmsgRealGroupUpdate, SmsgSetPhaseShift,
    SmsgSetRaidDifficulty, SmsgUpdateInstanceEncounterUnit, SmsgUpdateInstanceOwnership,
    SmsgUpdateLastInstance, WireCString,
};

proptest! {
    #[test]
    fn structured_group_invite_bodies_round_trip(
        name in collection::vec(any::<u8>().prop_filter("name has no NUL", |byte| *byte != 0), 0..128),
        unknown1 in any::<u32>(),
    ) {
        let mut bytes = name.clone();
        bytes.push(0);
        bytes.extend_from_slice(&unknown1.to_le_bytes());
        let expected = CmsgGroupInvite {
            name: WireCString::try_from_bytes(&name).unwrap(),
            unknown1,
        };

        let decoded = CmsgGroupInvite::decode_body(&bytes).unwrap();
        let encoded = decoded.encode_body().unwrap();
        prop_assert_eq!(decoded, expected);
        prop_assert_eq!(encoded, bytes);
    }

    #[test]
    fn structured_server_group_invites_round_trip(
        status in any::<u8>(),
        name in collection::vec(any::<u8>().prop_filter("name has no NUL", |byte| *byte != 0), 0..32),
        dungeon_type in any::<u32>(),
        dungeons in collection::vec(any::<u32>(), 0..17),
        trailing_unknown in any::<u32>(),
    ) {
        let message = SmsgGroupInvite::try_new(
            status,
            WireCString::try_from_bytes(&name).unwrap(),
            dungeon_type,
            dungeons,
            trailing_unknown,
        )
        .unwrap();
        let encoded = message.encode_body().unwrap();
        let decoded = SmsgGroupInvite::decode_body(&encoded).unwrap();
        prop_assert_eq!(decoded, message);
    }

    #[test]
    fn arbitrary_group_accept_bodies_preserve_raw_roles(bytes in collection::vec(any::<u8>(), 0..9)) {
        if let Ok(message) = CmsgGroupAccept::decode_body(&bytes) {
            prop_assert_eq!(bytes.len(), 4);
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
    }

    #[test]
    fn arbitrary_group_message_bodies_are_bounded(bytes in collection::vec(any::<u8>(), 0..128)) {
        if let Ok(message) = CmsgMinimapPing::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgMinimapPing::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgPartyMemberStats::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            let decoded = SmsgPartyMemberStats::decode_body(&encoded).unwrap();
            prop_assert_eq!(decoded, message);
        }
        if let Ok(message) = SmsgGroupList::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            let decoded = SmsgGroupList::decode_body(&encoded).unwrap();
            prop_assert_eq!(decoded, message);
        }
        if let Ok(message) = SmsgRaidInstanceInfo::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            let decoded = SmsgRaidInstanceInfo::decode_body(&encoded).unwrap();
            prop_assert_eq!(decoded, message);
        }
        if let Ok(message) = SmsgPartyMemberStatsFull::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            let decoded = SmsgPartyMemberStatsFull::decode_body(&encoded).unwrap();
            prop_assert_eq!(decoded, message);
        }
        if let Ok(message) = SmsgGroupJoinedBattleground::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgRaidInstanceMessage::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgUpdateLastInstance::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgPartyAssignment::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgSetRaidDifficulty::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgSetRaidDifficulty::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgUpdateInstanceOwnership::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgInstanceDifficulty::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgInstanceReset::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgInstanceResetFailed::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgInstanceSaveCreated::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgSetPhaseShift::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgUpdateInstanceEncounterUnit::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            let decoded = SmsgUpdateInstanceEncounterUnit::decode_body(&encoded).unwrap();
            prop_assert_eq!(decoded, message);
        }
        if CmsgLfdPartyLockInfoRequest::decode_body(&bytes).is_ok() {
            prop_assert!(bytes.is_empty());
        }
        if let Ok(message) = SmsgGroupInvite::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgPartyCommandResult::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgGroupInvite::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if CmsgGroupDecline::decode_body(&bytes).is_ok() {
            prop_assert!(bytes.is_empty());
        }
        if let Ok(message) = SmsgGroupCancel::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgGroupDecline::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgRealGroupUpdate::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgRaidReadyCheck::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgRaidReadyCheckConfirm::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgRaidReadyCheck::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if CmsgRaidReadyCheckFinished::decode_body(&bytes).is_ok() {
            prop_assert!(bytes.is_empty());
        }
        if SmsgRaidReadyCheckFinished::decode_body(&bytes).is_ok() {
            prop_assert!(bytes.is_empty());
        }
        if let Ok(message) = CmsgRaidTargetUpdate::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgRaidTargetUpdate::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgRaidGroupOnly::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgInstanceLockResponse::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgSetSavedInstanceExtend::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgGroupAssistantLeader::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgGroupSwapSubGroup::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgGroupChangeSubGroup::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if CmsgGroupRaidConvert::decode_body(&bytes).is_ok() {
            prop_assert!(bytes.is_empty());
        }
        if let Ok(message) = CmsgRequestPartyMemberStats::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgLootMethod::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgGroupSetLeader::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgGroupUninviteGuid::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgGroupSetLeader::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if CmsgGroupDisband::decode_body(&bytes).is_ok() {
            prop_assert!(bytes.is_empty());
        }
        if CmsgRequestRaidInfo::decode_body(&bytes).is_ok() {
            prop_assert!(bytes.is_empty());
        }
        if CmsgResetInstances::decode_body(&bytes).is_ok() {
            prop_assert!(bytes.is_empty());
        }
        if let Ok(message) = CmsgPartySilence::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = CmsgPartyUnsilence::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgNotifyPartySquelch::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
        if let Ok(message) = SmsgEchoPartySquelch::decode_body(&bytes) {
            let encoded = message.encode_body().unwrap();
            prop_assert_eq!(encoded.as_slice(), bytes.as_slice());
        }
    }
}
