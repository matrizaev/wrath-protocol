#[expect(
    clippy::unwrap_used,
    reason = "checked-in fixture literals contain valid hexadecimal octets"
)]
pub(crate) fn fixture(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|octet| u8::from_str_radix(octet, 16).unwrap())
        .collect()
}

pub(crate) use wrath_protocol::codec::ReadError;
pub(crate) use wrath_protocol::types::F32Bits;
pub(crate) use wrath_protocol::types::Guid;
pub(crate) use wrath_protocol::types::WireCString;
pub(crate) use wrath_protocol::world::messages::death::SmsgCorpseNotInInstance;
pub(crate) use wrath_protocol::world::messages::group::CmsgGroupAccept;
pub(crate) use wrath_protocol::world::messages::group::CmsgGroupAssistantLeader;
pub(crate) use wrath_protocol::world::messages::group::CmsgGroupChangeSubGroup;
pub(crate) use wrath_protocol::world::messages::group::CmsgGroupDecline;
pub(crate) use wrath_protocol::world::messages::group::CmsgGroupDisband;
pub(crate) use wrath_protocol::world::messages::group::CmsgGroupInvite;
pub(crate) use wrath_protocol::world::messages::group::CmsgGroupRaidConvert;
pub(crate) use wrath_protocol::world::messages::group::CmsgGroupSetLeader;
pub(crate) use wrath_protocol::world::messages::group::CmsgGroupSwapSubGroup;
pub(crate) use wrath_protocol::world::messages::group::CmsgGroupUninviteGuid;
pub(crate) use wrath_protocol::world::messages::group::CmsgInstanceLockResponse;
pub(crate) use wrath_protocol::world::messages::group::CmsgLfdPartyLockInfoRequest;
pub(crate) use wrath_protocol::world::messages::group::CmsgLootMethod;
pub(crate) use wrath_protocol::world::messages::group::CmsgMinimapPing;
pub(crate) use wrath_protocol::world::messages::group::CmsgPartyAssignment;
pub(crate) use wrath_protocol::world::messages::group::CmsgPartySilence;
pub(crate) use wrath_protocol::world::messages::group::CmsgPartyUnsilence;
pub(crate) use wrath_protocol::world::messages::group::CmsgRaidReadyCheck;
pub(crate) use wrath_protocol::world::messages::group::CmsgRaidReadyCheckFinished;
pub(crate) use wrath_protocol::world::messages::group::CmsgRaidTargetUpdate;
pub(crate) use wrath_protocol::world::messages::group::CmsgRequestPartyMemberStats;
pub(crate) use wrath_protocol::world::messages::group::CmsgRequestRaidInfo;
pub(crate) use wrath_protocol::world::messages::group::CmsgResetInstances;
pub(crate) use wrath_protocol::world::messages::group::CmsgSetRaidDifficulty;
pub(crate) use wrath_protocol::world::messages::group::CmsgSetSavedInstanceExtend;
pub(crate) use wrath_protocol::world::messages::group::GroupError;
pub(crate) use wrath_protocol::world::messages::group::GroupListMember;
pub(crate) use wrath_protocol::world::messages::group::GroupLootSettings;
pub(crate) use wrath_protocol::world::messages::group::PartyAura;
pub(crate) use wrath_protocol::world::messages::group::PartyAuraSet;
pub(crate) use wrath_protocol::world::messages::group::PartyMemberStats;
pub(crate) use wrath_protocol::world::messages::group::PartyMemberStatsFields;
pub(crate) use wrath_protocol::world::messages::group::RaidInstanceInfo;
pub(crate) use wrath_protocol::world::messages::group::RaidTargetEntry;
pub(crate) use wrath_protocol::world::messages::group::RaidTargetIndex;
pub(crate) use wrath_protocol::world::messages::group::SmsgEchoPartySquelch;
pub(crate) use wrath_protocol::world::messages::group::SmsgGroupActionThrottled;
pub(crate) use wrath_protocol::world::messages::group::SmsgGroupCancel;
pub(crate) use wrath_protocol::world::messages::group::SmsgGroupDecline;
pub(crate) use wrath_protocol::world::messages::group::SmsgGroupDestroyed;
pub(crate) use wrath_protocol::world::messages::group::SmsgGroupInvite;
pub(crate) use wrath_protocol::world::messages::group::SmsgGroupJoinedBattleground;
pub(crate) use wrath_protocol::world::messages::group::SmsgGroupList;
pub(crate) use wrath_protocol::world::messages::group::SmsgGroupSetLeader;
pub(crate) use wrath_protocol::world::messages::group::SmsgGroupUninvite;
pub(crate) use wrath_protocol::world::messages::group::SmsgInstanceDifficulty;
pub(crate) use wrath_protocol::world::messages::group::SmsgInstanceReset;
pub(crate) use wrath_protocol::world::messages::group::SmsgInstanceResetFailed;
pub(crate) use wrath_protocol::world::messages::group::SmsgInstanceSaveCreated;
pub(crate) use wrath_protocol::world::messages::group::SmsgMinimapPing;
pub(crate) use wrath_protocol::world::messages::group::SmsgNotifyPartySquelch;
pub(crate) use wrath_protocol::world::messages::group::SmsgPartyCommandResult;
pub(crate) use wrath_protocol::world::messages::group::SmsgPartyMemberStats;
pub(crate) use wrath_protocol::world::messages::group::SmsgPartyMemberStatsFull;
pub(crate) use wrath_protocol::world::messages::group::SmsgRaidGroupOnly;
pub(crate) use wrath_protocol::world::messages::group::SmsgRaidInstanceInfo;
pub(crate) use wrath_protocol::world::messages::group::SmsgRaidInstanceMessage;
pub(crate) use wrath_protocol::world::messages::group::SmsgRaidReadyCheck;
pub(crate) use wrath_protocol::world::messages::group::SmsgRaidReadyCheckConfirm;
pub(crate) use wrath_protocol::world::messages::group::SmsgRaidReadyCheckError;
pub(crate) use wrath_protocol::world::messages::group::SmsgRaidReadyCheckFinished;
pub(crate) use wrath_protocol::world::messages::group::SmsgRaidTargetUpdate;
pub(crate) use wrath_protocol::world::messages::group::SmsgRealGroupUpdate;
pub(crate) use wrath_protocol::world::messages::group::SmsgResetFailedNotify;
pub(crate) use wrath_protocol::world::messages::group::SmsgSetPhaseShift;
pub(crate) use wrath_protocol::world::messages::group::SmsgSetRaidDifficulty;
pub(crate) use wrath_protocol::world::messages::group::SmsgUpdateInstanceEncounterUnit;
pub(crate) use wrath_protocol::world::messages::group::SmsgUpdateInstanceOwnership;
pub(crate) use wrath_protocol::world::messages::group::SmsgUpdateLastInstance;
pub(crate) use wrath_protocol::world::opcode::ClientOpcode;
pub(crate) use wrath_protocol::world::opcode::CodecStatus;
pub(crate) use wrath_protocol::world::opcode::OpcodeError;
pub(crate) use wrath_protocol::world::opcode::ServerOpcode;
pub(crate) use wrath_protocol::world::opcode::resolve_client_opcode;
pub(crate) use wrath_protocol::world::opcode::resolve_server_opcode;
