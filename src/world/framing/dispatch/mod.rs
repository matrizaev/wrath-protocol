//! Static typed dispatch for admitted world message bodies.
//!
//! Framing remains separate: these entry points consume or produce message
//! bodies only. Catalog resolution runs before payload decoding, and all
//! compression limits and contextual values come from the caller.

pub use self::error::DispatchError;
use super::{FrameError, SERVER_BODY_MAXIMUM};
use crate::codec::reader::Reader;
use crate::compression::ZlibCompressionLevel;
use crate::world::envelope::SmsgMultiplePackets;
use crate::world::envelope::server_payload::{ServerDecodeCursor, ServerWorldPayload};
use crate::world::envelope::{EnvelopeError, MiniMoveMessage};
pub use crate::world::envelope::{ServerDecodeContext, WorldDecodeLimits};
use crate::world::messages::achievement::CmsgQueryInspectAchievements;
use crate::world::messages::arena::{
    CmsgArenaTeamAccept, CmsgArenaTeamDecline, CmsgArenaTeamDisband, CmsgArenaTeamInvite,
    CmsgArenaTeamLeader, CmsgArenaTeamLeave, CmsgArenaTeamQuery, CmsgArenaTeamRemove,
    CmsgArenaTeamRoster, CmsgCommentatorEnable, CmsgCommentatorEnterInstance,
    CmsgCommentatorExitInstance, CmsgCommentatorGetMapInfo, CmsgCommentatorGetPlayerInfo,
    CmsgCommentatorInstanceCommand, CmsgCommentatorSkirmishQueueCommand,
    CmsgInspectArenaTeamsClient,
};
use crate::world::messages::auction::{
    CmsgAuctionHello, CmsgAuctionListBidderItems, CmsgAuctionListItems, CmsgAuctionListOwnerItems,
    CmsgAuctionListPendingSales, CmsgAuctionPlaceBid,
};
use crate::world::messages::authentication::CmsgAuthSession;
use crate::world::messages::battleground::{
    CmsgAreaSpiritHealerQueue, CmsgBattlefieldList, CmsgBattlefieldMgrEntryInviteResponse,
    CmsgBattlefieldMgrExitRequest, CmsgBattlefieldMgrQueueInviteResponse,
    CmsgBattlefieldMgrQueueRequest, CmsgBattlefieldPort, CmsgBattlefieldStatus,
    CmsgBattlegroundPlayerPositions, CmsgBattlemasterHello, CmsgBattlemasterJoin,
    CmsgBattlemasterJoinArena, CmsgInspectHonorStats, CmsgLeaveBattlefield, CmsgPvpLogData,
    CmsgReportPvpAfk, CmsgTogglePvp,
};
use crate::world::messages::calendar::{
    CmsgCalendarAddEvent, CmsgCalendarArenaTeam, CmsgCalendarComplain, CmsgCalendarCopyEvent,
    CmsgCalendarEventInvite, CmsgCalendarEventModeratorStatus, CmsgCalendarEventRemoveInvite,
    CmsgCalendarEventRsvp, CmsgCalendarEventSignup, CmsgCalendarEventStatus,
    CmsgCalendarGetCalendar, CmsgCalendarGetEvent, CmsgCalendarGetNumPending,
    CmsgCalendarGuildFilter, CmsgCalendarRemoveEvent, CmsgCalendarUpdateEvent,
};
use crate::world::messages::channel::{
    CmsgAddVoiceIgnore, CmsgChannelAnnouncements, CmsgChannelBan, CmsgChannelDisplayList,
    CmsgChannelInvite, CmsgChannelKick, CmsgChannelList, CmsgChannelModerator, CmsgChannelMute,
    CmsgChannelOwner, CmsgChannelPassword, CmsgChannelSetOwner, CmsgChannelSilenceAll,
    CmsgChannelSilenceVoice, CmsgChannelUnban, CmsgChannelUnmoderator, CmsgChannelUnmute,
    CmsgChannelUnsilenceAll, CmsgChannelUnsilenceVoice, CmsgChannelVoiceOff, CmsgChannelVoiceOn,
    CmsgClearChannelWatch, CmsgDeclineChannelInvite, CmsgDelVoiceIgnore, CmsgSetActiveVoiceChannel,
    CmsgSetChannelWatch, CmsgVoiceSessionEnable,
};
use crate::world::messages::character::{
    CmsgAlterAppearance, CmsgCharCreate, CmsgCharCustomize, CmsgCharDelete, CmsgCharEnum,
    CmsgCharFactionChange, CmsgCharRaceChange, CmsgCharRename, CmsgPlayerLogin, CmsgRealmSplit,
};
use crate::world::messages::chat::{
    CmsgChatFiltered, CmsgChatIgnored, CmsgEmote, CmsgGuildDemote, CmsgJoinChannel,
    CmsgLeaveChannel, CmsgMessageChat, CmsgTextEmote,
};
use crate::world::messages::client_settings::{
    CmsgDeleteEquipmentSet, CmsgReadyForAccountDataTimes, CmsgRepopRequest, CmsgRequestAccountData,
    CmsgSetActionButton, CmsgSetActionbarToggles, CmsgSetSelection, CmsgSetSheathed,
    CmsgTutorialClear, CmsgTutorialFlag, CmsgTutorialReset, CmsgUpdateAccountData, CmsgZoneUpdate,
};
use crate::world::messages::combat_control::{
    CmsgAttackStop, CmsgAttackSwing, CmsgDuelAccepted, CmsgDuelCancelled,
};
use crate::world::messages::dance_minigame::{
    CmsgDanceQuery, CmsgMinigameMove, CmsgPlayDance, CmsgStopDance, CmsgSyncDance,
};
use crate::world::messages::death::{
    CmsgHearthAndResurrect, CmsgReclaimCorpse, CmsgResurrectResponse, CmsgSelfRes,
    CmsgSpiritHealerActivate,
};
use crate::world::messages::diagnostic::{CmsgBotDetected, CmsgBotDetected2};
use crate::world::messages::gamemaster::{
    CmsgBug, CmsgGmReportLag, CmsgGmResponseResolve, CmsgGmSurveySubmit, CmsgGmTicketCreate,
    CmsgGmTicketDeleteTicket, CmsgGmTicketGetTicket, CmsgGmTicketSystemStatus,
    CmsgGmTicketUpdateText,
};
use crate::world::messages::gameobject::{
    CmsgAreaTrigger, CmsgGameObjectReportUse, CmsgGameObjectUse,
};
use crate::world::messages::gossip::{CmsgGossipHello, CmsgGossipSelectOption};
use crate::world::messages::group::{
    CmsgGroupAccept, CmsgGroupAssistantLeader, CmsgGroupChangeSubGroup, CmsgGroupDecline,
    CmsgGroupDisband, CmsgGroupInvite, CmsgGroupRaidConvert, CmsgGroupSetLeader,
    CmsgGroupSwapSubGroup, CmsgGroupUninviteGuid, CmsgInstanceLockResponse,
    CmsgLfdPartyLockInfoRequest, CmsgLootMethod, CmsgMinimapPing, CmsgPartyAssignment,
    CmsgPartySilence, CmsgPartyUnsilence, CmsgRaidReadyCheck, CmsgRaidReadyCheckFinished,
    CmsgRaidTargetUpdate, CmsgRequestPartyMemberStats, CmsgRequestRaidInfo, CmsgResetInstances,
    CmsgSetRaidDifficulty, CmsgSetSavedInstanceExtend,
};
use crate::world::messages::guild::bank::{
    CmsgGuildBankBuyTab, CmsgGuildBankDepositMoney, CmsgGuildBankLogQuery,
    CmsgGuildBankMoneyWithdrawn, CmsgGuildBankQueryTab, CmsgGuildBankSwapItems,
    CmsgGuildBankTextQuery, CmsgGuildBankUpdateTab, CmsgGuildBankWithdrawMoney,
    CmsgGuildBankerActivate, CmsgSetGuildBankText,
};
use crate::world::messages::guild::petition::{
    CmsgOfferPetition, CmsgPetitionBuy, CmsgPetitionQuery, CmsgPetitionShowSignatures,
    CmsgPetitionShowlist, CmsgPetitionSign, CmsgTurnInPetition, MsgPetitionDecline,
    MsgPetitionRename, MsgTabardVendorActivate,
};
use crate::world::messages::guild::{
    CmsgGuildAccept, CmsgGuildAddRank, CmsgGuildDecline, CmsgGuildDelRank, CmsgGuildDisband,
    CmsgGuildEventLogQuery, CmsgGuildInfo, CmsgGuildInfoText, CmsgGuildInvite, CmsgGuildLeader,
    CmsgGuildLeave, CmsgGuildMotd, CmsgGuildPermissions, CmsgGuildPromote, CmsgGuildQuery,
    CmsgGuildRank, CmsgGuildRemove, CmsgGuildRoster, CmsgGuildSetOfficerNote,
    CmsgGuildSetPublicNote, CmsgSaveGuildEmblem,
};
use crate::world::messages::inventory::{
    CmsgAutoEquipItem, CmsgAutoEquipItemSlot, CmsgAutoStoreBagItem, CmsgAutoStoreGroundItem,
    CmsgDestroyItem, CmsgEquipmentSetSave, CmsgEquipmentSetUse, CmsgInspect, CmsgItemRefund,
    CmsgItemRefundInfo, CmsgOpenItem, CmsgReadItem, CmsgSetAmmo, CmsgSocketGems, CmsgSplitItem,
    CmsgSwapInvItem, CmsgSwapItem, CmsgToggleCloak, CmsgToggleHelm, CmsgUseItem, CmsgWrapItem,
};
use crate::world::messages::legacy_service::{
    CmsgSetAllowLowLevelRaid1, CmsgSetAllowLowLevelRaid2,
};
use crate::world::messages::lfg::{
    CmsgLfdPlayerLockInfoRequest, CmsgLfgGetStatus, CmsgLfgJoin, CmsgLfgLeave,
    CmsgLfgProposalResult, CmsgLfgSetBootVote, CmsgLfgSetRoles, CmsgSearchLfgJoin,
    CmsgSearchLfgLeave, CmsgSetLfgComment,
};
use crate::world::messages::liveness::{
    CmsgCompleteMovie, CmsgKeepAlive, CmsgLogoutCancel, CmsgLogoutRequest, CmsgPing,
    CmsgPlayerLogout, CmsgTimeSyncResponse,
};
use crate::world::messages::loot::{
    CmsgAutostoreLootItem, CmsgLoot, CmsgLootMasterGive, CmsgLootMoney, CmsgLootRelease,
    CmsgLootRoll, CmsgOptOutOfLoot, CmsgStoreLootInSlot, MsgRandomRollClient,
};
use crate::world::messages::mail::{
    CmsgGetMailList, CmsgMailCreateTextItem, CmsgMailDelete, CmsgMailMarkAsRead,
    CmsgMailReturnToSender, CmsgMailTakeItem, CmsgMailTakeMoney, CmsgQueryNextMailTime,
    CmsgSendMail,
};
use crate::world::messages::monster_movement::CmsgMoveSplineDone;
use crate::world::messages::movement_control::{
    ClientCounterAckKind, ClientMovementKind, ClientScalarAckKind, CmsgAuctionRemoveItem,
    CmsgCounterAck, CmsgForcePitchRateChangeAck, CmsgMoveCharmPortCheat, CmsgMoveSetRawPosition,
    CmsgMoveTimeSkipped, CmsgMovementEvent, CmsgQuestlogRemoveQuest, CmsgRemoveGlyph,
    CmsgScalarAck, CmsgSetActiveMover,
};
use crate::world::messages::pet::{
    CmsgBuyStableSlot, CmsgDismissCritter, CmsgListStabledPets, CmsgPetAbandon, CmsgPetAction,
    CmsgPetCancelAura, CmsgPetLearnTalent, CmsgPetNameQuery, CmsgPetRename, CmsgPetSetAction,
    CmsgPetSpellAutocast, CmsgPetStopAttack, CmsgRequestPetInfo, CmsgStablePet, CmsgStableSwapPet,
    CmsgUnstablePet,
};
use crate::world::messages::player_movement::{
    MsgMoveFallLand, MsgMoveHeartbeat, MsgMoveJump, MsgMoveSetFacing, MsgMoveSetPitch,
    MsgMoveSetRunMode, MsgMoveSetWalkMode, MsgMoveStartAscend, MsgMoveStartDescend,
    MsgMoveStartForward, MsgMoveStartPitchDown, MsgMoveStartPitchUp, MsgMoveStartStrafeLeft,
    MsgMoveStartStrafeRight, MsgMoveStartSwim, MsgMoveStartTurnLeft, MsgMoveStartTurnRight,
    MsgMoveStop, MsgMoveStopAscend, MsgMoveStopPitch, MsgMoveStopStrafe, MsgMoveStopSwim,
    MsgMoveStopTurn,
};
use crate::world::messages::presentation::{
    CmsgChangePlayerDifficulty, CmsgCompleteCinematic, CmsgNextCinematicCamera,
    CmsgOpeningCinematic, CmsgSetDungeonDifficulty,
};
use crate::world::messages::progression::{
    CmsgSetFactionAtwar, CmsgSetFactionInactive, CmsgSetWatchedFaction,
};
use crate::world::messages::query::{
    CmsgAreaSpiritHealerQuery, CmsgCorpseMapPositionQuery, CmsgCorpseQuery, CmsgCreatureQuery,
    CmsgGameobjectQuery, CmsgItemNameQuery, CmsgItemQuerySingle, CmsgItemTextQuery, CmsgNameQuery,
    CmsgNpcTextQuery, CmsgPageTextQuery, CmsgQueryTime, CmsgWorldStateUiTimerUpdate,
};
use crate::world::messages::quest::{
    CmsgPushQuestToParty, CmsgQueryQuestsCompleted, CmsgQuestConfirmAccept, CmsgQuestPoiQuery,
    CmsgQuestPushResult, CmsgQuestQuery, CmsgQuestgiverAcceptQuest, CmsgQuestgiverChooseReward,
    CmsgQuestgiverCompleteQuest, CmsgQuestgiverHello, CmsgQuestgiverQueryQuest,
    CmsgQuestgiverRequestReward, CmsgQuestgiverStatusMultipleQuery, CmsgQuestgiverStatusQuery,
};
use crate::world::messages::redirection::{
    CmsgRedirectionAuthProof, CmsgRedirectionFailed, CmsgSuspendCommsAck,
};
use crate::world::messages::referral::{CmsgAcceptLevelGrant, CmsgGrantLevel};
use crate::world::messages::social::{
    CmsgAddFriend, CmsgAddIgnore, CmsgComplain, CmsgContactList, CmsgDelFriend, CmsgDelIgnore,
    CmsgPlayedTime, CmsgSetContactNotes, CmsgSetPlayerDeclinedNames, CmsgSetTitle,
    CmsgStandStateChange, CmsgWho, CmsgWhois,
};
use crate::world::messages::spell_cast::{
    CmsgCancelCast, CmsgCancelChanneling, CmsgCastSpell, CmsgPetCastSpell, CmsgSpellClick,
    CmsgUpdateMissileTrajectory, CmsgUpdateProjectilePosition,
};
use crate::world::messages::spell_state::{
    CmsgCancelAura, CmsgCancelAutoRepeatSpell, CmsgCancelGrowthAura, CmsgCancelTempEnchantment,
    CmsgFarSight, CmsgGetMirrorimageData, CmsgSummonResponse, CmsgTotemDestroyed,
};
use crate::world::messages::spellbook::{
    CmsgLearnPreviewTalents, CmsgLearnPreviewTalentsPet, CmsgLearnTalent, CmsgSkillBuyRank,
    CmsgSkillBuyStep, CmsgTalentWipeConfirmClient, CmsgUnlearnSkill,
};
use crate::world::messages::taxi::{
    CmsgActivatetaxiexpress, CmsgCancelMountAura, CmsgEnabletaxi, CmsgMountspecialAnim,
    CmsgSetTaxiBenchmarkMode, CmsgTaxinodeStatusQuery, CmsgTaxiqueryavailablenodes, TaxiActivation,
};
use crate::world::messages::trade::{
    CmsgAcceptTrade, CmsgBeginTrade, CmsgBusyTrade, CmsgCancelTrade, CmsgClearTradeItem,
    CmsgIgnoreTrade, CmsgInitiateTrade, CmsgSetTradeGold, CmsgSetTradeItem, CmsgUnacceptTrade,
};
use crate::world::messages::transfer::{
    CmsgBinderActivate, CmsgLfgTeleport, CmsgMoveTeleportAck, CmsgMoveTeleportCheat,
    CmsgMoveWorldportAck, CmsgTeleportToUnit, CmsgWorldTeleport,
};
use crate::world::messages::vehicle::{
    CmsgChangeSeatsOnControlledVehicle, CmsgControllerEjectPassenger, CmsgDismissControlledVehicle,
    CmsgPlayerVehicleEnter, CmsgRequestVehicleExit, CmsgRequestVehicleNextSeat,
    CmsgRequestVehiclePrevSeat, CmsgRequestVehicleSwitchSeat,
};
use crate::world::messages::vendor::{
    CmsgAuctionSellItem, CmsgAutobankItem, CmsgAutostoreBankItem, CmsgBankerActivate,
    CmsgBuyBankSlot, CmsgBuyItem, CmsgBuyItemInSlot, CmsgBuybackItem, CmsgListInventory,
    CmsgRepairItem, CmsgSellItem, CmsgTrainerBuySpell, CmsgTrainerList,
};
use crate::world::messages::warden::CmsgWardenData;
use crate::world::opcode::{
    ClientOpcode, OpcodeError, ServerOpcode, resolve_client_opcode, resolve_server_opcode,
};

mod error;

/// One successfully decoded client-to-server world body.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub enum ClientWorldMessage {
    /// `CMSG_PLAYER_LOGOUT` (`0x004A`).
    PlayerLogout(CmsgPlayerLogout),
    /// `CMSG_LOGOUT_REQUEST` (`0x004B`).
    LogoutRequest(CmsgLogoutRequest),
    /// `CMSG_LOGOUT_CANCEL` (`0x004E`).
    LogoutCancel(CmsgLogoutCancel),
    /// `CMSG_PING` (`0x01DC`).
    Ping(CmsgPing),
    /// `CMSG_TIME_SYNC_RESP` (`0x0391`).
    TimeSyncResponse(CmsgTimeSyncResponse),
    /// `CMSG_KEEP_ALIVE` (`0x0407`).
    KeepAlive(CmsgKeepAlive),
    /// `CMSG_COMPLETE_MOVIE` (`0x0465`).
    CompleteMovie(CmsgCompleteMovie),
    /// `MSG_MOVE_START_BACKWARD` (`0x00B6`), owned by SPEC-020.
    MovementEvent(CmsgMovementEvent),
    /// `CMSG_MOVE_CHARM_PORT_CHEAT` (`0x00E0`), owned by SPEC-020.
    CharmPortCheat(CmsgMoveCharmPortCheat),
    /// `CMSG_MOVE_SET_RAW_POSITION` (`0x00E1`), owned by SPEC-020.
    MoveSetRawPosition(CmsgMoveSetRawPosition),
    /// A typed SPEC-020 client movement counter acknowledgement.
    CounterAck(CmsgCounterAck),
    /// A typed SPEC-020 client movement scalar acknowledgement.
    ScalarAck(CmsgScalarAck),
    /// `CMSG_FORCE_PITCH_RATE_CHANGE_ACK` (`0x045D`), owned by SPEC-020.
    ForcePitchRateChangeAck(CmsgForcePitchRateChangeAck),
    /// `CMSG_MOVE_TIME_SKIPPED` (`0x02CE`), owned by SPEC-020.
    MoveTimeSkipped(CmsgMoveTimeSkipped),
    /// `CMSG_MOVE_SPLINE_DONE` (`0x02C9`), owned by SPEC-021.
    MoveSplineDone(CmsgMoveSplineDone),
    /// `CMSG_MOUNTSPECIAL_ANIM` (`0x0171`), owned by SPEC-023.
    MountSpecialAnimation(CmsgMountspecialAnim),
    /// `CMSG_TAXINODE_STATUS_QUERY` (`0x01AA`), owned by SPEC-023.
    TaxiNodeStatusQuery(CmsgTaxinodeStatusQuery),
    /// `CMSG_TAXIQUERYAVAILABLENODES` (`0x01AC`), owned by SPEC-023.
    TaxiAvailableNodesQuery(CmsgTaxiqueryavailablenodes),
    /// `CMSG_ACTIVATETAXI` (`0x01AD`), owned by SPEC-023.
    ActivateTaxi(TaxiActivation),
    /// `CMSG_ACTIVATETAXIEXPRESS` (`0x0312`), owned by SPEC-023.
    ActivateTaxiExpress(CmsgActivatetaxiexpress),
    /// `CMSG_CANCEL_MOUNT_AURA` (`0x0375`), owned by SPEC-023.
    CancelMountAura(CmsgCancelMountAura),
    /// `CMSG_SET_TAXI_BENCHMARK_MODE` (`0x0389`), owned by SPEC-023.
    SetTaxiBenchmarkMode(CmsgSetTaxiBenchmarkMode),
    /// `CMSG_ENABLETAXI` (`0x0493`), owned by SPEC-023.
    EnableTaxi(CmsgEnabletaxi),
    /// `CMSG_DISMISS_CONTROLLED_VEHICLE` (`0x046D`), owned by SPEC-024.
    DismissControlledVehicle(CmsgDismissControlledVehicle),
    /// `CMSG_REQUEST_VEHICLE_EXIT` (`0x0476`), owned by SPEC-024.
    RequestVehicleExit(CmsgRequestVehicleExit),
    /// `CMSG_REQUEST_VEHICLE_PREV_SEAT` (`0x0477`), owned by SPEC-024.
    RequestVehiclePrevSeat(CmsgRequestVehiclePrevSeat),
    /// `CMSG_REQUEST_VEHICLE_NEXT_SEAT` (`0x0478`), owned by SPEC-024.
    RequestVehicleNextSeat(CmsgRequestVehicleNextSeat),
    /// `CMSG_REQUEST_VEHICLE_SWITCH_SEAT` (`0x0479`), owned by SPEC-024.
    RequestVehicleSwitchSeat(CmsgRequestVehicleSwitchSeat),
    /// `CMSG_CHANGE_SEATS_ON_CONTROLLED_VEHICLE` (`0x049B`), owned by SPEC-024.
    ChangeSeatsOnControlledVehicle(CmsgChangeSeatsOnControlledVehicle),
    /// `CMSG_PLAYER_VEHICLE_ENTER` (`0x04A8`), owned by SPEC-024.
    PlayerVehicleEnter(CmsgPlayerVehicleEnter),
    /// `CMSG_CONTROLLER_EJECT_PASSENGER` (`0x04A9`), owned by SPEC-024.
    ControllerEjectPassenger(CmsgControllerEjectPassenger),
    /// `CMSG_ATTACKSWING` (`0x0141`), owned by SPEC-028.
    AttackSwing(CmsgAttackSwing),
    /// `CMSG_ATTACKSTOP` (`0x0142`), owned by SPEC-028.
    AttackStop(CmsgAttackStop),
    /// `CMSG_DUEL_ACCEPTED` (`0x016C`), owned by SPEC-028.
    DuelAccepted(CmsgDuelAccepted),
    /// `CMSG_DUEL_CANCELLED` (`0x016D`), owned by SPEC-028.
    DuelCancelled(CmsgDuelCancelled),
    /// `CMSG_QUESTLOG_REMOVE_QUEST` (`0x0194`), owned by SPEC-020.
    QuestlogRemoveQuest(CmsgQuestlogRemoveQuest),
    /// `CMSG_AUCTION_REMOVE_ITEM` (`0x0257`), owned by SPEC-020.
    AuctionRemoveItem(CmsgAuctionRemoveItem),
    /// `CMSG_SET_ACTIVE_MOVER` (`0x026A`), owned by SPEC-020.
    SetActiveMover(CmsgSetActiveMover),
    /// `CMSG_REMOVE_GLYPH` (`0x048A`), owned by SPEC-020.
    RemoveGlyph(CmsgRemoveGlyph),
    /// `CMSG_GAMEOBJ_USE` (`0x00B1`), owned by SPEC-027.
    GameObjectUse(CmsgGameObjectUse),
    /// `CMSG_AREATRIGGER` (`0x00B4`), owned by SPEC-027.
    AreaTrigger(CmsgAreaTrigger),
    /// `CMSG_GAMEOBJ_REPORT_USE` (`0x0481`), owned by SPEC-027.
    GameObjectReportUse(CmsgGameObjectReportUse),
    /// `CMSG_AUTH_SESSION` (`0x01ED`), owned by SPEC-014.
    AuthSession(CmsgAuthSession),
    /// `CMSG_BOT_DETECTED2` (`0x0017`), owned by SPEC-064.
    BotDetected2(CmsgBotDetected2),
    /// `CMSG_BOT_DETECTED` (`0x03C0`), owned by SPEC-064.
    BotDetected(CmsgBotDetected),
    /// `CMSG_QUERY_INSPECT_ACHIEVEMENTS` (`0x046B`), owned by SPEC-054.
    QueryInspectAchievements(CmsgQueryInspectAchievements),
    /// `CMSG_TUTORIAL_FLAG` (`0x00FE`), owned by SPEC-056.
    TutorialFlag(CmsgTutorialFlag),
    /// `CMSG_TUTORIAL_CLEAR` (`0x00FF`), owned by SPEC-056.
    TutorialClear(CmsgTutorialClear),
    /// `CMSG_TUTORIAL_RESET` (`0x0100`), owned by SPEC-056.
    TutorialReset(CmsgTutorialReset),
    /// `CMSG_SET_ACTION_BUTTON` (`0x0128`), owned by SPEC-056.
    SetActionButton(CmsgSetActionButton),
    /// `CMSG_SET_SELECTION` (`0x013D`), owned by SPEC-056.
    SetSelection(CmsgSetSelection),
    /// `CMSG_DELETEEQUIPMENT_SET` (`0x013E`), owned by SPEC-056.
    DeleteEquipmentSet(CmsgDeleteEquipmentSet),
    /// `CMSG_REPOP_REQUEST` (`0x015A`), owned by SPEC-056.
    RepopRequest(CmsgRepopRequest),
    /// `CMSG_SET_SHEATHED` (`0x01E0`), owned by SPEC-056.
    SetSheathed(CmsgSetSheathed),
    /// `CMSG_ZONEUPDATE` (`0x01F4`), owned by SPEC-056.
    ZoneUpdate(CmsgZoneUpdate),
    /// `CMSG_REQUEST_ACCOUNT_DATA` (`0x020A`), owned by SPEC-056.
    RequestAccountData(CmsgRequestAccountData),
    /// `CMSG_UPDATE_ACCOUNT_DATA` (`0x020B`), compressed body owned by SPEC-056.
    UpdateAccountData(CmsgUpdateAccountData),
    /// `CMSG_SET_ACTIONBAR_TOGGLES` (`0x02BF`), owned by SPEC-056.
    SetActionbarToggles(CmsgSetActionbarToggles),
    /// `CMSG_READY_FOR_ACCOUNT_DATA_TIMES` (`0x04FF`), owned by SPEC-056.
    ReadyForAccountDataTimes(CmsgReadyForAccountDataTimes),
    /// `CMSG_WARDEN_DATA` (`0x02E7`), opaque body owned by SPEC-058.
    WardenData(CmsgWardenData),
    /// `CMSG_OPENING_CINEMATIC` (`0x00F9`), owned by SPEC-057.
    OpeningCinematic(CmsgOpeningCinematic),
    /// `CMSG_NEXT_CINEMATIC_CAMERA` (`0x00FB`), owned by SPEC-057.
    NextCinematicCamera(CmsgNextCinematicCamera),
    /// `CMSG_COMPLETE_CINEMATIC` (`0x00FC`), owned by SPEC-057.
    CompleteCinematic(CmsgCompleteCinematic),
    /// `CMSG_CHANGEPLAYER_DIFFICULTY` (`0x01FD`), owned by SPEC-057.
    ChangePlayerDifficulty(CmsgChangePlayerDifficulty),
    /// C→S `MSG_SET_DUNGEON_DIFFICULTY` (`0x0329`), owned by SPEC-057.
    SetDungeonDifficulty(CmsgSetDungeonDifficulty),
    /// `CMSG_GET_MAIL_LIST` (`0x023C`), owned by SPEC-039.
    GetMailList(CmsgGetMailList),
    /// `CMSG_MAIL_MARK_AS_READ` (`0x023D`), owned by SPEC-039.
    MailMarkAsRead(CmsgMailMarkAsRead),
    /// `CMSG_MAIL_TAKE_MONEY` (`0x0246`), owned by SPEC-039.
    MailTakeMoney(CmsgMailTakeMoney),
    /// `CMSG_MAIL_TAKE_ITEM` (`0x0245`), owned by SPEC-039.
    MailTakeItem(CmsgMailTakeItem),
    /// `CMSG_MAIL_DELETE` (`0x0249`), owned by SPEC-039.
    MailDelete(CmsgMailDelete),
    /// `CMSG_MAIL_CREATE_TEXT_ITEM` (`0x024A`), owned by SPEC-039.
    MailCreateTextItem(CmsgMailCreateTextItem),
    /// `CMSG_SEND_MAIL` (`0x0283`), owned by SPEC-039.
    SendMail(CmsgSendMail),
    /// C→S `MSG_QUERY_NEXT_MAIL_TIME` (`0x0284`), owned by SPEC-039.
    QueryNextMailTime(CmsgQueryNextMailTime),
    /// `CMSG_MAIL_RETURN_TO_SENDER` (`0x0288`), owned by SPEC-039.
    MailReturnToSender(CmsgMailReturnToSender),
    /// `CMSG_CHAR_CREATE` (`0x0036`), owned by SPEC-015.
    CharCreate(CmsgCharCreate),
    /// `CMSG_CHAR_ENUM` (`0x0037`), owned by SPEC-015.
    CharEnum(CmsgCharEnum),
    /// `CMSG_CHAR_DELETE` (`0x0038`), owned by SPEC-015.
    CharDelete(CmsgCharDelete),
    /// `CMSG_PLAYER_LOGIN` (`0x003D`), owned by SPEC-015.
    PlayerLogin(CmsgPlayerLogin),
    /// `CMSG_CHAR_RENAME` (`0x02C7`), owned by SPEC-015.
    CharRename(CmsgCharRename),
    /// `CMSG_ALTER_APPEARANCE` (`0x0426`), owned by SPEC-015.
    AlterAppearance(CmsgAlterAppearance),
    /// C→S `MSG_REALM_SPLIT` (`0x038C`), owned by SPEC-015.
    RealmSplit(CmsgRealmSplit),
    /// `CMSG_CHAR_CUSTOMIZE` (`0x0473`), owned by SPEC-015.
    CharCustomize(CmsgCharCustomize),
    /// `CMSG_CHAR_FACTION_CHANGE` (`0x04D9`), owned by SPEC-015.
    CharFactionChange(CmsgCharFactionChange),
    /// `CMSG_CHAR_RACE_CHANGE` (`0x04F8`), owned by SPEC-015.
    CharRaceChange(CmsgCharRaceChange),
    /// `CMSG_AREA_SPIRIT_HEALER_QUERY` (`0x02E2`), owned by SPEC-017.
    AreaSpiritHealerQuery(CmsgAreaSpiritHealerQuery),
    /// C→S `MSG_CORPSE_MAP_POSITION_QUERY` (`0x04B6`), owned by SPEC-017.
    CorpseMapPositionQuery(CmsgCorpseMapPositionQuery),
    /// C→S `MSG_CORPSE_QUERY` (`0x0216`), owned by SPEC-017.
    CorpseQuery(CmsgCorpseQuery),
    /// `CMSG_CREATURE_QUERY` (`0x0060`), owned by SPEC-017.
    CreatureQuery(CmsgCreatureQuery),
    /// `CMSG_GAMEOBJECT_QUERY` (`0x005E`), owned by SPEC-017.
    GameobjectQuery(CmsgGameobjectQuery),
    /// `CMSG_ITEM_NAME_QUERY` (`0x02C4`), owned by SPEC-017.
    ItemNameQuery(CmsgItemNameQuery),
    /// `CMSG_ITEM_QUERY_SINGLE` (`0x0056`), owned by SPEC-017.
    ItemQuerySingle(CmsgItemQuerySingle),
    /// `CMSG_ITEM_TEXT_QUERY` (`0x0243`), owned by SPEC-017.
    ItemTextQuery(CmsgItemTextQuery),
    /// `CMSG_NAME_QUERY` (`0x0050`), owned by SPEC-017.
    NameQuery(CmsgNameQuery),
    /// `CMSG_NPC_TEXT_QUERY` (`0x017F`), owned by SPEC-017.
    NpcTextQuery(CmsgNpcTextQuery),
    /// `CMSG_PAGE_TEXT_QUERY` (`0x005A`), owned by SPEC-017.
    PageTextQuery(CmsgPageTextQuery),
    /// `CMSG_QUERY_TIME` (`0x01CE`), owned by SPEC-017.
    QueryTime(CmsgQueryTime),
    /// `CMSG_WORLD_STATE_UI_TIMER_UPDATE` (`0x04F6`), owned by SPEC-017.
    WorldStateUiTimerUpdate(CmsgWorldStateUiTimerUpdate),
    /// `CMSG_RESURRECT_RESPONSE` (`0x015C`), owned by SPEC-029.
    ResurrectResponse(CmsgResurrectResponse),
    /// `CMSG_RECLAIM_CORPSE` (`0x01D2`), owned by SPEC-029.
    ReclaimCorpse(CmsgReclaimCorpse),
    /// `CMSG_SPIRIT_HEALER_ACTIVATE` (`0x021C`), owned by SPEC-029.
    SpiritHealerActivate(CmsgSpiritHealerActivate),
    /// `CMSG_SELF_RES` (`0x02B3`), owned by SPEC-029.
    SelfRes(CmsgSelfRes),
    /// `CMSG_HEARTH_AND_RESURRECT` (`0x049C`), owned by SPEC-029.
    HearthAndResurrect(CmsgHearthAndResurrect),
    /// `CMSG_CAST_SPELL` (`0x012E`), owned by SPEC-030.
    CastSpell(CmsgCastSpell),
    /// `CMSG_CANCEL_CAST` (`0x012F`), owned by SPEC-030.
    CancelCast(CmsgCancelCast),
    /// `CMSG_CANCEL_CHANNELLING` (`0x013B`), owned by SPEC-030.
    CancelChanneling(CmsgCancelChanneling),
    /// `CMSG_PET_CAST_SPELL` (`0x01F0`), owned by SPEC-030.
    PetCastSpell(CmsgPetCastSpell),
    /// `CMSG_SPELLCLICK` (`0x03F8`), owned by SPEC-030.
    SpellClick(CmsgSpellClick),
    /// `CMSG_UPDATE_MISSILE_TRAJECTORY` (`0x0462`), owned by SPEC-030.
    UpdateMissileTrajectory(CmsgUpdateMissileTrajectory),
    /// `CMSG_UPDATE_PROJECTILE_POSITION` (`0x04BE`), owned by SPEC-030.
    UpdateProjectilePosition(CmsgUpdateProjectilePosition),
    /// `CMSG_CANCEL_AURA` (`0x0136`), owned by SPEC-031.
    CancelAura(CmsgCancelAura),
    /// `CMSG_CANCEL_AUTO_REPEAT_SPELL` (`0x026D`), owned by SPEC-031.
    CancelAutoRepeatSpell(CmsgCancelAutoRepeatSpell),
    /// `CMSG_FAR_SIGHT` (`0x027A`), owned by SPEC-031.
    FarSight(CmsgFarSight),
    /// `CMSG_CANCEL_GROWTH_AURA` (`0x029B`), owned by SPEC-031.
    CancelGrowthAura(CmsgCancelGrowthAura),
    /// `CMSG_SUMMON_RESPONSE` (`0x02AC`), owned by SPEC-031.
    SummonResponse(CmsgSummonResponse),
    /// `CMSG_CANCEL_TEMP_ENCHANTMENT` (`0x0379`), owned by SPEC-031.
    CancelTempEnchantment(CmsgCancelTempEnchantment),
    /// `CMSG_GET_MIRRORIMAGE_DATA` (`0x0401`), owned by SPEC-031.
    GetMirrorimageData(CmsgGetMirrorimageData),
    /// `CMSG_TOTEM_DESTROYED` (`0x0414`), owned by SPEC-031.
    TotemDestroyed(CmsgTotemDestroyed),
    /// `CMSG_UNLEARN_SKILL` (`0x0202`), owned by SPEC-033.
    UnlearnSkill(CmsgUnlearnSkill),
    /// `CMSG_SKILL_BUY_STEP` (`0x021F`), owned by SPEC-033.
    SkillBuyStep(CmsgSkillBuyStep),
    /// `CMSG_SKILL_BUY_RANK` (`0x0220`), owned by SPEC-033.
    SkillBuyRank(CmsgSkillBuyRank),
    /// `CMSG_LEARN_TALENT` (`0x0251`), owned by SPEC-033.
    LearnTalent(CmsgLearnTalent),
    /// C→S `MSG_TALENT_WIPE_CONFIRM` (`0x02AA`), owned by SPEC-033.
    TalentWipeConfirm(CmsgTalentWipeConfirmClient),
    /// `CMSG_LEARN_PREVIEW_TALENTS` (`0x04C1`), owned by SPEC-033.
    LearnPreviewTalents(CmsgLearnPreviewTalents),
    /// `CMSG_LEARN_PREVIEW_TALENTS_PET` (`0x04C2`), owned by SPEC-033.
    LearnPreviewTalentsPet(CmsgLearnPreviewTalentsPet),
    /// `CMSG_USE_ITEM` (`0x00AB`), owned by SPEC-034.
    UseItem(CmsgUseItem),
    /// `CMSG_OPEN_ITEM` (`0x00AC`), owned by SPEC-034.
    OpenItem(CmsgOpenItem),
    /// `CMSG_READ_ITEM` (`0x00AD`), owned by SPEC-034.
    ReadItem(CmsgReadItem),
    /// `CMSG_AUTOSTORE_GROUND_ITEM` (`0x0107`), owned by SPEC-034.
    AutoStoreGroundItem(CmsgAutoStoreGroundItem),
    /// `CMSG_AUTOEQUIP_ITEM` (`0x010A`), owned by SPEC-034.
    AutoEquipItem(CmsgAutoEquipItem),
    /// `CMSG_AUTOSTORE_BAG_ITEM` (`0x010B`), owned by SPEC-034.
    AutoStoreBagItem(CmsgAutoStoreBagItem),
    /// `CMSG_SWAP_ITEM` (`0x010C`), owned by SPEC-034.
    SwapItem(CmsgSwapItem),
    /// `CMSG_SWAP_INV_ITEM` (`0x010D`), owned by SPEC-034.
    SwapInvItem(CmsgSwapInvItem),
    /// `CMSG_SPLIT_ITEM` (`0x010E`), owned by SPEC-034.
    SplitItem(CmsgSplitItem),
    /// `CMSG_AUTOEQUIP_ITEM_SLOT` (`0x010F`), owned by SPEC-034.
    AutoEquipItemSlot(CmsgAutoEquipItemSlot),
    /// `CMSG_DESTROYITEM` (`0x0111`), owned by SPEC-034.
    DestroyItem(CmsgDestroyItem),
    /// `CMSG_INSPECT` (`0x0114`), owned by SPEC-034.
    Inspect(CmsgInspect),
    /// `CMSG_SET_AMMO` (`0x0268`), owned by SPEC-034.
    SetAmmo(CmsgSetAmmo),
    /// `CMSG_SOCKET_GEMS` (`0x0347`), owned by SPEC-034.
    SocketGems(CmsgSocketGems),
    /// `CMSG_WRAP_ITEM` (`0x01D3`), owned by SPEC-034.
    WrapItem(CmsgWrapItem),
    /// `CMSG_SHOWING_HELM` (`0x02B9`), owned by SPEC-034.
    ToggleHelm(CmsgToggleHelm),
    /// `CMSG_SHOWING_CLOAK` (`0x02BA`), owned by SPEC-034.
    ToggleCloak(CmsgToggleCloak),
    /// `CMSG_ITEM_REFUND_INFO` (`0x04B3`), owned by SPEC-034.
    ItemRefundInfo(CmsgItemRefundInfo),
    /// `CMSG_ITEM_REFUND` (`0x04B4`), owned by SPEC-034.
    ItemRefund(CmsgItemRefund),
    /// `CMSG_EQUIPMENT_SET_SAVE` (`0x04BD`), owned by SPEC-034.
    EquipmentSetSave(CmsgEquipmentSetSave),
    /// `CMSG_EQUIPMENT_SET_USE` (`0x04D5`), owned by SPEC-034.
    EquipmentSetUse(CmsgEquipmentSetUse),
    /// `CMSG_LIST_INVENTORY` (`0x019E`), owned by SPEC-035.
    ListInventory(CmsgListInventory),
    /// `CMSG_SELL_ITEM` (`0x01A0`), owned by SPEC-035.
    SellItem(CmsgSellItem),
    /// `CMSG_BUY_ITEM` (`0x01A2`), owned by SPEC-035.
    BuyItem(CmsgBuyItem),
    /// `CMSG_BUY_ITEM_IN_SLOT` (`0x01A3`), owned by SPEC-035.
    BuyItemInSlot(CmsgBuyItemInSlot),
    /// `CMSG_TRAINER_LIST` (`0x01B0`), owned by SPEC-035.
    TrainerList(CmsgTrainerList),
    /// `CMSG_TRAINER_BUY_SPELL` (`0x01B2`), owned by SPEC-035.
    TrainerBuySpell(CmsgTrainerBuySpell),
    /// `CMSG_BANKER_ACTIVATE` (`0x01B7`), owned by SPEC-035.
    BankerActivate(CmsgBankerActivate),
    /// `CMSG_BUY_BANK_SLOT` (`0x01B9`), owned by SPEC-035.
    BuyBankSlot(CmsgBuyBankSlot),
    /// `CMSG_AUCTION_SELL_ITEM` (`0x0256`), owned by SPEC-035.
    AuctionSellItem(CmsgAuctionSellItem),
    /// `CMSG_AUTOSTORE_BANK_ITEM` (`0x0282`), owned by SPEC-035.
    AutostoreBankItem(CmsgAutostoreBankItem),
    /// `CMSG_AUTOBANK_ITEM` (`0x0283`), owned by SPEC-035.
    AutobankItem(CmsgAutobankItem),
    /// `CMSG_BUYBACK_ITEM` (`0x0290`), owned by SPEC-035.
    BuybackItem(CmsgBuybackItem),
    /// `CMSG_REPAIR_ITEM` (`0x02A8`), owned by SPEC-035.
    RepairItem(CmsgRepairItem),
    /// `CMSG_AUTOSTORE_LOOT_ITEM` (`0x0108`), owned by SPEC-036.
    AutostoreLootItem(CmsgAutostoreLootItem),
    /// `CMSG_STORE_LOOT_IN_SLOT` (`0x0109`), owned by SPEC-036.
    StoreLootInSlot(CmsgStoreLootInSlot),
    /// `CMSG_LOOT` (`0x015D`), owned by SPEC-036.
    Loot(CmsgLoot),
    /// `CMSG_LOOT_MONEY` (`0x015E`), owned by SPEC-036.
    LootMoney(CmsgLootMoney),
    /// `CMSG_LOOT_RELEASE` (`0x015F`), owned by SPEC-036.
    LootRelease(CmsgLootRelease),
    /// C→S `MSG_RANDOM_ROLL` (`0x01FB`), owned by SPEC-036.
    RandomRollClient(MsgRandomRollClient),
    /// `CMSG_LOOT_ROLL` (`0x02A0`), owned by SPEC-036.
    LootRoll(CmsgLootRoll),
    /// `CMSG_LOOT_MASTER_GIVE` (`0x02A3`), owned by SPEC-036.
    LootMasterGive(CmsgLootMasterGive),
    /// `CMSG_OPT_OUT_OF_LOOT` (`0x0409`), owned by SPEC-036.
    OptOutOfLoot(CmsgOptOutOfLoot),
    /// `CMSG_INITIATE_TRADE` (`0x0116`), owned by SPEC-037.
    InitiateTrade(CmsgInitiateTrade),
    /// `CMSG_BEGIN_TRADE` (`0x0117`), owned by SPEC-037.
    BeginTrade(CmsgBeginTrade),
    /// `CMSG_BUSY_TRADE` (`0x0118`), owned by SPEC-037.
    BusyTrade(CmsgBusyTrade),
    /// `CMSG_IGNORE_TRADE` (`0x0119`), owned by SPEC-037.
    IgnoreTrade(CmsgIgnoreTrade),
    /// `CMSG_ACCEPT_TRADE` (`0x011A`), owned by SPEC-037.
    AcceptTrade(CmsgAcceptTrade),
    /// `CMSG_UNACCEPT_TRADE` (`0x011B`), owned by SPEC-037.
    UnacceptTrade(CmsgUnacceptTrade),
    /// `CMSG_CANCEL_TRADE` (`0x011C`), owned by SPEC-037.
    CancelTrade(CmsgCancelTrade),
    /// `CMSG_SET_TRADE_ITEM` (`0x011D`), owned by SPEC-037.
    SetTradeItem(CmsgSetTradeItem),
    /// `CMSG_CLEAR_TRADE_ITEM` (`0x011E`), owned by SPEC-037.
    ClearTradeItem(CmsgClearTradeItem),
    /// `CMSG_SET_TRADE_GOLD` (`0x011F`), owned by SPEC-037.
    SetTradeGold(CmsgSetTradeGold),
    /// C→S `MSG_AUCTION_HELLO` (`0x0255`), owned by SPEC-038.
    AuctionHello(CmsgAuctionHello),
    /// `CMSG_AUCTION_LIST_ITEMS` (`0x0258`), owned by SPEC-038.
    AuctionListItems(CmsgAuctionListItems),
    /// `CMSG_AUCTION_LIST_OWNER_ITEMS` (`0x0259`), owned by SPEC-038.
    AuctionListOwnerItems(CmsgAuctionListOwnerItems),
    /// `CMSG_AUCTION_PLACE_BID` (`0x025A`), owned by SPEC-038.
    AuctionPlaceBid(CmsgAuctionPlaceBid),
    /// `CMSG_AUCTION_LIST_BIDDER_ITEMS` (`0x0264`), owned by SPEC-038.
    AuctionListBidderItems(CmsgAuctionListBidderItems),
    /// `CMSG_AUCTION_LIST_PENDING_SALES` (`0x048F`), owned by SPEC-038.
    AuctionListPendingSales(CmsgAuctionListPendingSales),
    /// `CMSG_GROUP_INVITE` (`0x006E`), owned by SPEC-042.
    GroupInvite(CmsgGroupInvite),
    /// `CMSG_GROUP_ACCEPT` (`0x0072`), owned by SPEC-042.
    GroupAccept(CmsgGroupAccept),
    /// `CMSG_GROUP_DECLINE` (`0x0073`), owned by SPEC-042.
    GroupDecline(CmsgGroupDecline),
    /// `CMSG_GROUP_UNINVITE_GUID` (`0x0076`), owned by SPEC-042.
    GroupUninviteGuid(CmsgGroupUninviteGuid),
    /// `CMSG_GROUP_SET_LEADER` (`0x0078`), owned by SPEC-042.
    GroupSetLeader(CmsgGroupSetLeader),
    /// `CMSG_LOOT_METHOD` (`0x007A`), owned by SPEC-042.
    LootMethod(CmsgLootMethod),
    /// `CMSG_GROUP_DISBAND` (`0x007B`), owned by SPEC-042.
    GroupDisband(CmsgGroupDisband),
    /// `CMSG_INSTANCE_LOCK_RESPONSE` (`0x013F`), owned by SPEC-042.
    InstanceLockResponse(CmsgInstanceLockResponse),
    /// C→S `MSG_MINIMAP_PING` (`0x01D5`), owned by SPEC-042.
    MinimapPingClient(CmsgMinimapPing),
    /// `CMSG_GROUP_CHANGE_SUB_GROUP` (`0x027E`), owned by SPEC-042.
    GroupChangeSubGroup(CmsgGroupChangeSubGroup),
    /// `CMSG_REQUEST_PARTY_MEMBER_STATS` (`0x027F`), owned by SPEC-042.
    RequestPartyMemberStats(CmsgRequestPartyMemberStats),
    /// `CMSG_GROUP_SWAP_SUB_GROUP` (`0x0280`), owned by SPEC-042.
    GroupSwapSubGroup(CmsgGroupSwapSubGroup),
    /// `CMSG_GROUP_RAID_CONVERT` (`0x028E`), owned by SPEC-042.
    GroupRaidConvert(CmsgGroupRaidConvert),
    /// `CMSG_GROUP_ASSISTANT_LEADER` (`0x028F`), owned by SPEC-042.
    GroupAssistantLeader(CmsgGroupAssistantLeader),
    /// `CMSG_SET_SAVED_INSTANCE_EXTEND` (`0x0292`), owned by SPEC-042.
    SetSavedInstanceExtend(CmsgSetSavedInstanceExtend),
    /// `CMSG_REQUEST_RAID_INFO` (`0x02CD`), owned by SPEC-042.
    RequestRaidInfo(CmsgRequestRaidInfo),
    /// `CMSG_RESET_INSTANCES` (`0x031D`), owned by SPEC-042.
    ResetInstances(CmsgResetInstances),
    /// C→S `MSG_RAID_TARGET_UPDATE` (`0x0321`), owned by SPEC-042.
    RaidTargetUpdateClient(CmsgRaidTargetUpdate),
    /// C→S `MSG_RAID_READY_CHECK` (`0x0322`), owned by SPEC-042.
    RaidReadyCheckClient(CmsgRaidReadyCheck),
    /// `CMSG_LFD_PARTY_LOCK_INFO_REQUEST` (`0x0371`), owned by SPEC-042.
    LfdPartyLockInfoRequest(CmsgLfdPartyLockInfoRequest),
    /// `CMSG_PARTY_ASSIGNMENT` (`0x038E`), owned by SPEC-042.
    PartyAssignment(CmsgPartyAssignment),
    /// `CMSG_PARTY_SILENCE` (`0x03DD`), owned by SPEC-042.
    PartySilence(CmsgPartySilence),
    /// `CMSG_PARTY_UNSILENCE` (`0x03DE`), owned by SPEC-042.
    PartyUnsilence(CmsgPartyUnsilence),
    /// C→S `MSG_RAID_READY_CHECK_FINISHED` (`0x03C6`), owned by SPEC-042.
    RaidReadyCheckFinishedClient(CmsgRaidReadyCheckFinished),
    /// `CMSG_GUILD_DEMOTE` (`0x008C`), owned by SPEC-044.
    GuildDemote(CmsgGuildDemote),
    /// `CMSG_MESSAGECHAT` (`0x0095`), owned by SPEC-044.
    MessageChat(CmsgMessageChat),
    /// `CMSG_JOIN_CHANNEL` (`0x0097`), owned by SPEC-044.
    JoinChannel(CmsgJoinChannel),
    /// `CMSG_LEAVE_CHANNEL` (`0x0098`), owned by SPEC-044.
    LeaveChannel(CmsgLeaveChannel),
    /// `CMSG_EMOTE` (`0x0102`), owned by SPEC-044.
    Emote(CmsgEmote),
    /// `CMSG_TEXT_EMOTE` (`0x0104`), owned by SPEC-044.
    TextEmote(CmsgTextEmote),
    /// `CMSG_CHAT_IGNORED` (`0x0225`), owned by SPEC-044.
    ChatIgnored(CmsgChatIgnored),
    /// `CMSG_CHAT_FILTERED` (`0x0331`), owned by SPEC-044.
    ChatFiltered(CmsgChatFiltered),
    /// `CMSG_CHANNEL_LIST` (`0x009A`), owned by SPEC-045.
    ChannelList(CmsgChannelList),
    /// `CMSG_CHANNEL_PASSWORD` (`0x009C`), owned by SPEC-045.
    ChannelPassword(CmsgChannelPassword),
    /// `CMSG_CHANNEL_SET_OWNER` (`0x009D`), owned by SPEC-045.
    ChannelSetOwner(CmsgChannelSetOwner),
    /// `CMSG_CHANNEL_OWNER` (`0x009E`), owned by SPEC-045.
    ChannelOwner(CmsgChannelOwner),
    /// `CMSG_CHANNEL_MODERATOR` (`0x009F`), owned by SPEC-045.
    ChannelModerator(CmsgChannelModerator),
    /// `CMSG_CHANNEL_UNMODERATOR` (`0x00A0`), owned by SPEC-045.
    ChannelUnmoderator(CmsgChannelUnmoderator),
    /// `CMSG_CHANNEL_MUTE` (`0x00A1`), owned by SPEC-045.
    ChannelMute(CmsgChannelMute),
    /// `CMSG_CHANNEL_UNMUTE` (`0x00A2`), owned by SPEC-045.
    ChannelUnmute(CmsgChannelUnmute),
    /// `CMSG_CHANNEL_INVITE` (`0x00A3`), owned by SPEC-045.
    ChannelInvite(CmsgChannelInvite),
    /// `CMSG_CHANNEL_KICK` (`0x00A4`), owned by SPEC-045.
    ChannelKick(CmsgChannelKick),
    /// `CMSG_CHANNEL_BAN` (`0x00A5`), owned by SPEC-045.
    ChannelBan(CmsgChannelBan),
    /// `CMSG_CHANNEL_UNBAN` (`0x00A6`), owned by SPEC-045.
    ChannelUnban(CmsgChannelUnban),
    /// `CMSG_CHANNEL_ANNOUNCEMENTS` (`0x00A7`), owned by SPEC-045.
    ChannelAnnouncements(CmsgChannelAnnouncements),
    /// `CMSG_VOICE_SESSION_ENABLE` (`0x03AF`), owned by SPEC-045.
    VoiceSessionEnable(CmsgVoiceSessionEnable),
    /// `CMSG_CHANNEL_SILENCE_VOICE` (`0x03CC`), owned by SPEC-045.
    ChannelSilenceVoice(CmsgChannelSilenceVoice),
    /// `CMSG_CHANNEL_SILENCE_ALL` (`0x03CD`), owned by SPEC-045.
    ChannelSilenceAll(CmsgChannelSilenceAll),
    /// `CMSG_CHANNEL_UNSILENCE_VOICE` (`0x03CE`), owned by SPEC-045.
    ChannelUnsilenceVoice(CmsgChannelUnsilenceVoice),
    /// `CMSG_CHANNEL_UNSILENCE_ALL` (`0x03CF`), owned by SPEC-045.
    ChannelUnsilenceAll(CmsgChannelUnsilenceAll),
    /// `CMSG_CHANNEL_DISPLAY_LIST` (`0x03D2`), owned by SPEC-045.
    ChannelDisplayList(CmsgChannelDisplayList),
    /// `CMSG_SET_ACTIVE_VOICE_CHANNEL` (`0x03D3`), owned by SPEC-045.
    SetActiveVoiceChannel(CmsgSetActiveVoiceChannel),
    /// `CMSG_CHANNEL_VOICE_ON` (`0x03D6`), owned by SPEC-045.
    ChannelVoiceOn(CmsgChannelVoiceOn),
    /// `CMSG_CHANNEL_VOICE_OFF` (`0x03D7`), owned by SPEC-045.
    ChannelVoiceOff(CmsgChannelVoiceOff),
    /// `CMSG_ADD_VOICE_IGNORE` (`0x03DB`), owned by SPEC-045.
    AddVoiceIgnore(CmsgAddVoiceIgnore),
    /// `CMSG_DEL_VOICE_IGNORE` (`0x03DC`), owned by SPEC-045.
    DeleteVoiceIgnore(CmsgDelVoiceIgnore),
    /// `CMSG_SET_CHANNEL_WATCH` (`0x03EF`), owned by SPEC-045.
    SetChannelWatch(CmsgSetChannelWatch),
    /// `CMSG_CLEAR_CHANNEL_WATCH` (`0x03F3`), owned by SPEC-045.
    ClearChannelWatch(CmsgClearChannelWatch),
    /// `CMSG_GUILD_QUERY` (`0x0054`), owned by SPEC-046.
    GuildQuery(CmsgGuildQuery),
    /// `CMSG_GUILD_INVITE` (`0x0082`), owned by SPEC-046.
    GuildInvite(CmsgGuildInvite),
    /// `CMSG_GUILD_ACCEPT` (`0x0084`), owned by SPEC-046.
    GuildAccept(CmsgGuildAccept),
    /// `CMSG_GUILD_DECLINE` (`0x0085`), owned by SPEC-046.
    GuildDecline(CmsgGuildDecline),
    /// `CMSG_GUILD_INFO` (`0x0087`), owned by SPEC-046.
    GuildInfoRequest(CmsgGuildInfo),
    /// `CMSG_GUILD_ROSTER` (`0x0089`), owned by SPEC-046.
    GuildRosterRequest(CmsgGuildRoster),
    /// `CMSG_GUILD_PROMOTE` (`0x008B`), owned by SPEC-046.
    GuildPromote(CmsgGuildPromote),
    /// `CMSG_GUILD_LEAVE` (`0x008D`), owned by SPEC-046.
    GuildLeave(CmsgGuildLeave),
    /// `CMSG_GUILD_REMOVE` (`0x008E`), owned by SPEC-046.
    GuildRemove(CmsgGuildRemove),
    /// `CMSG_GUILD_DISBAND` (`0x008F`), owned by SPEC-046.
    GuildDisband(CmsgGuildDisband),
    /// `CMSG_GUILD_LEADER` (`0x0090`), owned by SPEC-046.
    GuildLeader(CmsgGuildLeader),
    /// `CMSG_GUILD_MOTD` (`0x0091`), owned by SPEC-046.
    GuildMotd(CmsgGuildMotd),
    /// C→S `MSG_SAVE_GUILD_EMBLEM` (`0x01F1`), owned by SPEC-046.
    SaveGuildEmblemClient(CmsgSaveGuildEmblem),
    /// `CMSG_GUILD_RANK` (`0x0231`), owned by SPEC-046.
    GuildRank(CmsgGuildRank),
    /// `CMSG_GUILD_ADD_RANK` (`0x0232`), owned by SPEC-046.
    GuildAddRank(CmsgGuildAddRank),
    /// `CMSG_GUILD_DEL_RANK` (`0x0233`), owned by SPEC-046.
    GuildDelRank(CmsgGuildDelRank),
    /// `CMSG_GUILD_SET_PUBLIC_NOTE` (`0x0234`), owned by SPEC-046.
    GuildSetPublicNote(CmsgGuildSetPublicNote),
    /// `CMSG_GUILD_SET_OFFICER_NOTE` (`0x0235`), owned by SPEC-046.
    GuildSetOfficerNote(CmsgGuildSetOfficerNote),
    /// `CMSG_GUILD_INFO_TEXT` (`0x02FC`), owned by SPEC-046.
    GuildInfoText(CmsgGuildInfoText),
    /// C→S `MSG_GUILD_PERMISSIONS` (`0x03FD`), owned by SPEC-046.
    GuildPermissionsClient(CmsgGuildPermissions),
    /// C→S `MSG_GUILD_EVENT_LOG_QUERY` (`0x03FF`), owned by SPEC-046.
    GuildEventLogQueryClient(CmsgGuildEventLogQuery),
    /// `CMSG_GUILD_BANKER_ACTIVATE` (`0x03E6`), owned by SPEC-047.
    GuildBankerActivate(CmsgGuildBankerActivate),
    /// `CMSG_GUILD_BANK_QUERY_TAB` (`0x03E7`), owned by SPEC-047.
    GuildBankQueryTab(CmsgGuildBankQueryTab),
    /// `CMSG_GUILD_BANK_SWAP_ITEMS` (`0x03E9`), owned by SPEC-047.
    GuildBankSwapItems(CmsgGuildBankSwapItems),
    /// `CMSG_GUILD_BANK_BUY_TAB` (`0x03EA`), owned by SPEC-047.
    GuildBankBuyTab(CmsgGuildBankBuyTab),
    /// `CMSG_GUILD_BANK_UPDATE_TAB` (`0x03EB`), owned by SPEC-047.
    GuildBankUpdateTab(CmsgGuildBankUpdateTab),
    /// `CMSG_GUILD_BANK_DEPOSIT_MONEY` (`0x03EC`), owned by SPEC-047.
    GuildBankDepositMoney(CmsgGuildBankDepositMoney),
    /// `CMSG_GUILD_BANK_WITHDRAW_MONEY` (`0x03ED`), owned by SPEC-047.
    GuildBankWithdrawMoney(CmsgGuildBankWithdrawMoney),
    /// C→S `MSG_GUILD_BANK_LOG_QUERY` (`0x03EE`), owned by SPEC-047.
    GuildBankLogQueryClient(CmsgGuildBankLogQuery),
    /// C→S `MSG_GUILD_BANK_MONEY_WITHDRAWN` (`0x03FE`), owned by SPEC-047.
    GuildBankMoneyWithdrawnClient(CmsgGuildBankMoneyWithdrawn),
    /// C→S `MSG_QUERY_GUILD_BANK_TEXT` (`0x040A`), owned by SPEC-047.
    GuildBankTextQueryClient(CmsgGuildBankTextQuery),
    /// `CMSG_SET_GUILD_BANK_TEXT` (`0x040B`), owned by SPEC-047.
    SetGuildBankText(CmsgSetGuildBankText),
    /// `CMSG_PETITION_SHOWLIST` (`0x01BB`), owned by SPEC-048.
    PetitionShowlist(CmsgPetitionShowlist),
    /// `CMSG_PETITION_BUY` (`0x01BD`), owned by SPEC-048.
    PetitionBuy(CmsgPetitionBuy),
    /// `CMSG_PETITION_SHOW_SIGNATURES` (`0x01BE`), owned by SPEC-048.
    PetitionShowSignatures(CmsgPetitionShowSignatures),
    /// `CMSG_PETITION_SIGN` (`0x01C0`), owned by SPEC-048.
    PetitionSign(CmsgPetitionSign),
    /// C→S `MSG_PETITION_DECLINE` (`0x01C2`), owned by SPEC-048.
    PetitionDeclineClient(MsgPetitionDecline),
    /// `CMSG_OFFER_PETITION` (`0x01C3`), owned by SPEC-048.
    OfferPetition(CmsgOfferPetition),
    /// `CMSG_TURN_IN_PETITION` (`0x01C4`), owned by SPEC-048.
    TurnInPetition(CmsgTurnInPetition),
    /// `CMSG_PETITION_QUERY` (`0x01C6`), owned by SPEC-048.
    PetitionQuery(CmsgPetitionQuery),
    /// C→S `MSG_TABARDVENDOR_ACTIVATE` (`0x01F2`), owned by SPEC-048.
    TabardVendorActivateClient(MsgTabardVendorActivate),
    /// C→S `MSG_PETITION_RENAME` (`0x02C1`), owned by SPEC-048.
    PetitionRenameClient(MsgPetitionRename),
    /// `CMSG_PET_NAME_QUERY` (`0x0052`), owned by SPEC-049.
    PetNameQuery(CmsgPetNameQuery),
    /// `CMSG_PET_SET_ACTION` (`0x0174`), owned by SPEC-049.
    PetSetAction(CmsgPetSetAction),
    /// `CMSG_PET_ACTION` (`0x0175`), owned by SPEC-049.
    PetAction(CmsgPetAction),
    /// `CMSG_PET_ABANDON` (`0x0176`), owned by SPEC-049.
    PetAbandon(CmsgPetAbandon),
    /// `CMSG_PET_RENAME` (`0x0177`), owned by SPEC-049.
    PetRename(CmsgPetRename),
    /// `CMSG_PET_CANCEL_AURA` (`0x026B`), owned by SPEC-049.
    PetCancelAura(CmsgPetCancelAura),
    /// C→S `MSG_LIST_STABLED_PETS` (`0x026F`), owned by SPEC-049.
    ListStabledPetsClient(CmsgListStabledPets),
    /// `CMSG_STABLE_PET` (`0x0270`), owned by SPEC-049.
    StablePet(CmsgStablePet),
    /// `CMSG_UNSTABLE_PET` (`0x0271`), owned by SPEC-049.
    UnstablePet(CmsgUnstablePet),
    /// `CMSG_BUY_STABLE_SLOT` (`0x0272`), owned by SPEC-049.
    BuyStableSlot(CmsgBuyStableSlot),
    /// `CMSG_STABLE_SWAP_PET` (`0x0275`), owned by SPEC-049.
    StableSwapPet(CmsgStableSwapPet),
    /// `CMSG_REQUEST_PET_INFO` (`0x0279`), owned by SPEC-049.
    RequestPetInfo(CmsgRequestPetInfo),
    /// `CMSG_PET_STOP_ATTACK` (`0x02EA`), owned by SPEC-049.
    PetStopAttack(CmsgPetStopAttack),
    /// `CMSG_PET_SPELL_AUTOCAST` (`0x02F3`), owned by SPEC-049.
    PetSpellAutocast(CmsgPetSpellAutocast),
    /// `CMSG_PET_LEARN_TALENT` (`0x047A`), owned by SPEC-049.
    PetLearnTalent(CmsgPetLearnTalent),
    /// `CMSG_DISMISS_CRITTER` (`0x048D`), owned by SPEC-049.
    DismissCritter(CmsgDismissCritter),
    /// `CMSG_SET_FACTION_ATWAR` (`0x0125`), owned by SPEC-050.
    SetFactionAtwar(CmsgSetFactionAtwar),
    /// `CMSG_SET_FACTION_INACTIVE` (`0x0317`), owned by SPEC-050.
    SetFactionInactive(CmsgSetFactionInactive),
    /// `CMSG_SET_WATCHED_FACTION` (`0x0318`), owned by SPEC-050.
    SetWatchedFaction(CmsgSetWatchedFaction),
    /// `CMSG_DECLINE_CHANNEL_INVITE` (`0x0410`), owned by SPEC-045.
    DeclineChannelInvite(CmsgDeclineChannelInvite),
    /// C→S `MSG_SET_RAID_DIFFICULTY` (`0x04EB`), owned by SPEC-042.
    SetRaidDifficultyClient(CmsgSetRaidDifficulty),
    /// `CMSG_WHO` (`0x0062`), owned by SPEC-043.
    Who(CmsgWho),
    /// `CMSG_WHOIS` (`0x0064`), owned by SPEC-043.
    Whois(CmsgWhois),
    /// `CMSG_CONTACT_LIST` (`0x0066`), owned by SPEC-043.
    ContactList(CmsgContactList),
    /// `CMSG_ADD_FRIEND` (`0x0069`), owned by SPEC-043.
    AddFriend(CmsgAddFriend),
    /// `CMSG_DEL_FRIEND` (`0x006A`), owned by SPEC-043.
    DeleteFriend(CmsgDelFriend),
    /// `CMSG_SET_CONTACT_NOTES` (`0x006B`), owned by SPEC-043.
    SetContactNotes(CmsgSetContactNotes),
    /// `CMSG_ADD_IGNORE` (`0x006C`), owned by SPEC-043.
    AddIgnore(CmsgAddIgnore),
    /// `CMSG_DEL_IGNORE` (`0x006D`), owned by SPEC-043.
    DeleteIgnore(CmsgDelIgnore),
    /// `CMSG_STANDSTATECHANGE` (`0x0101`), owned by SPEC-043.
    StandStateChange(CmsgStandStateChange),
    /// `CMSG_PLAYED_TIME` (`0x01CC`), owned by SPEC-043.
    PlayedTime(CmsgPlayedTime),
    /// `CMSG_SET_TITLE` (`0x0374`), owned by SPEC-043.
    SetTitle(CmsgSetTitle),
    /// `CMSG_SET_PLAYER_DECLINED_NAMES` (`0x0419`), owned by SPEC-043.
    SetPlayerDeclinedNames(CmsgSetPlayerDeclinedNames),
    /// `CMSG_GOSSIP_HELLO` (`0x017B`), owned by SPEC-041.
    GossipHello(CmsgGossipHello),
    /// `CMSG_GOSSIP_SELECT_OPTION` (`0x017C`), owned by SPEC-041.
    GossipSelectOption(CmsgGossipSelectOption),
    /// `CMSG_QUEST_QUERY` (`0x005C`), owned by SPEC-040.
    QuestQuery(CmsgQuestQuery),
    /// `CMSG_QUESTGIVER_STATUS_QUERY` (`0x0182`), owned by SPEC-040.
    QuestgiverStatusQuery(CmsgQuestgiverStatusQuery),
    /// `CMSG_QUESTGIVER_HELLO` (`0x0184`), owned by SPEC-040.
    QuestgiverHello(CmsgQuestgiverHello),
    /// `CMSG_QUESTGIVER_QUERY_QUEST` (`0x0186`), owned by SPEC-040.
    QuestgiverQueryQuest(CmsgQuestgiverQueryQuest),
    /// `CMSG_QUESTGIVER_ACCEPT_QUEST` (`0x0189`), owned by SPEC-040.
    QuestgiverAcceptQuest(CmsgQuestgiverAcceptQuest),
    /// `CMSG_QUESTGIVER_COMPLETE_QUEST` (`0x018A`), owned by SPEC-040.
    QuestgiverCompleteQuest(CmsgQuestgiverCompleteQuest),
    /// `CMSG_QUESTGIVER_REQUEST_REWARD` (`0x018C`), owned by SPEC-040.
    QuestgiverRequestReward(CmsgQuestgiverRequestReward),
    /// `CMSG_QUESTGIVER_CHOOSE_REWARD` (`0x018E`), owned by SPEC-040.
    QuestgiverChooseReward(CmsgQuestgiverChooseReward),
    /// `CMSG_QUEST_CONFIRM_ACCEPT` (`0x019B`), owned by SPEC-040.
    QuestConfirmAccept(CmsgQuestConfirmAccept),
    /// `CMSG_PUSHQUESTTOPARTY` (`0x019D`), owned by SPEC-040.
    PushQuestToParty(CmsgPushQuestToParty),
    /// `CMSG_QUEST_POI_QUERY` (`0x01E3`), owned by SPEC-040.
    QuestPoiQuery(CmsgQuestPoiQuery),
    /// C→S `MSG_QUEST_PUSH_RESULT` (`0x0276`), owned by SPEC-040.
    QuestPushResultClient(CmsgQuestPushResult),
    /// `CMSG_QUESTGIVER_STATUS_MULTIPLE_QUERY` (`0x0417`), owned by SPEC-040.
    QuestgiverStatusMultipleQuery(CmsgQuestgiverStatusMultipleQuery),
    /// `CMSG_QUERY_QUESTS_COMPLETED` (`0x0500`), owned by SPEC-040.
    QueryQuestsCompleted(CmsgQueryQuestsCompleted),
    /// `CMSG_BATTLEFIELD_LIST` (`0x023C`), owned by SPEC-051.
    BattlefieldList(CmsgBattlefieldList),
    /// `CMSG_TOGGLE_PVP` (`0x0253`), owned by SPEC-051.
    TogglePvp(CmsgTogglePvp),
    /// `CMSG_BATTLEFIELD_STATUS` (`0x02D3`), owned by SPEC-051.
    BattlefieldStatus(CmsgBattlefieldStatus),
    /// `CMSG_BATTLEFIELD_PORT` (`0x02D5`), owned by SPEC-051.
    BattlefieldPort(CmsgBattlefieldPort),
    /// C→S `MSG_INSPECT_HONOR_STATS` (`0x02D6`), owned by SPEC-051.
    InspectHonorStatsClient(CmsgInspectHonorStats),
    /// C→S `MSG_BATTLEGROUND_PLAYER_POSITIONS` (`0x02E9`), owned by SPEC-051.
    BattlegroundPlayerPositionsClient(CmsgBattlegroundPlayerPositions),
    /// C→S `MSG_PVP_LOG_DATA` (`0x02E0`), owned by SPEC-051.
    PvpLogDataClient(CmsgPvpLogData),
    /// `CMSG_LEAVE_BATTLEFIELD` (`0x02E1`), owned by SPEC-051.
    LeaveBattlefield(CmsgLeaveBattlefield),
    /// `CMSG_AREA_SPIRIT_HEALER_QUEUE` (`0x02E3`), owned by SPEC-051.
    AreaSpiritHealerQueue(CmsgAreaSpiritHealerQueue),
    /// `CMSG_BATTLEMASTER_HELLO` (`0x02D7`), owned by SPEC-051.
    BattlemasterHello(CmsgBattlemasterHello),
    /// `CMSG_BATTLEMASTER_JOIN` (`0x02EE`), owned by SPEC-051.
    BattlemasterJoin(CmsgBattlemasterJoin),
    /// `CMSG_BATTLEMASTER_JOIN_ARENA` (`0x0358`), owned by SPEC-051.
    BattlemasterJoinArena(CmsgBattlemasterJoinArena),
    /// `CMSG_REPORT_PVP_AFK` (`0x03E4`), owned by SPEC-051.
    ReportPvpAfk(CmsgReportPvpAfk),
    /// `CMSG_BATTLEFIELD_MGR_ENTRY_INVITE_RESPONSE` (`0x04DF`), owned by SPEC-051.
    BattlefieldMgrEntryInviteResponse(CmsgBattlefieldMgrEntryInviteResponse),
    /// `CMSG_BATTLEFIELD_MGR_QUEUE_INVITE_RESPONSE` (`0x04E2`), owned by SPEC-051.
    BattlefieldMgrQueueInviteResponse(CmsgBattlefieldMgrQueueInviteResponse),
    /// `CMSG_BATTLEFIELD_MGR_QUEUE_REQUEST` (`0x04E3`), owned by SPEC-051.
    BattlefieldMgrQueueRequest(CmsgBattlefieldMgrQueueRequest),
    /// `CMSG_BATTLEFIELD_MGR_EXIT_REQUEST` (`0x04E7`), owned by SPEC-051.
    BattlefieldMgrExitRequest(CmsgBattlefieldMgrExitRequest),
    /// `CMSG_ARENA_TEAM_QUERY` (`0x034B`), owned by SPEC-052.
    ArenaTeamQuery(CmsgArenaTeamQuery),
    /// `CMSG_ARENA_TEAM_ROSTER` (`0x034D`), owned by SPEC-052.
    ArenaTeamRoster(CmsgArenaTeamRoster),
    /// `CMSG_ARENA_TEAM_INVITE` (`0x034F`), owned by SPEC-052.
    ArenaTeamInvite(CmsgArenaTeamInvite),
    /// `CMSG_ARENA_TEAM_ACCEPT` (`0x0351`), owned by SPEC-052.
    ArenaTeamAccept(CmsgArenaTeamAccept),
    /// `CMSG_ARENA_TEAM_DECLINE` (`0x0352`), owned by SPEC-052.
    ArenaTeamDecline(CmsgArenaTeamDecline),
    /// `CMSG_ARENA_TEAM_LEAVE` (`0x0353`), owned by SPEC-052.
    ArenaTeamLeave(CmsgArenaTeamLeave),
    /// `CMSG_ARENA_TEAM_REMOVE` (`0x0354`), owned by SPEC-052.
    ArenaTeamRemove(CmsgArenaTeamRemove),
    /// `CMSG_ARENA_TEAM_DISBAND` (`0x0355`), owned by SPEC-052.
    ArenaTeamDisband(CmsgArenaTeamDisband),
    /// `CMSG_ARENA_TEAM_LEADER` (`0x0356`), owned by SPEC-052.
    ArenaTeamLeader(CmsgArenaTeamLeader),
    /// C→S `MSG_INSPECT_ARENA_TEAMS` (`0x0377`), owned by SPEC-052.
    InspectArenaTeamsClient(CmsgInspectArenaTeamsClient),
    /// `CMSG_COMMENTATOR_ENABLE` (`0x03B5`), owned by SPEC-052.
    CommentatorEnable(CmsgCommentatorEnable),
    /// `CMSG_COMMENTATOR_GET_MAP_INFO` (`0x03B7`), owned by SPEC-052.
    CommentatorGetMapInfo(CmsgCommentatorGetMapInfo),
    /// `CMSG_COMMENTATOR_GET_PLAYER_INFO` (`0x03B9`), owned by SPEC-052.
    CommentatorGetPlayerInfo(CmsgCommentatorGetPlayerInfo),
    /// `CMSG_COMMENTATOR_ENTER_INSTANCE` (`0x03BC`), owned by SPEC-052.
    CommentatorEnterInstance(CmsgCommentatorEnterInstance),
    /// `CMSG_COMMENTATOR_EXIT_INSTANCE` (`0x03BD`), owned by SPEC-052.
    CommentatorExitInstance(CmsgCommentatorExitInstance),
    /// `CMSG_COMMENTATOR_INSTANCE_COMMAND` (`0x03BE`), owned by SPEC-052.
    CommentatorInstanceCommand(CmsgCommentatorInstanceCommand),
    /// `CMSG_COMMENTATOR_SKIRMISH_QUEUE_COMMAND` (`0x051B`), owned by SPEC-052.
    CommentatorSkirmishQueueCommand(CmsgCommentatorSkirmishQueueCommand),
    /// `CMSG_LFG_GET_STATUS` (`0x0296`), owned by SPEC-053.
    LfgGetStatus(CmsgLfgGetStatus),
    /// `CMSG_LFG_JOIN` (`0x035C`), owned by SPEC-053.
    LfgJoin(CmsgLfgJoin),
    /// `CMSG_LFG_LEAVE` (`0x035D`), owned by SPEC-053.
    LfgLeave(CmsgLfgLeave),
    /// `CMSG_SEARCH_LFG_JOIN` (`0x035E`), owned by SPEC-053.
    SearchLfgJoin(CmsgSearchLfgJoin),
    /// `CMSG_SEARCH_LFG_LEAVE` (`0x035F`), owned by SPEC-053.
    SearchLfgLeave(CmsgSearchLfgLeave),
    /// `CMSG_LFG_PROPOSAL_RESULT` (`0x0362`), owned by SPEC-053.
    LfgProposalResult(CmsgLfgProposalResult),
    /// `CMSG_SET_LFG_COMMENT` (`0x0366`), owned by SPEC-053.
    SetLfgComment(CmsgSetLfgComment),
    /// `CMSG_LFG_SET_ROLES` (`0x036A`), owned by SPEC-053.
    LfgSetRoles(CmsgLfgSetRoles),
    /// `CMSG_LFG_SET_BOOT_VOTE` (`0x036C`), owned by SPEC-053.
    LfgSetBootVote(CmsgLfgSetBootVote),
    /// `CMSG_LFD_PLAYER_LOCK_INFO_REQUEST` (`0x036E`), owned by SPEC-053.
    LfdPlayerLockInfoRequest(CmsgLfdPlayerLockInfoRequest),
    /// `CMSG_BUG` (`0x01CA`), owned by SPEC-059.
    Bug(CmsgBug),
    /// `CMSG_GMTICKET_CREATE` (`0x0205`), compressed body owned by SPEC-059.
    GmTicketCreate(CmsgGmTicketCreate),
    /// `CMSG_GMTICKET_UPDATETEXT` (`0x0207`), owned by SPEC-059.
    GmTicketUpdateText(CmsgGmTicketUpdateText),
    /// `CMSG_GMTICKET_GETTICKET` (`0x0211`), owned by SPEC-059.
    GmTicketGetTicket(CmsgGmTicketGetTicket),
    /// `CMSG_GMTICKET_DELETETICKET` (`0x0217`), owned by SPEC-059.
    GmTicketDeleteTicket(CmsgGmTicketDeleteTicket),
    /// `CMSG_GMTICKET_SYSTEMSTATUS` (`0x021A`), owned by SPEC-059.
    GmTicketSystemStatus(CmsgGmTicketSystemStatus),
    /// `CMSG_GMSURVEY_SUBMIT` (`0x032A`), owned by SPEC-059.
    GmSurveySubmit(CmsgGmSurveySubmit),
    /// `CMSG_COMPLAIN` (`0x03C7`), owned by SPEC-059.
    Complain(CmsgComplain),
    /// `CMSG_CALENDAR_GET_CALENDAR` (`0x0429`), owned by SPEC-055.
    CalendarGetCalendar(CmsgCalendarGetCalendar),
    /// `CMSG_CALENDAR_GET_EVENT` (`0x042A`), owned by SPEC-055.
    CalendarGetEvent(CmsgCalendarGetEvent),
    /// `CMSG_CALENDAR_GUILD_FILTER` (`0x042B`), owned by SPEC-055.
    CalendarGuildFilter(CmsgCalendarGuildFilter),
    /// `CMSG_CALENDAR_ARENA_TEAM` (`0x042C`), owned by SPEC-055.
    CalendarArenaTeam(CmsgCalendarArenaTeam),
    /// `CMSG_CALENDAR_ADD_EVENT` (`0x042D`), owned by SPEC-055.
    CalendarAddEvent(CmsgCalendarAddEvent),
    /// `CMSG_CALENDAR_UPDATE_EVENT` (`0x042E`), owned by SPEC-055.
    CalendarUpdateEvent(CmsgCalendarUpdateEvent),
    /// `CMSG_CALENDAR_REMOVE_EVENT` (`0x042F`), owned by SPEC-055.
    CalendarRemoveEvent(CmsgCalendarRemoveEvent),
    /// `CMSG_CALENDAR_COPY_EVENT` (`0x0430`), owned by SPEC-055.
    CalendarCopyEvent(CmsgCalendarCopyEvent),
    /// `CMSG_CALENDAR_EVENT_INVITE` (`0x0431`), owned by SPEC-055.
    CalendarEventInvite(CmsgCalendarEventInvite),
    /// `CMSG_CALENDAR_EVENT_RSVP` (`0x0432`), owned by SPEC-055.
    CalendarEventRsvp(CmsgCalendarEventRsvp),
    /// `CMSG_CALENDAR_EVENT_REMOVE_INVITE` (`0x0433`), owned by SPEC-055.
    CalendarEventRemoveInvite(CmsgCalendarEventRemoveInvite),
    /// `CMSG_CALENDAR_EVENT_STATUS` (`0x0434`), owned by SPEC-055.
    CalendarEventStatus(CmsgCalendarEventStatus),
    /// `CMSG_CALENDAR_EVENT_MODERATOR_STATUS` (`0x0435`), owned by SPEC-055.
    CalendarEventModeratorStatus(CmsgCalendarEventModeratorStatus),
    /// `CMSG_CALENDAR_GET_NUM_PENDING` (`0x0447`), owned by SPEC-055.
    CalendarGetNumPending(CmsgCalendarGetNumPending),
    /// `CMSG_CALENDAR_EVENT_SIGNUP` (`0x04BA`), owned by SPEC-055.
    CalendarEventSignup(CmsgCalendarEventSignup),
    /// `CMSG_CALENDAR_COMPLAIN` (`0x0446`), owned by SPEC-059.
    CalendarComplain(CmsgCalendarComplain),
    /// `CMSG_GMRESPONSE_RESOLVE` (`0x04F0`), owned by SPEC-059.
    GmResponseResolve(CmsgGmResponseResolve),
    /// `CMSG_GM_REPORT_LAG` (`0x0502`), owned by SPEC-059.
    GmReportLag(CmsgGmReportLag),
    /// `CMSG_GRANT_LEVEL` (`0x040D`), owned by SPEC-060.
    GrantLevel(CmsgGrantLevel),
    /// `CMSG_ACCEPT_LEVEL_GRANT` (`0x0420`), owned by SPEC-060.
    AcceptLevelGrant(CmsgAcceptLevelGrant),
    /// `CMSG_MINIGAME_MOVE` (`0x02F8`), owned by SPEC-061.
    MinigameMove(CmsgMinigameMove),
    /// `CMSG_PLAY_DANCE` (`0x044B`), owned by SPEC-061.
    PlayDance(CmsgPlayDance),
    /// `CMSG_STOP_DANCE` (`0x044E`), owned by SPEC-061.
    StopDance(CmsgStopDance),
    /// `CMSG_SYNC_DANCE` (`0x0450`), owned by SPEC-061.
    SyncDance(CmsgSyncDance),
    /// `CMSG_DANCE_QUERY` (`0x0451`), owned by SPEC-061.
    DanceQuery(CmsgDanceQuery),
    /// `CMSG_SET_ALLOW_LOW_LEVEL_RAID1` (`0x0508`), owned by SPEC-065.
    SetAllowLowLevelRaid1(CmsgSetAllowLowLevelRaid1),
    /// `CMSG_SET_ALLOW_LOW_LEVEL_RAID2` (`0x0509`), owned by SPEC-065.
    SetAllowLowLevelRaid2(CmsgSetAllowLowLevelRaid2),
    /// `CMSG_REDIRECTION_FAILED` (`0x050E`), owned by SPEC-066.
    RedirectionFailed(CmsgRedirectionFailed),
    /// `CMSG_SUSPEND_COMMS_ACK` (`0x0510`), owned by SPEC-066.
    SuspendCommsAck(CmsgSuspendCommsAck),
    /// `CMSG_REDIRECTION_AUTH_PROOF` (`0x0512`), owned by SPEC-066.
    RedirectionAuthProof(CmsgRedirectionAuthProof),
    /// `CMSG_WORLD_TELEPORT` (`0x0008`), owned by SPEC-022.
    WorldTeleport(CmsgWorldTeleport),
    /// `CMSG_TELEPORT_TO_UNIT` (`0x0009`), owned by SPEC-022.
    TeleportToUnit(CmsgTeleportToUnit),
    /// `MSG_MOVE_TELEPORT_CHEAT` (`0x00C6`), owned by SPEC-022.
    MoveTeleportCheat(CmsgMoveTeleportCheat),
    /// C→S `MSG_MOVE_TELEPORT_ACK` (`0x00C7`), owned by SPEC-022.
    MoveTeleportAck(CmsgMoveTeleportAck),
    /// `CMSG_MOVE_WORLDPORT_ACK` (`0x00DC`), owned by SPEC-022.
    MoveWorldportAck(CmsgMoveWorldportAck),
    /// `CMSG_BINDER_ACTIVATE` (`0x01B5`), owned by SPEC-022.
    BinderActivate(CmsgBinderActivate),
    /// `CMSG_LFG_TELEPORT` (`0x0370`), owned by SPEC-022.
    LfgTeleport(CmsgLfgTeleport),
    /// `MSG_MOVE_START_FORWARD` C→S (`0x00B5`), owned by SPEC-019.
    MoveStartForward(MsgMoveStartForward),
    /// `MSG_MOVE_STOP` C→S (`0x00B7`), owned by SPEC-019.
    MoveStop(MsgMoveStop),
    /// `MSG_MOVE_START_STRAFE_LEFT` C→S (`0x00B8`), owned by SPEC-019.
    MoveStartStrafeLeft(MsgMoveStartStrafeLeft),
    /// `MSG_MOVE_START_STRAFE_RIGHT` C→S (`0x00B9`), owned by SPEC-019.
    MoveStartStrafeRight(MsgMoveStartStrafeRight),
    /// `MSG_MOVE_STOP_STRAFE` C→S (`0x00BA`), owned by SPEC-019.
    MoveStopStrafe(MsgMoveStopStrafe),
    /// `MSG_MOVE_JUMP` C→S (`0x00BB`), owned by SPEC-019.
    MoveJump(MsgMoveJump),
    /// `MSG_MOVE_START_TURN_LEFT` C→S (`0x00BC`), owned by SPEC-019.
    MoveStartTurnLeft(MsgMoveStartTurnLeft),
    /// `MSG_MOVE_START_TURN_RIGHT` C→S (`0x00BD`), owned by SPEC-019.
    MoveStartTurnRight(MsgMoveStartTurnRight),
    /// `MSG_MOVE_STOP_TURN` C→S (`0x00BE`), owned by SPEC-019.
    MoveStopTurn(MsgMoveStopTurn),
    /// `MSG_MOVE_START_PITCH_UP` C→S (`0x00BF`), owned by SPEC-019.
    MoveStartPitchUp(MsgMoveStartPitchUp),
    /// `MSG_MOVE_START_PITCH_DOWN` C→S (`0x00C0`), owned by SPEC-019.
    MoveStartPitchDown(MsgMoveStartPitchDown),
    /// `MSG_MOVE_STOP_PITCH` C→S (`0x00C1`), owned by SPEC-019.
    MoveStopPitch(MsgMoveStopPitch),
    /// `MSG_MOVE_SET_RUN_MODE` C→S (`0x00C2`), owned by SPEC-019.
    MoveSetRunMode(MsgMoveSetRunMode),
    /// `MSG_MOVE_SET_WALK_MODE` C→S (`0x00C3`), owned by SPEC-019.
    MoveSetWalkMode(MsgMoveSetWalkMode),
    /// `MSG_MOVE_FALL_LAND` C→S (`0x00C9`), owned by SPEC-019.
    MoveFallLand(MsgMoveFallLand),
    /// `MSG_MOVE_START_SWIM` C→S (`0x00CA`), owned by SPEC-019.
    MoveStartSwim(MsgMoveStartSwim),
    /// `MSG_MOVE_STOP_SWIM` C→S (`0x00CB`), owned by SPEC-019.
    MoveStopSwim(MsgMoveStopSwim),
    /// `MSG_MOVE_SET_FACING` C→S (`0x00DA`), owned by SPEC-019.
    MoveSetFacing(MsgMoveSetFacing),
    /// `MSG_MOVE_SET_PITCH` C→S (`0x00DB`), owned by SPEC-019.
    MoveSetPitch(MsgMoveSetPitch),
    /// `MSG_MOVE_HEARTBEAT` C→S (`0x00EE`), owned by SPEC-019.
    MoveHeartbeat(MsgMoveHeartbeat),
    /// `MSG_MOVE_START_ASCEND` C→S (`0x0359`), owned by SPEC-019.
    MoveStartAscend(MsgMoveStartAscend),
    /// `MSG_MOVE_STOP_ASCEND` C→S (`0x035A`), owned by SPEC-019.
    MoveStopAscend(MsgMoveStopAscend),
    /// `MSG_MOVE_START_DESCEND` C→S (`0x03A7`), owned by SPEC-019.
    MoveStartDescend(MsgMoveStartDescend),
}

impl ClientWorldMessage {
    /// Returns the exact client opcode represented by this message.
    #[expect(
        clippy::too_many_lines,
        reason = "one exhaustive owner-opcode match keeps direction mappings explicit"
    )]
    pub fn opcode(&self) -> ClientOpcode {
        match self {
            Self::PlayerLogout(_) => ClientOpcode::new(CmsgPlayerLogout::OPCODE),
            Self::LogoutRequest(_) => ClientOpcode::new(CmsgLogoutRequest::OPCODE),
            Self::LogoutCancel(_) => ClientOpcode::new(CmsgLogoutCancel::OPCODE),
            Self::Ping(_) => ClientOpcode::new(CmsgPing::OPCODE),
            Self::TimeSyncResponse(_) => ClientOpcode::new(CmsgTimeSyncResponse::OPCODE),
            Self::KeepAlive(_) => ClientOpcode::new(CmsgKeepAlive::OPCODE),
            Self::CompleteMovie(_) => ClientOpcode::new(CmsgCompleteMovie::OPCODE),
            Self::MovementEvent(message) => ClientOpcode::new(message.kind().opcode()),
            Self::CharmPortCheat(_) => ClientOpcode::new(CmsgMoveCharmPortCheat::OPCODE),
            Self::MoveSetRawPosition(_) => ClientOpcode::new(CmsgMoveSetRawPosition::OPCODE),
            Self::CounterAck(message) => ClientOpcode::new(message.kind().opcode()),
            Self::ScalarAck(message) => ClientOpcode::new(message.kind().opcode()),
            Self::ForcePitchRateChangeAck(_) => {
                ClientOpcode::new(CmsgForcePitchRateChangeAck::OPCODE)
            }
            Self::MoveTimeSkipped(_) => ClientOpcode::new(CmsgMoveTimeSkipped::OPCODE),
            Self::MoveSplineDone(_) => ClientOpcode::new(CmsgMoveSplineDone::OPCODE),
            Self::MountSpecialAnimation(_) => ClientOpcode::new(CmsgMountspecialAnim::OPCODE),
            Self::TaxiNodeStatusQuery(_) => ClientOpcode::new(CmsgTaxinodeStatusQuery::OPCODE),
            Self::TaxiAvailableNodesQuery(_) => {
                ClientOpcode::new(CmsgTaxiqueryavailablenodes::OPCODE)
            }
            Self::ActivateTaxi(_) => ClientOpcode::new(TaxiActivation::OPCODE),
            Self::ActivateTaxiExpress(_) => ClientOpcode::new(CmsgActivatetaxiexpress::OPCODE),
            Self::CancelMountAura(_) => ClientOpcode::new(CmsgCancelMountAura::OPCODE),
            Self::SetTaxiBenchmarkMode(_) => ClientOpcode::new(CmsgSetTaxiBenchmarkMode::OPCODE),
            Self::EnableTaxi(_) => ClientOpcode::new(CmsgEnabletaxi::OPCODE),
            Self::DismissControlledVehicle(_) => {
                ClientOpcode::new(CmsgDismissControlledVehicle::OPCODE)
            }
            Self::RequestVehicleExit(_) => ClientOpcode::new(CmsgRequestVehicleExit::OPCODE),
            Self::RequestVehiclePrevSeat(_) => {
                ClientOpcode::new(CmsgRequestVehiclePrevSeat::OPCODE)
            }
            Self::RequestVehicleNextSeat(_) => {
                ClientOpcode::new(CmsgRequestVehicleNextSeat::OPCODE)
            }
            Self::RequestVehicleSwitchSeat(_) => {
                ClientOpcode::new(CmsgRequestVehicleSwitchSeat::OPCODE)
            }
            Self::ChangeSeatsOnControlledVehicle(_) => {
                ClientOpcode::new(CmsgChangeSeatsOnControlledVehicle::OPCODE)
            }
            Self::PlayerVehicleEnter(_) => ClientOpcode::new(CmsgPlayerVehicleEnter::OPCODE),
            Self::ControllerEjectPassenger(_) => {
                ClientOpcode::new(CmsgControllerEjectPassenger::OPCODE)
            }
            Self::AttackSwing(_) => ClientOpcode::new(CmsgAttackSwing::OPCODE),
            Self::AttackStop(_) => ClientOpcode::new(CmsgAttackStop::OPCODE),
            Self::DuelAccepted(_) => ClientOpcode::new(CmsgDuelAccepted::OPCODE),
            Self::DuelCancelled(_) => ClientOpcode::new(CmsgDuelCancelled::OPCODE),
            Self::QuestlogRemoveQuest(_) => ClientOpcode::new(CmsgQuestlogRemoveQuest::OPCODE),
            Self::AuctionRemoveItem(_) => ClientOpcode::new(CmsgAuctionRemoveItem::OPCODE),
            Self::SetActiveMover(_) => ClientOpcode::new(CmsgSetActiveMover::OPCODE),
            Self::RemoveGlyph(_) => ClientOpcode::new(CmsgRemoveGlyph::OPCODE),
            Self::GameObjectUse(_) => ClientOpcode::new(CmsgGameObjectUse::OPCODE),
            Self::AreaTrigger(_) => ClientOpcode::new(CmsgAreaTrigger::OPCODE),
            Self::GameObjectReportUse(_) => ClientOpcode::new(CmsgGameObjectReportUse::OPCODE),
            Self::AuthSession(_) => ClientOpcode::new(CmsgAuthSession::OPCODE),
            Self::BotDetected2(_) => ClientOpcode::new(CmsgBotDetected2::OPCODE),
            Self::BotDetected(_) => ClientOpcode::new(CmsgBotDetected::OPCODE),
            Self::QueryInspectAchievements(_) => {
                ClientOpcode::new(CmsgQueryInspectAchievements::OPCODE)
            }
            Self::TutorialFlag(_) => ClientOpcode::new(CmsgTutorialFlag::OPCODE),
            Self::TutorialClear(_) => ClientOpcode::new(CmsgTutorialClear::OPCODE),
            Self::TutorialReset(_) => ClientOpcode::new(CmsgTutorialReset::OPCODE),
            Self::SetActionButton(_) => ClientOpcode::new(CmsgSetActionButton::OPCODE),
            Self::SetSelection(_) => ClientOpcode::new(CmsgSetSelection::OPCODE),
            Self::DeleteEquipmentSet(_) => ClientOpcode::new(CmsgDeleteEquipmentSet::OPCODE),
            Self::RepopRequest(_) => ClientOpcode::new(CmsgRepopRequest::OPCODE),
            Self::SetSheathed(_) => ClientOpcode::new(CmsgSetSheathed::OPCODE),
            Self::ZoneUpdate(_) => ClientOpcode::new(CmsgZoneUpdate::OPCODE),
            Self::RequestAccountData(_) => ClientOpcode::new(CmsgRequestAccountData::OPCODE),
            Self::UpdateAccountData(_) => ClientOpcode::new(CmsgUpdateAccountData::OPCODE),
            Self::SetActionbarToggles(_) => ClientOpcode::new(CmsgSetActionbarToggles::OPCODE),
            Self::ReadyForAccountDataTimes(_) => {
                ClientOpcode::new(CmsgReadyForAccountDataTimes::OPCODE)
            }
            Self::WardenData(_) => ClientOpcode::new(CmsgWardenData::OPCODE),
            Self::OpeningCinematic(_) => ClientOpcode::new(CmsgOpeningCinematic::OPCODE),
            Self::NextCinematicCamera(_) => ClientOpcode::new(CmsgNextCinematicCamera::OPCODE),
            Self::CompleteCinematic(_) => ClientOpcode::new(CmsgCompleteCinematic::OPCODE),
            Self::ChangePlayerDifficulty(_) => {
                ClientOpcode::new(CmsgChangePlayerDifficulty::OPCODE)
            }
            Self::SetDungeonDifficulty(_) => ClientOpcode::new(CmsgSetDungeonDifficulty::OPCODE),
            Self::GetMailList(_) => ClientOpcode::new(CmsgGetMailList::OPCODE),
            Self::MailMarkAsRead(_) => ClientOpcode::new(CmsgMailMarkAsRead::OPCODE),
            Self::MailTakeMoney(_) => ClientOpcode::new(CmsgMailTakeMoney::OPCODE),
            Self::MailTakeItem(_) => ClientOpcode::new(CmsgMailTakeItem::OPCODE),
            Self::MailDelete(_) => ClientOpcode::new(CmsgMailDelete::OPCODE),
            Self::MailCreateTextItem(_) => ClientOpcode::new(CmsgMailCreateTextItem::OPCODE),
            Self::SendMail(_) => ClientOpcode::new(CmsgSendMail::OPCODE),
            Self::QueryNextMailTime(_) => ClientOpcode::new(CmsgQueryNextMailTime::OPCODE),
            Self::MailReturnToSender(_) => ClientOpcode::new(CmsgMailReturnToSender::OPCODE),
            Self::CharCreate(_) => ClientOpcode::new(CmsgCharCreate::OPCODE),
            Self::CharEnum(_) => ClientOpcode::new(CmsgCharEnum::OPCODE),
            Self::CharDelete(_) => ClientOpcode::new(CmsgCharDelete::OPCODE),
            Self::PlayerLogin(_) => ClientOpcode::new(CmsgPlayerLogin::OPCODE),
            Self::CharRename(_) => ClientOpcode::new(CmsgCharRename::OPCODE),
            Self::AlterAppearance(_) => ClientOpcode::new(CmsgAlterAppearance::OPCODE),
            Self::RealmSplit(_) => ClientOpcode::new(CmsgRealmSplit::OPCODE),
            Self::CharCustomize(_) => ClientOpcode::new(CmsgCharCustomize::OPCODE),
            Self::CharFactionChange(_) => ClientOpcode::new(CmsgCharFactionChange::OPCODE),
            Self::CharRaceChange(_) => ClientOpcode::new(CmsgCharRaceChange::OPCODE),
            Self::AreaSpiritHealerQuery(_) => ClientOpcode::new(CmsgAreaSpiritHealerQuery::OPCODE),
            Self::CorpseMapPositionQuery(_) => {
                ClientOpcode::new(CmsgCorpseMapPositionQuery::OPCODE)
            }
            Self::CorpseQuery(_) => ClientOpcode::new(CmsgCorpseQuery::OPCODE),
            Self::CreatureQuery(_) => ClientOpcode::new(CmsgCreatureQuery::OPCODE),
            Self::GameobjectQuery(_) => ClientOpcode::new(CmsgGameobjectQuery::OPCODE),
            Self::ItemNameQuery(_) => ClientOpcode::new(CmsgItemNameQuery::OPCODE),
            Self::ItemQuerySingle(_) => ClientOpcode::new(CmsgItemQuerySingle::OPCODE),
            Self::ItemTextQuery(_) => ClientOpcode::new(CmsgItemTextQuery::OPCODE),
            Self::NameQuery(_) => ClientOpcode::new(CmsgNameQuery::OPCODE),
            Self::NpcTextQuery(_) => ClientOpcode::new(CmsgNpcTextQuery::OPCODE),
            Self::PageTextQuery(_) => ClientOpcode::new(CmsgPageTextQuery::OPCODE),
            Self::QueryTime(_) => ClientOpcode::new(CmsgQueryTime::OPCODE),
            Self::WorldStateUiTimerUpdate(_) => {
                ClientOpcode::new(CmsgWorldStateUiTimerUpdate::OPCODE)
            }
            Self::ResurrectResponse(_) => ClientOpcode::new(CmsgResurrectResponse::OPCODE),
            Self::ReclaimCorpse(_) => ClientOpcode::new(CmsgReclaimCorpse::OPCODE),
            Self::SpiritHealerActivate(_) => ClientOpcode::new(CmsgSpiritHealerActivate::OPCODE),
            Self::SelfRes(_) => ClientOpcode::new(CmsgSelfRes::OPCODE),
            Self::HearthAndResurrect(_) => ClientOpcode::new(CmsgHearthAndResurrect::OPCODE),
            Self::CastSpell(_) => ClientOpcode::new(CmsgCastSpell::OPCODE),
            Self::CancelCast(_) => ClientOpcode::new(CmsgCancelCast::OPCODE),
            Self::CancelChanneling(_) => ClientOpcode::new(CmsgCancelChanneling::OPCODE),
            Self::PetCastSpell(_) => ClientOpcode::new(CmsgPetCastSpell::OPCODE),
            Self::SpellClick(_) => ClientOpcode::new(CmsgSpellClick::OPCODE),
            Self::UpdateMissileTrajectory(_) => {
                ClientOpcode::new(CmsgUpdateMissileTrajectory::OPCODE)
            }
            Self::UpdateProjectilePosition(_) => {
                ClientOpcode::new(CmsgUpdateProjectilePosition::OPCODE)
            }
            Self::CancelAura(_) => ClientOpcode::new(CmsgCancelAura::OPCODE),
            Self::CancelAutoRepeatSpell(_) => ClientOpcode::new(CmsgCancelAutoRepeatSpell::OPCODE),
            Self::FarSight(_) => ClientOpcode::new(CmsgFarSight::OPCODE),
            Self::CancelGrowthAura(_) => ClientOpcode::new(CmsgCancelGrowthAura::OPCODE),
            Self::SummonResponse(_) => ClientOpcode::new(CmsgSummonResponse::OPCODE),
            Self::CancelTempEnchantment(_) => ClientOpcode::new(CmsgCancelTempEnchantment::OPCODE),
            Self::GetMirrorimageData(_) => ClientOpcode::new(CmsgGetMirrorimageData::OPCODE),
            Self::TotemDestroyed(_) => ClientOpcode::new(CmsgTotemDestroyed::OPCODE),
            Self::UnlearnSkill(_) => ClientOpcode::new(CmsgUnlearnSkill::OPCODE),
            Self::SkillBuyStep(_) => ClientOpcode::new(CmsgSkillBuyStep::OPCODE),
            Self::SkillBuyRank(_) => ClientOpcode::new(CmsgSkillBuyRank::OPCODE),
            Self::LearnTalent(_) => ClientOpcode::new(CmsgLearnTalent::OPCODE),
            Self::TalentWipeConfirm(_) => ClientOpcode::new(CmsgTalentWipeConfirmClient::OPCODE),
            Self::LearnPreviewTalents(_) => ClientOpcode::new(CmsgLearnPreviewTalents::OPCODE),
            Self::LearnPreviewTalentsPet(_) => {
                ClientOpcode::new(CmsgLearnPreviewTalentsPet::OPCODE)
            }
            Self::UseItem(_) => ClientOpcode::new(CmsgUseItem::OPCODE),
            Self::OpenItem(_) => ClientOpcode::new(u32::from(CmsgOpenItem::OPCODE)),
            Self::ReadItem(_) => ClientOpcode::new(u32::from(CmsgReadItem::OPCODE)),
            Self::AutoStoreGroundItem(_) => {
                ClientOpcode::new(u32::from(CmsgAutoStoreGroundItem::OPCODE))
            }
            Self::AutoEquipItem(_) => ClientOpcode::new(u32::from(CmsgAutoEquipItem::OPCODE)),
            Self::AutoStoreBagItem(_) => ClientOpcode::new(u32::from(CmsgAutoStoreBagItem::OPCODE)),
            Self::SwapItem(_) => ClientOpcode::new(u32::from(CmsgSwapItem::OPCODE)),
            Self::SwapInvItem(_) => ClientOpcode::new(u32::from(CmsgSwapInvItem::OPCODE)),
            Self::SplitItem(_) => ClientOpcode::new(u32::from(CmsgSplitItem::OPCODE)),
            Self::AutoEquipItemSlot(_) => {
                ClientOpcode::new(u32::from(CmsgAutoEquipItemSlot::OPCODE))
            }
            Self::DestroyItem(_) => ClientOpcode::new(u32::from(CmsgDestroyItem::OPCODE)),
            Self::Inspect(_) => ClientOpcode::new(u32::from(CmsgInspect::OPCODE)),
            Self::SetAmmo(_) => ClientOpcode::new(u32::from(CmsgSetAmmo::OPCODE)),
            Self::SocketGems(_) => ClientOpcode::new(u32::from(CmsgSocketGems::OPCODE)),
            Self::WrapItem(_) => ClientOpcode::new(u32::from(CmsgWrapItem::OPCODE)),
            Self::ToggleHelm(_) => ClientOpcode::new(u32::from(CmsgToggleHelm::OPCODE)),
            Self::ToggleCloak(_) => ClientOpcode::new(u32::from(CmsgToggleCloak::OPCODE)),
            Self::ItemRefundInfo(_) => ClientOpcode::new(u32::from(CmsgItemRefundInfo::OPCODE)),
            Self::ItemRefund(_) => ClientOpcode::new(u32::from(CmsgItemRefund::OPCODE)),
            Self::EquipmentSetSave(_) => ClientOpcode::new(u32::from(CmsgEquipmentSetSave::OPCODE)),
            Self::EquipmentSetUse(_) => ClientOpcode::new(u32::from(CmsgEquipmentSetUse::OPCODE)),
            Self::ListInventory(_) => ClientOpcode::new(CmsgListInventory::OPCODE),
            Self::SellItem(_) => ClientOpcode::new(CmsgSellItem::OPCODE),
            Self::BuyItem(_) => ClientOpcode::new(CmsgBuyItem::OPCODE),
            Self::BuyItemInSlot(_) => ClientOpcode::new(CmsgBuyItemInSlot::OPCODE),
            Self::TrainerList(_) => ClientOpcode::new(CmsgTrainerList::OPCODE),
            Self::TrainerBuySpell(_) => ClientOpcode::new(CmsgTrainerBuySpell::OPCODE),
            Self::BankerActivate(_) => ClientOpcode::new(CmsgBankerActivate::OPCODE),
            Self::BuyBankSlot(_) => ClientOpcode::new(CmsgBuyBankSlot::OPCODE),
            Self::AuctionSellItem(_) => ClientOpcode::new(CmsgAuctionSellItem::OPCODE),
            Self::AutostoreBankItem(_) => ClientOpcode::new(CmsgAutostoreBankItem::OPCODE),
            Self::AutobankItem(_) => ClientOpcode::new(CmsgAutobankItem::OPCODE),
            Self::BuybackItem(_) => ClientOpcode::new(CmsgBuybackItem::OPCODE),
            Self::RepairItem(_) => ClientOpcode::new(CmsgRepairItem::OPCODE),
            Self::AutostoreLootItem(_) => ClientOpcode::new(CmsgAutostoreLootItem::OPCODE),
            Self::StoreLootInSlot(_) => ClientOpcode::new(CmsgStoreLootInSlot::OPCODE),
            Self::Loot(_) => ClientOpcode::new(CmsgLoot::OPCODE),
            Self::LootMoney(_) => ClientOpcode::new(CmsgLootMoney::OPCODE),
            Self::LootRelease(_) => ClientOpcode::new(CmsgLootRelease::OPCODE),
            Self::RandomRollClient(_) => ClientOpcode::new(MsgRandomRollClient::OPCODE),
            Self::LootRoll(_) => ClientOpcode::new(CmsgLootRoll::OPCODE),
            Self::LootMasterGive(_) => ClientOpcode::new(CmsgLootMasterGive::OPCODE),
            Self::OptOutOfLoot(_) => ClientOpcode::new(CmsgOptOutOfLoot::OPCODE),
            Self::InitiateTrade(_) => ClientOpcode::new(CmsgInitiateTrade::OPCODE),
            Self::BeginTrade(_) => ClientOpcode::new(CmsgBeginTrade::OPCODE),
            Self::BusyTrade(_) => ClientOpcode::new(CmsgBusyTrade::OPCODE),
            Self::IgnoreTrade(_) => ClientOpcode::new(CmsgIgnoreTrade::OPCODE),
            Self::AcceptTrade(_) => ClientOpcode::new(CmsgAcceptTrade::OPCODE),
            Self::UnacceptTrade(_) => ClientOpcode::new(CmsgUnacceptTrade::OPCODE),
            Self::CancelTrade(_) => ClientOpcode::new(CmsgCancelTrade::OPCODE),
            Self::SetTradeItem(_) => ClientOpcode::new(CmsgSetTradeItem::OPCODE),
            Self::ClearTradeItem(_) => ClientOpcode::new(CmsgClearTradeItem::OPCODE),
            Self::SetTradeGold(_) => ClientOpcode::new(CmsgSetTradeGold::OPCODE),
            Self::AuctionHello(_) => ClientOpcode::new(CmsgAuctionHello::OPCODE),
            Self::AuctionListItems(_) => ClientOpcode::new(CmsgAuctionListItems::OPCODE),
            Self::AuctionListOwnerItems(_) => ClientOpcode::new(CmsgAuctionListOwnerItems::OPCODE),
            Self::AuctionPlaceBid(_) => ClientOpcode::new(CmsgAuctionPlaceBid::OPCODE),
            Self::AuctionListBidderItems(_) => {
                ClientOpcode::new(CmsgAuctionListBidderItems::OPCODE)
            }
            Self::AuctionListPendingSales(_) => {
                ClientOpcode::new(CmsgAuctionListPendingSales::OPCODE)
            }
            Self::GroupInvite(_) => ClientOpcode::new(CmsgGroupInvite::OPCODE),
            Self::GroupAccept(_) => ClientOpcode::new(CmsgGroupAccept::OPCODE),
            Self::GroupDecline(_) => ClientOpcode::new(CmsgGroupDecline::OPCODE),
            Self::GroupUninviteGuid(_) => ClientOpcode::new(CmsgGroupUninviteGuid::OPCODE),
            Self::GroupSetLeader(_) => ClientOpcode::new(CmsgGroupSetLeader::OPCODE),
            Self::LootMethod(_) => ClientOpcode::new(CmsgLootMethod::OPCODE),
            Self::GroupDisband(_) => ClientOpcode::new(CmsgGroupDisband::OPCODE),
            Self::InstanceLockResponse(_) => ClientOpcode::new(CmsgInstanceLockResponse::OPCODE),
            Self::MinimapPingClient(_) => ClientOpcode::new(CmsgMinimapPing::OPCODE),
            Self::GroupChangeSubGroup(_) => ClientOpcode::new(CmsgGroupChangeSubGroup::OPCODE),
            Self::RequestPartyMemberStats(_) => {
                ClientOpcode::new(CmsgRequestPartyMemberStats::OPCODE)
            }
            Self::GroupSwapSubGroup(_) => ClientOpcode::new(CmsgGroupSwapSubGroup::OPCODE),
            Self::GroupRaidConvert(_) => ClientOpcode::new(CmsgGroupRaidConvert::OPCODE),
            Self::GroupAssistantLeader(_) => ClientOpcode::new(CmsgGroupAssistantLeader::OPCODE),
            Self::SetSavedInstanceExtend(_) => {
                ClientOpcode::new(CmsgSetSavedInstanceExtend::OPCODE)
            }
            Self::RequestRaidInfo(_) => ClientOpcode::new(CmsgRequestRaidInfo::OPCODE),
            Self::ResetInstances(_) => ClientOpcode::new(CmsgResetInstances::OPCODE),
            Self::RaidTargetUpdateClient(_) => ClientOpcode::new(CmsgRaidTargetUpdate::OPCODE),
            Self::RaidReadyCheckClient(_) => ClientOpcode::new(CmsgRaidReadyCheck::OPCODE),
            Self::LfdPartyLockInfoRequest(_) => {
                ClientOpcode::new(CmsgLfdPartyLockInfoRequest::OPCODE)
            }
            Self::PartyAssignment(_) => ClientOpcode::new(CmsgPartyAssignment::OPCODE),
            Self::PartySilence(_) => ClientOpcode::new(CmsgPartySilence::OPCODE),
            Self::PartyUnsilence(_) => ClientOpcode::new(CmsgPartyUnsilence::OPCODE),
            Self::RaidReadyCheckFinishedClient(_) => {
                ClientOpcode::new(CmsgRaidReadyCheckFinished::OPCODE)
            }
            Self::SetRaidDifficultyClient(_) => ClientOpcode::new(CmsgSetRaidDifficulty::OPCODE),
            Self::GuildDemote(_) => ClientOpcode::new(CmsgGuildDemote::OPCODE),
            Self::MessageChat(_) => ClientOpcode::new(CmsgMessageChat::OPCODE),
            Self::JoinChannel(_) => ClientOpcode::new(CmsgJoinChannel::OPCODE),
            Self::LeaveChannel(_) => ClientOpcode::new(CmsgLeaveChannel::OPCODE),
            Self::Emote(_) => ClientOpcode::new(CmsgEmote::OPCODE),
            Self::TextEmote(_) => ClientOpcode::new(CmsgTextEmote::OPCODE),
            Self::ChatIgnored(_) => ClientOpcode::new(CmsgChatIgnored::OPCODE),
            Self::ChatFiltered(_) => ClientOpcode::new(CmsgChatFiltered::OPCODE),
            Self::ChannelList(_) => ClientOpcode::new(CmsgChannelList::OPCODE),
            Self::ChannelPassword(_) => ClientOpcode::new(CmsgChannelPassword::OPCODE),
            Self::ChannelSetOwner(_) => ClientOpcode::new(CmsgChannelSetOwner::OPCODE),
            Self::ChannelOwner(_) => ClientOpcode::new(CmsgChannelOwner::OPCODE),
            Self::ChannelModerator(_) => ClientOpcode::new(CmsgChannelModerator::OPCODE),
            Self::ChannelUnmoderator(_) => ClientOpcode::new(CmsgChannelUnmoderator::OPCODE),
            Self::ChannelMute(_) => ClientOpcode::new(CmsgChannelMute::OPCODE),
            Self::ChannelUnmute(_) => ClientOpcode::new(CmsgChannelUnmute::OPCODE),
            Self::ChannelInvite(_) => ClientOpcode::new(CmsgChannelInvite::OPCODE),
            Self::ChannelKick(_) => ClientOpcode::new(CmsgChannelKick::OPCODE),
            Self::ChannelBan(_) => ClientOpcode::new(CmsgChannelBan::OPCODE),
            Self::ChannelUnban(_) => ClientOpcode::new(CmsgChannelUnban::OPCODE),
            Self::ChannelAnnouncements(_) => ClientOpcode::new(CmsgChannelAnnouncements::OPCODE),
            Self::VoiceSessionEnable(_) => ClientOpcode::new(CmsgVoiceSessionEnable::OPCODE),
            Self::ChannelSilenceVoice(_) => ClientOpcode::new(CmsgChannelSilenceVoice::OPCODE),
            Self::ChannelSilenceAll(_) => ClientOpcode::new(CmsgChannelSilenceAll::OPCODE),
            Self::ChannelUnsilenceVoice(_) => ClientOpcode::new(CmsgChannelUnsilenceVoice::OPCODE),
            Self::ChannelUnsilenceAll(_) => ClientOpcode::new(CmsgChannelUnsilenceAll::OPCODE),
            Self::ChannelDisplayList(_) => ClientOpcode::new(CmsgChannelDisplayList::OPCODE),
            Self::SetActiveVoiceChannel(_) => ClientOpcode::new(CmsgSetActiveVoiceChannel::OPCODE),
            Self::ChannelVoiceOn(_) => ClientOpcode::new(CmsgChannelVoiceOn::OPCODE),
            Self::ChannelVoiceOff(_) => ClientOpcode::new(CmsgChannelVoiceOff::OPCODE),
            Self::AddVoiceIgnore(_) => ClientOpcode::new(CmsgAddVoiceIgnore::OPCODE),
            Self::DeleteVoiceIgnore(_) => ClientOpcode::new(CmsgDelVoiceIgnore::OPCODE),
            Self::SetChannelWatch(_) => ClientOpcode::new(CmsgSetChannelWatch::OPCODE),
            Self::ClearChannelWatch(_) => ClientOpcode::new(CmsgClearChannelWatch::OPCODE),
            Self::GuildQuery(_) => ClientOpcode::new(CmsgGuildQuery::OPCODE),
            Self::GuildInvite(_) => ClientOpcode::new(CmsgGuildInvite::OPCODE),
            Self::GuildAccept(_) => ClientOpcode::new(CmsgGuildAccept::OPCODE),
            Self::GuildDecline(_) => ClientOpcode::new(CmsgGuildDecline::OPCODE),
            Self::GuildInfoRequest(_) => ClientOpcode::new(CmsgGuildInfo::OPCODE),
            Self::GuildRosterRequest(_) => ClientOpcode::new(CmsgGuildRoster::OPCODE),
            Self::GuildPromote(_) => ClientOpcode::new(CmsgGuildPromote::OPCODE),
            Self::GuildLeave(_) => ClientOpcode::new(CmsgGuildLeave::OPCODE),
            Self::GuildRemove(_) => ClientOpcode::new(CmsgGuildRemove::OPCODE),
            Self::GuildDisband(_) => ClientOpcode::new(CmsgGuildDisband::OPCODE),
            Self::GuildLeader(_) => ClientOpcode::new(CmsgGuildLeader::OPCODE),
            Self::GuildMotd(_) => ClientOpcode::new(CmsgGuildMotd::OPCODE),
            Self::SaveGuildEmblemClient(_) => ClientOpcode::new(CmsgSaveGuildEmblem::OPCODE),
            Self::GuildRank(_) => ClientOpcode::new(CmsgGuildRank::OPCODE),
            Self::GuildAddRank(_) => ClientOpcode::new(CmsgGuildAddRank::OPCODE),
            Self::GuildDelRank(_) => ClientOpcode::new(CmsgGuildDelRank::OPCODE),
            Self::GuildSetPublicNote(_) => ClientOpcode::new(CmsgGuildSetPublicNote::OPCODE),
            Self::GuildSetOfficerNote(_) => ClientOpcode::new(CmsgGuildSetOfficerNote::OPCODE),
            Self::GuildInfoText(_) => ClientOpcode::new(CmsgGuildInfoText::OPCODE),
            Self::GuildPermissionsClient(_) => ClientOpcode::new(CmsgGuildPermissions::OPCODE),
            Self::GuildEventLogQueryClient(_) => ClientOpcode::new(CmsgGuildEventLogQuery::OPCODE),
            Self::GuildBankerActivate(_) => ClientOpcode::new(CmsgGuildBankerActivate::OPCODE),
            Self::GuildBankQueryTab(_) => ClientOpcode::new(CmsgGuildBankQueryTab::OPCODE),
            Self::GuildBankSwapItems(_) => ClientOpcode::new(CmsgGuildBankSwapItems::OPCODE),
            Self::GuildBankBuyTab(_) => ClientOpcode::new(CmsgGuildBankBuyTab::OPCODE),
            Self::GuildBankUpdateTab(_) => ClientOpcode::new(CmsgGuildBankUpdateTab::OPCODE),
            Self::GuildBankDepositMoney(_) => ClientOpcode::new(CmsgGuildBankDepositMoney::OPCODE),
            Self::GuildBankWithdrawMoney(_) => {
                ClientOpcode::new(CmsgGuildBankWithdrawMoney::OPCODE)
            }
            Self::GuildBankLogQueryClient(_) => ClientOpcode::new(CmsgGuildBankLogQuery::OPCODE),
            Self::GuildBankMoneyWithdrawnClient(_) => {
                ClientOpcode::new(CmsgGuildBankMoneyWithdrawn::OPCODE)
            }
            Self::GuildBankTextQueryClient(_) => ClientOpcode::new(CmsgGuildBankTextQuery::OPCODE),
            Self::SetGuildBankText(_) => ClientOpcode::new(CmsgSetGuildBankText::OPCODE),
            Self::PetitionShowlist(_) => ClientOpcode::new(CmsgPetitionShowlist::OPCODE),
            Self::PetitionBuy(_) => ClientOpcode::new(CmsgPetitionBuy::OPCODE),
            Self::PetitionShowSignatures(_) => {
                ClientOpcode::new(CmsgPetitionShowSignatures::OPCODE)
            }
            Self::PetitionSign(_) => ClientOpcode::new(CmsgPetitionSign::OPCODE),
            Self::PetitionDeclineClient(_) => ClientOpcode::new(MsgPetitionDecline::CLIENT_OPCODE),
            Self::OfferPetition(_) => ClientOpcode::new(CmsgOfferPetition::OPCODE),
            Self::TurnInPetition(_) => ClientOpcode::new(CmsgTurnInPetition::OPCODE),
            Self::PetitionQuery(_) => ClientOpcode::new(CmsgPetitionQuery::OPCODE),
            Self::TabardVendorActivateClient(_) => {
                ClientOpcode::new(MsgTabardVendorActivate::CLIENT_OPCODE)
            }
            Self::PetitionRenameClient(_) => ClientOpcode::new(MsgPetitionRename::CLIENT_OPCODE),
            Self::PetNameQuery(_) => ClientOpcode::new(CmsgPetNameQuery::OPCODE),
            Self::PetSetAction(_) => ClientOpcode::new(CmsgPetSetAction::OPCODE),
            Self::PetAction(_) => ClientOpcode::new(CmsgPetAction::OPCODE),
            Self::PetAbandon(_) => ClientOpcode::new(CmsgPetAbandon::OPCODE),
            Self::PetRename(_) => ClientOpcode::new(CmsgPetRename::OPCODE),
            Self::PetCancelAura(_) => ClientOpcode::new(CmsgPetCancelAura::OPCODE),
            Self::ListStabledPetsClient(_) => ClientOpcode::new(CmsgListStabledPets::OPCODE),
            Self::StablePet(_) => ClientOpcode::new(CmsgStablePet::OPCODE),
            Self::UnstablePet(_) => ClientOpcode::new(CmsgUnstablePet::OPCODE),
            Self::BuyStableSlot(_) => ClientOpcode::new(CmsgBuyStableSlot::OPCODE),
            Self::StableSwapPet(_) => ClientOpcode::new(CmsgStableSwapPet::OPCODE),
            Self::RequestPetInfo(_) => ClientOpcode::new(CmsgRequestPetInfo::OPCODE),
            Self::PetStopAttack(_) => ClientOpcode::new(CmsgPetStopAttack::OPCODE),
            Self::PetSpellAutocast(_) => ClientOpcode::new(CmsgPetSpellAutocast::OPCODE),
            Self::PetLearnTalent(_) => ClientOpcode::new(CmsgPetLearnTalent::OPCODE),
            Self::DismissCritter(_) => ClientOpcode::new(CmsgDismissCritter::OPCODE),
            Self::SetFactionAtwar(_) => ClientOpcode::new(CmsgSetFactionAtwar::OPCODE),
            Self::SetFactionInactive(_) => ClientOpcode::new(CmsgSetFactionInactive::OPCODE),
            Self::SetWatchedFaction(_) => ClientOpcode::new(CmsgSetWatchedFaction::OPCODE),
            Self::DeclineChannelInvite(_) => ClientOpcode::new(CmsgDeclineChannelInvite::OPCODE),
            Self::Who(_) => ClientOpcode::new(CmsgWho::OPCODE),
            Self::Whois(_) => ClientOpcode::new(CmsgWhois::OPCODE),
            Self::ContactList(_) => ClientOpcode::new(CmsgContactList::OPCODE),
            Self::AddFriend(_) => ClientOpcode::new(CmsgAddFriend::OPCODE),
            Self::DeleteFriend(_) => ClientOpcode::new(CmsgDelFriend::OPCODE),
            Self::SetContactNotes(_) => ClientOpcode::new(CmsgSetContactNotes::OPCODE),
            Self::AddIgnore(_) => ClientOpcode::new(CmsgAddIgnore::OPCODE),
            Self::DeleteIgnore(_) => ClientOpcode::new(CmsgDelIgnore::OPCODE),
            Self::StandStateChange(_) => ClientOpcode::new(CmsgStandStateChange::OPCODE),
            Self::PlayedTime(_) => ClientOpcode::new(CmsgPlayedTime::OPCODE),
            Self::SetTitle(_) => ClientOpcode::new(CmsgSetTitle::OPCODE),
            Self::SetPlayerDeclinedNames(_) => {
                ClientOpcode::new(CmsgSetPlayerDeclinedNames::OPCODE)
            }
            Self::GossipHello(_) => ClientOpcode::new(CmsgGossipHello::OPCODE),
            Self::GossipSelectOption(_) => ClientOpcode::new(CmsgGossipSelectOption::OPCODE),
            Self::QuestQuery(_) => ClientOpcode::new(CmsgQuestQuery::OPCODE),
            Self::QuestgiverStatusQuery(_) => ClientOpcode::new(CmsgQuestgiverStatusQuery::OPCODE),
            Self::QuestgiverHello(_) => ClientOpcode::new(CmsgQuestgiverHello::OPCODE),
            Self::QuestgiverQueryQuest(_) => ClientOpcode::new(CmsgQuestgiverQueryQuest::OPCODE),
            Self::QuestgiverAcceptQuest(_) => ClientOpcode::new(CmsgQuestgiverAcceptQuest::OPCODE),
            Self::QuestgiverCompleteQuest(_) => {
                ClientOpcode::new(CmsgQuestgiverCompleteQuest::OPCODE)
            }
            Self::QuestgiverRequestReward(_) => {
                ClientOpcode::new(CmsgQuestgiverRequestReward::OPCODE)
            }
            Self::QuestgiverChooseReward(_) => {
                ClientOpcode::new(CmsgQuestgiverChooseReward::OPCODE)
            }
            Self::QuestConfirmAccept(_) => ClientOpcode::new(CmsgQuestConfirmAccept::OPCODE),
            Self::PushQuestToParty(_) => ClientOpcode::new(CmsgPushQuestToParty::OPCODE),
            Self::QuestPoiQuery(_) => ClientOpcode::new(CmsgQuestPoiQuery::OPCODE),
            Self::QuestPushResultClient(_) => ClientOpcode::new(CmsgQuestPushResult::OPCODE),
            Self::QuestgiverStatusMultipleQuery(_) => {
                ClientOpcode::new(CmsgQuestgiverStatusMultipleQuery::OPCODE)
            }
            Self::QueryQuestsCompleted(_) => ClientOpcode::new(CmsgQueryQuestsCompleted::OPCODE),
            Self::BattlefieldList(_) => ClientOpcode::new(CmsgBattlefieldList::OPCODE),
            Self::TogglePvp(_) => ClientOpcode::new(CmsgTogglePvp::OPCODE),
            Self::BattlefieldStatus(_) => ClientOpcode::new(CmsgBattlefieldStatus::OPCODE),
            Self::BattlefieldPort(_) => ClientOpcode::new(CmsgBattlefieldPort::OPCODE),
            Self::InspectHonorStatsClient(_) => ClientOpcode::new(CmsgInspectHonorStats::OPCODE),
            Self::BattlegroundPlayerPositionsClient(_) => {
                ClientOpcode::new(CmsgBattlegroundPlayerPositions::OPCODE)
            }
            Self::PvpLogDataClient(_) => ClientOpcode::new(CmsgPvpLogData::OPCODE),
            Self::LeaveBattlefield(_) => ClientOpcode::new(CmsgLeaveBattlefield::OPCODE),
            Self::AreaSpiritHealerQueue(_) => ClientOpcode::new(CmsgAreaSpiritHealerQueue::OPCODE),
            Self::BattlemasterHello(_) => ClientOpcode::new(CmsgBattlemasterHello::OPCODE),
            Self::BattlemasterJoin(_) => ClientOpcode::new(CmsgBattlemasterJoin::OPCODE),
            Self::BattlemasterJoinArena(_) => ClientOpcode::new(CmsgBattlemasterJoinArena::OPCODE),
            Self::ReportPvpAfk(_) => ClientOpcode::new(CmsgReportPvpAfk::OPCODE),
            Self::BattlefieldMgrEntryInviteResponse(_) => {
                ClientOpcode::new(CmsgBattlefieldMgrEntryInviteResponse::OPCODE)
            }
            Self::BattlefieldMgrQueueInviteResponse(_) => {
                ClientOpcode::new(CmsgBattlefieldMgrQueueInviteResponse::OPCODE)
            }
            Self::BattlefieldMgrQueueRequest(_) => {
                ClientOpcode::new(CmsgBattlefieldMgrQueueRequest::OPCODE)
            }
            Self::BattlefieldMgrExitRequest(_) => {
                ClientOpcode::new(CmsgBattlefieldMgrExitRequest::OPCODE)
            }
            Self::ArenaTeamQuery(_) => ClientOpcode::new(CmsgArenaTeamQuery::OPCODE),
            Self::ArenaTeamRoster(_) => ClientOpcode::new(CmsgArenaTeamRoster::OPCODE),
            Self::ArenaTeamInvite(_) => ClientOpcode::new(CmsgArenaTeamInvite::OPCODE),
            Self::ArenaTeamAccept(_) => ClientOpcode::new(CmsgArenaTeamAccept::OPCODE),
            Self::ArenaTeamDecline(_) => ClientOpcode::new(CmsgArenaTeamDecline::OPCODE),
            Self::ArenaTeamLeave(_) => ClientOpcode::new(CmsgArenaTeamLeave::OPCODE),
            Self::ArenaTeamRemove(_) => ClientOpcode::new(CmsgArenaTeamRemove::OPCODE),
            Self::ArenaTeamDisband(_) => ClientOpcode::new(CmsgArenaTeamDisband::OPCODE),
            Self::ArenaTeamLeader(_) => ClientOpcode::new(CmsgArenaTeamLeader::OPCODE),
            Self::InspectArenaTeamsClient(_) => {
                ClientOpcode::new(CmsgInspectArenaTeamsClient::OPCODE)
            }
            Self::CommentatorEnable(_) => ClientOpcode::new(CmsgCommentatorEnable::OPCODE),
            Self::CommentatorGetMapInfo(_) => ClientOpcode::new(CmsgCommentatorGetMapInfo::OPCODE),
            Self::CommentatorGetPlayerInfo(_) => {
                ClientOpcode::new(CmsgCommentatorGetPlayerInfo::OPCODE)
            }
            Self::CommentatorEnterInstance(_) => {
                ClientOpcode::new(CmsgCommentatorEnterInstance::OPCODE)
            }
            Self::CommentatorExitInstance(_) => {
                ClientOpcode::new(CmsgCommentatorExitInstance::OPCODE)
            }
            Self::CommentatorInstanceCommand(_) => {
                ClientOpcode::new(CmsgCommentatorInstanceCommand::OPCODE)
            }
            Self::CommentatorSkirmishQueueCommand(_) => {
                ClientOpcode::new(CmsgCommentatorSkirmishQueueCommand::OPCODE)
            }
            Self::LfgGetStatus(_) => ClientOpcode::new(CmsgLfgGetStatus::OPCODE),
            Self::LfgJoin(_) => ClientOpcode::new(CmsgLfgJoin::OPCODE),
            Self::LfgLeave(_) => ClientOpcode::new(CmsgLfgLeave::OPCODE),
            Self::SearchLfgJoin(_) => ClientOpcode::new(CmsgSearchLfgJoin::OPCODE),
            Self::SearchLfgLeave(_) => ClientOpcode::new(CmsgSearchLfgLeave::OPCODE),
            Self::LfgProposalResult(_) => ClientOpcode::new(CmsgLfgProposalResult::OPCODE),
            Self::SetLfgComment(_) => ClientOpcode::new(CmsgSetLfgComment::OPCODE),
            Self::LfgSetRoles(_) => ClientOpcode::new(CmsgLfgSetRoles::OPCODE),
            Self::LfgSetBootVote(_) => ClientOpcode::new(CmsgLfgSetBootVote::OPCODE),
            Self::LfdPlayerLockInfoRequest(_) => {
                ClientOpcode::new(CmsgLfdPlayerLockInfoRequest::OPCODE)
            }
            Self::Bug(_) => ClientOpcode::new(CmsgBug::OPCODE),
            Self::GmTicketCreate(_) => ClientOpcode::new(CmsgGmTicketCreate::OPCODE),
            Self::GmTicketUpdateText(_) => ClientOpcode::new(CmsgGmTicketUpdateText::OPCODE),
            Self::GmTicketGetTicket(_) => ClientOpcode::new(CmsgGmTicketGetTicket::OPCODE),
            Self::GmTicketDeleteTicket(_) => ClientOpcode::new(CmsgGmTicketDeleteTicket::OPCODE),
            Self::GmTicketSystemStatus(_) => ClientOpcode::new(CmsgGmTicketSystemStatus::OPCODE),
            Self::GmSurveySubmit(_) => ClientOpcode::new(CmsgGmSurveySubmit::OPCODE),
            Self::Complain(_) => ClientOpcode::new(CmsgComplain::OPCODE),
            Self::CalendarGetCalendar(_) => ClientOpcode::new(CmsgCalendarGetCalendar::OPCODE),
            Self::CalendarGetEvent(_) => ClientOpcode::new(CmsgCalendarGetEvent::OPCODE),
            Self::CalendarGuildFilter(_) => ClientOpcode::new(CmsgCalendarGuildFilter::OPCODE),
            Self::CalendarArenaTeam(_) => ClientOpcode::new(CmsgCalendarArenaTeam::OPCODE),
            Self::CalendarAddEvent(_) => ClientOpcode::new(CmsgCalendarAddEvent::OPCODE),
            Self::CalendarUpdateEvent(_) => ClientOpcode::new(CmsgCalendarUpdateEvent::OPCODE),
            Self::CalendarRemoveEvent(_) => ClientOpcode::new(CmsgCalendarRemoveEvent::OPCODE),
            Self::CalendarCopyEvent(_) => ClientOpcode::new(CmsgCalendarCopyEvent::OPCODE),
            Self::CalendarEventInvite(_) => ClientOpcode::new(CmsgCalendarEventInvite::OPCODE),
            Self::CalendarEventRsvp(_) => ClientOpcode::new(CmsgCalendarEventRsvp::OPCODE),
            Self::CalendarEventRemoveInvite(_) => {
                ClientOpcode::new(CmsgCalendarEventRemoveInvite::OPCODE)
            }
            Self::CalendarEventStatus(_) => ClientOpcode::new(CmsgCalendarEventStatus::OPCODE),
            Self::CalendarEventModeratorStatus(_) => {
                ClientOpcode::new(CmsgCalendarEventModeratorStatus::OPCODE)
            }
            Self::CalendarGetNumPending(_) => ClientOpcode::new(CmsgCalendarGetNumPending::OPCODE),
            Self::CalendarEventSignup(_) => ClientOpcode::new(CmsgCalendarEventSignup::OPCODE),
            Self::CalendarComplain(_) => ClientOpcode::new(CmsgCalendarComplain::OPCODE),
            Self::GmResponseResolve(_) => ClientOpcode::new(CmsgGmResponseResolve::OPCODE),
            Self::GmReportLag(_) => ClientOpcode::new(CmsgGmReportLag::OPCODE),
            Self::GrantLevel(_) => ClientOpcode::new(CmsgGrantLevel::OPCODE),
            Self::AcceptLevelGrant(_) => ClientOpcode::new(CmsgAcceptLevelGrant::OPCODE),
            Self::MinigameMove(_) => ClientOpcode::new(CmsgMinigameMove::OPCODE),
            Self::PlayDance(_) => ClientOpcode::new(CmsgPlayDance::OPCODE),
            Self::StopDance(_) => ClientOpcode::new(CmsgStopDance::OPCODE),
            Self::SyncDance(_) => ClientOpcode::new(CmsgSyncDance::OPCODE),
            Self::DanceQuery(_) => ClientOpcode::new(CmsgDanceQuery::OPCODE),
            Self::SetAllowLowLevelRaid1(_) => ClientOpcode::new(CmsgSetAllowLowLevelRaid1::OPCODE),
            Self::SetAllowLowLevelRaid2(_) => ClientOpcode::new(CmsgSetAllowLowLevelRaid2::OPCODE),
            Self::RedirectionFailed(_) => ClientOpcode::new(CmsgRedirectionFailed::OPCODE),
            Self::SuspendCommsAck(_) => ClientOpcode::new(CmsgSuspendCommsAck::OPCODE),
            Self::RedirectionAuthProof(_) => ClientOpcode::new(CmsgRedirectionAuthProof::OPCODE),
            Self::WorldTeleport(_) => ClientOpcode::new(CmsgWorldTeleport::OPCODE),
            Self::TeleportToUnit(_) => ClientOpcode::new(CmsgTeleportToUnit::OPCODE),
            Self::MoveTeleportCheat(_) => ClientOpcode::new(CmsgMoveTeleportCheat::OPCODE),
            Self::MoveTeleportAck(_) => ClientOpcode::new(CmsgMoveTeleportAck::OPCODE),
            Self::MoveWorldportAck(_) => ClientOpcode::new(CmsgMoveWorldportAck::OPCODE),
            Self::BinderActivate(_) => ClientOpcode::new(CmsgBinderActivate::OPCODE),
            Self::LfgTeleport(_) => ClientOpcode::new(CmsgLfgTeleport::OPCODE),
            Self::MoveStartForward(_) => ClientOpcode::new(MsgMoveStartForward::OPCODE),
            Self::MoveStop(_) => ClientOpcode::new(MsgMoveStop::OPCODE),
            Self::MoveStartStrafeLeft(_) => ClientOpcode::new(MsgMoveStartStrafeLeft::OPCODE),
            Self::MoveStartStrafeRight(_) => ClientOpcode::new(MsgMoveStartStrafeRight::OPCODE),
            Self::MoveStopStrafe(_) => ClientOpcode::new(MsgMoveStopStrafe::OPCODE),
            Self::MoveJump(_) => ClientOpcode::new(MsgMoveJump::OPCODE),
            Self::MoveStartTurnLeft(_) => ClientOpcode::new(MsgMoveStartTurnLeft::OPCODE),
            Self::MoveStartTurnRight(_) => ClientOpcode::new(MsgMoveStartTurnRight::OPCODE),
            Self::MoveStopTurn(_) => ClientOpcode::new(MsgMoveStopTurn::OPCODE),
            Self::MoveStartPitchUp(_) => ClientOpcode::new(MsgMoveStartPitchUp::OPCODE),
            Self::MoveStartPitchDown(_) => ClientOpcode::new(MsgMoveStartPitchDown::OPCODE),
            Self::MoveStopPitch(_) => ClientOpcode::new(MsgMoveStopPitch::OPCODE),
            Self::MoveSetRunMode(_) => ClientOpcode::new(MsgMoveSetRunMode::OPCODE),
            Self::MoveSetWalkMode(_) => ClientOpcode::new(MsgMoveSetWalkMode::OPCODE),
            Self::MoveFallLand(_) => ClientOpcode::new(MsgMoveFallLand::OPCODE),
            Self::MoveStartSwim(_) => ClientOpcode::new(MsgMoveStartSwim::OPCODE),
            Self::MoveStopSwim(_) => ClientOpcode::new(MsgMoveStopSwim::OPCODE),
            Self::MoveSetFacing(_) => ClientOpcode::new(MsgMoveSetFacing::OPCODE),
            Self::MoveSetPitch(_) => ClientOpcode::new(MsgMoveSetPitch::OPCODE),
            Self::MoveHeartbeat(_) => ClientOpcode::new(MsgMoveHeartbeat::OPCODE),
            Self::MoveStartAscend(_) => ClientOpcode::new(MsgMoveStartAscend::OPCODE),
            Self::MoveStopAscend(_) => ClientOpcode::new(MsgMoveStopAscend::OPCODE),
            Self::MoveStartDescend(_) => ClientOpcode::new(MsgMoveStartDescend::OPCODE),
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "static enum match retains exact body-size dispatch for every routed type"
    )]
    fn encoded_body_len(&self) -> Result<Option<usize>, DispatchError> {
        let body_length = match self {
            Self::AuthSession(_) | Self::UpdateAccountData(_) | Self::GmTicketCreate(_) => {
                return Ok(None);
            }
            Self::BotDetected2(message) => message.encoded_body_len(),
            Self::BotDetected(message) => message.encoded_body_len(),
            Self::PlayerLogout(message) => message.encoded_body_len()?,
            Self::LogoutRequest(message) => message.encoded_body_len()?,
            Self::LogoutCancel(message) => message.encoded_body_len()?,
            Self::Ping(message) => message.encoded_body_len()?,
            Self::TimeSyncResponse(message) => message.encoded_body_len()?,
            Self::KeepAlive(message) => message.encoded_body_len()?,
            Self::CompleteMovie(message) => message.encoded_body_len()?,
            Self::MovementEvent(message) => message.encoded_body_len()?,
            Self::CharmPortCheat(message) => message.encoded_body_len()?,
            Self::MoveSetRawPosition(message) => message.encoded_body_len()?,
            Self::CounterAck(message) => message.encoded_body_len()?,
            Self::ScalarAck(message) => message.encoded_body_len()?,
            Self::ForcePitchRateChangeAck(message) => message.encoded_body_len()?,
            Self::MoveTimeSkipped(message) => message.encoded_body_len()?,
            Self::MoveSplineDone(message) => message.encoded_body_len()?,
            Self::MountSpecialAnimation(message) => message.encoded_body_len()?,
            Self::TaxiNodeStatusQuery(message) => message.encoded_body_len()?,
            Self::TaxiAvailableNodesQuery(message) => message.encoded_body_len()?,
            Self::ActivateTaxi(message) => message.encoded_body_len()?,
            Self::ActivateTaxiExpress(message) => message.encoded_body_len()?,
            Self::CancelMountAura(message) => message.encoded_body_len()?,
            Self::SetTaxiBenchmarkMode(message) => message.encoded_body_len()?,
            Self::EnableTaxi(message) => message.encoded_body_len()?,
            Self::DismissControlledVehicle(message) => message.encoded_body_len()?,
            Self::RequestVehicleExit(message) => message.encoded_body_len()?,
            Self::RequestVehiclePrevSeat(message) => message.encoded_body_len()?,
            Self::RequestVehicleNextSeat(message) => message.encoded_body_len()?,
            Self::RequestVehicleSwitchSeat(message) => message.encoded_body_len()?,
            Self::ChangeSeatsOnControlledVehicle(message) => message.encoded_body_len()?,
            Self::PlayerVehicleEnter(message) => message.encoded_body_len()?,
            Self::ControllerEjectPassenger(message) => message.encoded_body_len()?,
            Self::AttackSwing(message) => message.encoded_body_len()?,
            Self::AttackStop(message) => message.encoded_body_len()?,
            Self::DuelAccepted(message) => message.encoded_body_len()?,
            Self::DuelCancelled(message) => message.encoded_body_len()?,
            Self::QuestlogRemoveQuest(message) => message.encoded_body_len()?,
            Self::AuctionRemoveItem(message) => message.encoded_body_len()?,
            Self::SetActiveMover(message) => message.encoded_body_len()?,
            Self::RemoveGlyph(message) => message.encoded_body_len()?,
            Self::GameObjectUse(message) => message.encoded_body_len()?,
            Self::AreaTrigger(message) => message.encoded_body_len()?,
            Self::GameObjectReportUse(message) => message.encoded_body_len()?,
            Self::GetMailList(message) => message.encoded_body_len(),
            Self::MailMarkAsRead(message) => message.encoded_body_len(),
            Self::MailTakeMoney(message) => message.encoded_body_len(),
            Self::MailTakeItem(message) => message.encoded_body_len(),
            Self::MailDelete(message) => message.encoded_body_len(),
            Self::MailCreateTextItem(message) => message.encoded_body_len(),
            Self::SendMail(message) => message.encoded_body_len()?,
            Self::QueryNextMailTime(message) => message.encoded_body_len(),
            Self::MailReturnToSender(message) => message.encoded_body_len(),
            Self::CharCreate(message) => message.encoded_body_len()?,
            Self::CharEnum(message) => message.encoded_body_len(),
            Self::CharDelete(message) => message.encoded_body_len(),
            Self::PlayerLogin(message) => message.encoded_body_len(),
            Self::CharRename(message) => message.encoded_body_len()?,
            Self::AlterAppearance(message) => message.encoded_body_len(),
            Self::RealmSplit(message) => message.encoded_body_len(),
            Self::CharCustomize(message) => message.encoded_body_len()?,
            Self::CharFactionChange(message) => message.encoded_body_len()?,
            Self::CharRaceChange(message) => message.encoded_body_len()?,
            Self::AreaSpiritHealerQuery(message) => message.encoded_body_len()?,
            Self::CorpseMapPositionQuery(message) => message.encoded_body_len()?,
            Self::CorpseQuery(message) => message.encoded_body_len()?,
            Self::CreatureQuery(message) => message.encoded_body_len()?,
            Self::GameobjectQuery(message) => message.encoded_body_len()?,
            Self::ItemNameQuery(message) => message.encoded_body_len()?,
            Self::ItemQuerySingle(message) => message.encoded_body_len()?,
            Self::ItemTextQuery(message) => message.encoded_body_len()?,
            Self::NameQuery(message) => message.encoded_body_len()?,
            Self::NpcTextQuery(message) => message.encoded_body_len()?,
            Self::PageTextQuery(message) => message.encoded_body_len()?,
            Self::QueryTime(message) => message.encoded_body_len()?,
            Self::WorldStateUiTimerUpdate(message) => message.encoded_body_len()?,
            Self::ResurrectResponse(message) => message.encoded_body_len()?,
            Self::ReclaimCorpse(message) => message.encoded_body_len()?,
            Self::SpiritHealerActivate(message) => message.encoded_body_len()?,
            Self::SelfRes(message) => message.encoded_body_len()?,
            Self::HearthAndResurrect(message) => message.encoded_body_len()?,
            Self::CastSpell(message) => message.encoded_body_len()?,
            Self::CancelCast(message) => message.encoded_body_len(),
            Self::CancelChanneling(message) => message.encoded_body_len(),
            Self::PetCastSpell(message) => message.encoded_body_len()?,
            Self::SpellClick(message) => message.encoded_body_len(),
            Self::UpdateMissileTrajectory(message) => message.encoded_body_len()?,
            Self::UpdateProjectilePosition(message) => message.encoded_body_len(),
            Self::CancelAura(message) => message.encoded_body_len()?,
            Self::CancelAutoRepeatSpell(message) => message.encoded_body_len()?,
            Self::FarSight(message) => message.encoded_body_len()?,
            Self::CancelGrowthAura(message) => message.encoded_body_len()?,
            Self::SummonResponse(message) => message.encoded_body_len()?,
            Self::CancelTempEnchantment(message) => message.encoded_body_len()?,
            Self::GetMirrorimageData(message) => message.encoded_body_len()?,
            Self::TotemDestroyed(message) => message.encoded_body_len()?,
            Self::UnlearnSkill(message) => message.encoded_body_len(),
            Self::SkillBuyStep(message) => message.encoded_body_len(),
            Self::SkillBuyRank(message) => message.encoded_body_len()?,
            Self::LearnTalent(message) => message.encoded_body_len(),
            Self::TalentWipeConfirm(message) => message.encoded_body_len(),
            Self::LearnPreviewTalents(message) => message.encoded_body_len()?,
            Self::LearnPreviewTalentsPet(message) => message.encoded_body_len()?,
            Self::UseItem(message) => message.encoded_body_len()?,
            Self::OpenItem(message) => message.encoded_body_len()?,
            Self::ReadItem(message) => message.encoded_body_len()?,
            Self::AutoStoreGroundItem(message) => message.encoded_body_len()?,
            Self::AutoEquipItem(message) => message.encoded_body_len()?,
            Self::AutoStoreBagItem(message) => message.encoded_body_len()?,
            Self::SwapItem(message) => message.encoded_body_len()?,
            Self::SwapInvItem(message) => message.encoded_body_len()?,
            Self::SplitItem(message) => message.encoded_body_len()?,
            Self::AutoEquipItemSlot(message) => message.encoded_body_len()?,
            Self::DestroyItem(message) => message.encoded_body_len()?,
            Self::Inspect(message) => message.encoded_body_len()?,
            Self::SetAmmo(message) => message.encoded_body_len()?,
            Self::SocketGems(message) => message.encoded_body_len()?,
            Self::WrapItem(message) => message.encoded_body_len()?,
            Self::ToggleHelm(message) => message.encoded_body_len()?,
            Self::ToggleCloak(message) => message.encoded_body_len()?,
            Self::ItemRefundInfo(message) => message.encoded_body_len()?,
            Self::ItemRefund(message) => message.encoded_body_len()?,
            Self::EquipmentSetSave(message) => message.encoded_body_len()?,
            Self::EquipmentSetUse(message) => message.encoded_body_len()?,
            Self::ListInventory(message) => message.encoded_body_len()?,
            Self::SellItem(message) => message.encoded_body_len()?,
            Self::BuyItem(message) => message.encoded_body_len()?,
            Self::BuyItemInSlot(message) => message.encoded_body_len()?,
            Self::TrainerList(message) => message.encoded_body_len()?,
            Self::TrainerBuySpell(message) => message.encoded_body_len()?,
            Self::BankerActivate(message) => message.encoded_body_len()?,
            Self::BuyBankSlot(message) => message.encoded_body_len()?,
            Self::AuctionSellItem(message) => message.encoded_body_len()?,
            Self::AutostoreBankItem(message) => message.encoded_body_len()?,
            Self::AutobankItem(message) => message.encoded_body_len()?,
            Self::BuybackItem(message) => message.encoded_body_len()?,
            Self::RepairItem(message) => message.encoded_body_len()?,
            Self::AutostoreLootItem(message) => message.encoded_body_len()?,
            Self::StoreLootInSlot(message) => message.encoded_body_len(),
            Self::Loot(message) => message.encoded_body_len()?,
            Self::LootMoney(message) => message.encoded_body_len(),
            Self::LootRelease(message) => message.encoded_body_len()?,
            Self::RandomRollClient(message) => message.encoded_body_len(),
            Self::LootRoll(message) => message.encoded_body_len(),
            Self::LootMasterGive(message) => message.encoded_body_len(),
            Self::OptOutOfLoot(message) => message.encoded_body_len(),
            Self::InitiateTrade(message) => message.encoded_body_len()?,
            Self::BeginTrade(message) => message.encoded_body_len()?,
            Self::BusyTrade(message) => message.encoded_body_len()?,
            Self::IgnoreTrade(message) => message.encoded_body_len()?,
            Self::AcceptTrade(message) => message.encoded_body_len()?,
            Self::UnacceptTrade(message) => message.encoded_body_len()?,
            Self::CancelTrade(message) => message.encoded_body_len()?,
            Self::SetTradeItem(message) => message.encoded_body_len()?,
            Self::ClearTradeItem(message) => message.encoded_body_len()?,
            Self::SetTradeGold(message) => message.encoded_body_len()?,
            Self::AuctionHello(message) => message.encoded_body_len()?,
            Self::AuctionListItems(message) => message.encoded_body_len()?,
            Self::AuctionListOwnerItems(message) => message.encoded_body_len()?,
            Self::AuctionPlaceBid(message) => message.encoded_body_len()?,
            Self::AuctionListBidderItems(message) => message.encoded_body_len()?,
            Self::AuctionListPendingSales(message) => message.encoded_body_len()?,
            Self::GroupInvite(message) => message.encoded_body_len()?,
            Self::GroupAccept(message) => message.encoded_body_len(),
            Self::GroupDecline(message) => message.encoded_body_len(),
            Self::GroupUninviteGuid(message) => message.encoded_body_len()?,
            Self::GroupSetLeader(message) => message.encoded_body_len(),
            Self::LootMethod(message) => message.encoded_body_len(),
            Self::GroupDisband(message) => message.encoded_body_len(),
            Self::InstanceLockResponse(message) => message.encoded_body_len(),
            Self::MinimapPingClient(message) => message.encoded_body_len(),
            Self::GroupChangeSubGroup(message) => message.encoded_body_len()?,
            Self::RequestPartyMemberStats(message) => message.encoded_body_len(),
            Self::GroupSwapSubGroup(message) => message.encoded_body_len()?,
            Self::GroupRaidConvert(message) => message.encoded_body_len(),
            Self::GroupAssistantLeader(message) => message.encoded_body_len(),
            Self::SetSavedInstanceExtend(message) => message.encoded_body_len(),
            Self::RequestRaidInfo(message) => message.encoded_body_len(),
            Self::ResetInstances(message) => message.encoded_body_len(),
            Self::RaidTargetUpdateClient(message) => message.encoded_body_len(),
            Self::RaidReadyCheckClient(message) => message.encoded_body_len(),
            Self::LfdPartyLockInfoRequest(message) => message.encoded_body_len(),
            Self::PartyAssignment(message) => message.encoded_body_len(),
            Self::PartySilence(message) => message.encoded_body_len(),
            Self::PartyUnsilence(message) => message.encoded_body_len(),
            Self::RaidReadyCheckFinishedClient(message) => message.encoded_body_len(),
            Self::SetRaidDifficultyClient(message) => message.encoded_body_len(),
            Self::GuildDemote(message) => message.encoded_body_len()?,
            Self::MessageChat(message) => message.encoded_body_len()?,
            Self::JoinChannel(message) => message.encoded_body_len()?,
            Self::LeaveChannel(message) => message.encoded_body_len()?,
            Self::Emote(message) => message.encoded_body_len(),
            Self::TextEmote(message) => message.encoded_body_len(),
            Self::ChatIgnored(message) => message.encoded_body_len(),
            Self::ChatFiltered(message) => message.encoded_body_len(),
            Self::ChannelList(message) => message.encoded_body_len()?,
            Self::ChannelPassword(message) => message.encoded_body_len()?,
            Self::ChannelSetOwner(message) => message.encoded_body_len()?,
            Self::ChannelOwner(message) => message.encoded_body_len()?,
            Self::ChannelModerator(message) => message.encoded_body_len()?,
            Self::ChannelUnmoderator(message) => message.encoded_body_len()?,
            Self::ChannelMute(message) => message.encoded_body_len()?,
            Self::ChannelUnmute(message) => message.encoded_body_len()?,
            Self::ChannelInvite(message) => message.encoded_body_len()?,
            Self::ChannelKick(message) => message.encoded_body_len()?,
            Self::ChannelBan(message) => message.encoded_body_len()?,
            Self::ChannelUnban(message) => message.encoded_body_len()?,
            Self::ChannelAnnouncements(message) => message.encoded_body_len()?,
            Self::VoiceSessionEnable(message) => message.encoded_body_len(),
            Self::ChannelSilenceVoice(message) => message.encoded_body_len()?,
            Self::ChannelSilenceAll(message) => message.encoded_body_len()?,
            Self::ChannelUnsilenceVoice(message) => message.encoded_body_len()?,
            Self::ChannelUnsilenceAll(message) => message.encoded_body_len()?,
            Self::ChannelDisplayList(message) => message.encoded_body_len()?,
            Self::SetActiveVoiceChannel(message) => message.encoded_body_len()?,
            Self::ChannelVoiceOn(message) => message.encoded_body_len()?,
            Self::ChannelVoiceOff(message) => message.encoded_body_len()?,
            Self::AddVoiceIgnore(message) => message.encoded_body_len()?,
            Self::DeleteVoiceIgnore(message) => message.encoded_body_len(),
            Self::SetChannelWatch(message) => message.encoded_body_len()?,
            Self::ClearChannelWatch(message) => message.encoded_body_len(),
            Self::GuildQuery(message) => message.encoded_body_len()?,
            Self::GuildInvite(message) => message.encoded_body_len()?,
            Self::GuildAccept(message) => message.encoded_body_len()?,
            Self::GuildDecline(message) => message.encoded_body_len()?,
            Self::GuildInfoRequest(message) => message.encoded_body_len()?,
            Self::GuildRosterRequest(message) => message.encoded_body_len()?,
            Self::GuildPromote(message) => message.encoded_body_len()?,
            Self::GuildLeave(message) => message.encoded_body_len()?,
            Self::GuildRemove(message) => message.encoded_body_len()?,
            Self::GuildDisband(message) => message.encoded_body_len()?,
            Self::GuildLeader(message) => message.encoded_body_len()?,
            Self::GuildMotd(message) => message.encoded_body_len()?,
            Self::SaveGuildEmblemClient(message) => message.encoded_body_len()?,
            Self::GuildRank(message) => message.encoded_body_len()?,
            Self::GuildAddRank(message) => message.encoded_body_len()?,
            Self::GuildDelRank(message) => message.encoded_body_len()?,
            Self::GuildSetPublicNote(message) => message.encoded_body_len()?,
            Self::GuildSetOfficerNote(message) => message.encoded_body_len()?,
            Self::GuildInfoText(message) => message.encoded_body_len()?,
            Self::GuildPermissionsClient(message) => message.encoded_body_len()?,
            Self::GuildEventLogQueryClient(message) => message.encoded_body_len()?,
            Self::GuildBankerActivate(message) => message.encoded_body_len()?,
            Self::GuildBankQueryTab(message) => message.encoded_body_len()?,
            Self::GuildBankSwapItems(message) => message.encoded_body_len()?,
            Self::GuildBankBuyTab(message) => message.encoded_body_len()?,
            Self::GuildBankUpdateTab(message) => message.encoded_body_len()?,
            Self::GuildBankDepositMoney(message) => message.encoded_body_len()?,
            Self::GuildBankWithdrawMoney(message) => message.encoded_body_len()?,
            Self::GuildBankLogQueryClient(message) => message.encoded_body_len()?,
            Self::GuildBankMoneyWithdrawnClient(message) => message.encoded_body_len()?,
            Self::GuildBankTextQueryClient(message) => message.encoded_body_len()?,
            Self::SetGuildBankText(message) => message.encoded_body_len()?,
            Self::PetitionShowlist(message) => message.encoded_body_len()?,
            Self::PetitionBuy(message) => message.encoded_body_len()?,
            Self::PetitionShowSignatures(message) => message.encoded_body_len()?,
            Self::PetitionSign(message) => message.encoded_body_len()?,
            Self::PetitionDeclineClient(message) => message.encoded_body_len()?,
            Self::OfferPetition(message) => message.encoded_body_len()?,
            Self::TurnInPetition(message) => message.encoded_body_len()?,
            Self::PetitionQuery(message) => message.encoded_body_len()?,
            Self::TabardVendorActivateClient(message) => message.encoded_body_len()?,
            Self::PetitionRenameClient(message) => message.encoded_body_len()?,
            Self::PetNameQuery(message) => message.encoded_body_len()?,
            Self::PetSetAction(message) => message.encoded_body_len()?,
            Self::PetAction(message) => message.encoded_body_len()?,
            Self::PetAbandon(message) => message.encoded_body_len()?,
            Self::PetRename(message) => message.encoded_body_len()?,
            Self::PetCancelAura(message) => message.encoded_body_len()?,
            Self::ListStabledPetsClient(message) => message.encoded_body_len()?,
            Self::StablePet(message) => message.encoded_body_len()?,
            Self::UnstablePet(message) => message.encoded_body_len()?,
            Self::BuyStableSlot(message) => message.encoded_body_len()?,
            Self::StableSwapPet(message) => message.encoded_body_len()?,
            Self::RequestPetInfo(message) => message.encoded_body_len()?,
            Self::PetStopAttack(message) => message.encoded_body_len()?,
            Self::PetSpellAutocast(message) => message.encoded_body_len()?,
            Self::PetLearnTalent(message) => message.encoded_body_len()?,
            Self::DismissCritter(message) => message.encoded_body_len()?,
            Self::SetFactionAtwar(message) => message.encoded_body_len(),
            Self::SetFactionInactive(message) => message.encoded_body_len(),
            Self::SetWatchedFaction(message) => message.encoded_body_len(),
            Self::DeclineChannelInvite(message) => message.encoded_body_len()?,
            Self::Who(message) => message.encoded_body_len()?,
            Self::Whois(message) => message.encoded_body_len()?,
            Self::ContactList(message) => message.encoded_body_len(),
            Self::AddFriend(message) => message.encoded_body_len()?,
            Self::DeleteFriend(message) => message.encoded_body_len(),
            Self::SetContactNotes(message) => message.encoded_body_len()?,
            Self::AddIgnore(message) => message.encoded_body_len()?,
            Self::DeleteIgnore(message) => message.encoded_body_len(),
            Self::StandStateChange(message) => message.encoded_body_len(),
            Self::PlayedTime(message) => message.encoded_body_len(),
            Self::SetTitle(message) => message.encoded_body_len(),
            Self::SetPlayerDeclinedNames(message) => message.encoded_body_len()?,
            Self::GossipHello(message) => message.encoded_body_len(),
            Self::GossipSelectOption(message) => message.encoded_body_len()?,
            Self::QuestQuery(message) => message.encoded_body_len()?,
            Self::QuestgiverStatusQuery(message) => message.encoded_body_len()?,
            Self::QuestgiverHello(message) => message.encoded_body_len()?,
            Self::QuestgiverQueryQuest(message) => message.encoded_body_len()?,
            Self::QuestgiverAcceptQuest(message) => message.encoded_body_len()?,
            Self::QuestgiverCompleteQuest(message) => message.encoded_body_len()?,
            Self::QuestgiverRequestReward(message) => message.encoded_body_len()?,
            Self::QuestgiverChooseReward(message) => message.encoded_body_len()?,
            Self::QuestConfirmAccept(message) => message.encoded_body_len()?,
            Self::PushQuestToParty(message) => message.encoded_body_len()?,
            Self::QuestPoiQuery(message) => message.encoded_body_len()?,
            Self::QuestPushResultClient(message) => message.encoded_body_len()?,
            Self::QuestgiverStatusMultipleQuery(message) => message.encoded_body_len()?,
            Self::QueryQuestsCompleted(message) => message.encoded_body_len()?,
            Self::BattlefieldList(message) => message.encoded_body_len()?,
            Self::TogglePvp(message) => message.encoded_body_len()?,
            Self::BattlefieldStatus(message) => message.encoded_body_len()?,
            Self::BattlefieldPort(message) => message.encoded_body_len()?,
            Self::InspectHonorStatsClient(message) => message.encoded_body_len()?,
            Self::BattlegroundPlayerPositionsClient(message) => message.encoded_body_len()?,
            Self::PvpLogDataClient(message) => message.encoded_body_len()?,
            Self::LeaveBattlefield(message) => message.encoded_body_len()?,
            Self::AreaSpiritHealerQueue(message) => message.encoded_body_len()?,
            Self::BattlemasterHello(message) => message.encoded_body_len()?,
            Self::BattlemasterJoin(message) => message.encoded_body_len()?,
            Self::BattlemasterJoinArena(message) => message.encoded_body_len()?,
            Self::ReportPvpAfk(message) => message.encoded_body_len()?,
            Self::BattlefieldMgrEntryInviteResponse(message) => message.encoded_body_len()?,
            Self::BattlefieldMgrQueueInviteResponse(message) => message.encoded_body_len()?,
            Self::BattlefieldMgrQueueRequest(message) => message.encoded_body_len()?,
            Self::BattlefieldMgrExitRequest(message) => message.encoded_body_len()?,
            Self::ArenaTeamQuery(message) => message.encoded_body_len()?,
            Self::ArenaTeamRoster(message) => message.encoded_body_len()?,
            Self::ArenaTeamInvite(message) => message.encoded_body_len()?,
            Self::ArenaTeamAccept(message) => message.encoded_body_len()?,
            Self::ArenaTeamDecline(message) => message.encoded_body_len()?,
            Self::ArenaTeamLeave(message) => message.encoded_body_len()?,
            Self::ArenaTeamRemove(message) => message.encoded_body_len()?,
            Self::ArenaTeamDisband(message) => message.encoded_body_len()?,
            Self::ArenaTeamLeader(message) => message.encoded_body_len()?,
            Self::InspectArenaTeamsClient(message) => message.encoded_body_len()?,
            Self::CommentatorEnable(message) => message.encoded_body_len()?,
            Self::CommentatorGetMapInfo(message) => message.encoded_body_len()?,
            Self::CommentatorGetPlayerInfo(message) => message.encoded_body_len()?,
            Self::CommentatorEnterInstance(message) => message.encoded_body_len()?,
            Self::CommentatorExitInstance(message) => message.encoded_body_len()?,
            Self::CommentatorInstanceCommand(message) => message.encoded_body_len()?,
            Self::CommentatorSkirmishQueueCommand(message) => message.encoded_body_len()?,
            Self::LfgGetStatus(message) => message.encoded_body_len(),
            Self::LfgJoin(message) => message.encoded_body_len()?,
            Self::LfgLeave(message) => message.encoded_body_len(),
            Self::SearchLfgJoin(message) => message.encoded_body_len(),
            Self::SearchLfgLeave(message) => message.encoded_body_len(),
            Self::LfgProposalResult(message) => message.encoded_body_len(),
            Self::SetLfgComment(message) => message.encoded_body_len()?,
            Self::LfgSetRoles(message) => message.encoded_body_len(),
            Self::LfgSetBootVote(message) => message.encoded_body_len(),
            Self::LfdPlayerLockInfoRequest(message) => message.encoded_body_len(),
            Self::Bug(message) => message.encoded_body_len()?,
            Self::GmTicketUpdateText(message) => message.encoded_body_len()?,
            Self::GmTicketGetTicket(message) => message.encoded_body_len()?,
            Self::GmTicketDeleteTicket(message) => message.encoded_body_len()?,
            Self::GmTicketSystemStatus(message) => message.encoded_body_len()?,
            Self::GmSurveySubmit(message) => message.encoded_body_len()?,
            Self::Complain(message) => message.encoded_body_len()?,
            Self::CalendarGetCalendar(message) => message.encoded_body_len()?,
            Self::CalendarGetEvent(message) => message.encoded_body_len()?,
            Self::CalendarGuildFilter(message) => message.encoded_body_len()?,
            Self::CalendarArenaTeam(message) => message.encoded_body_len()?,
            Self::CalendarAddEvent(message) => message.encoded_body_len()?,
            Self::CalendarUpdateEvent(message) => message.encoded_body_len()?,
            Self::CalendarRemoveEvent(message) => message.encoded_body_len()?,
            Self::CalendarCopyEvent(message) => message.encoded_body_len()?,
            Self::CalendarEventInvite(message) => message.encoded_body_len()?,
            Self::CalendarEventRsvp(message) => message.encoded_body_len()?,
            Self::CalendarEventRemoveInvite(message) => message.encoded_body_len()?,
            Self::CalendarEventStatus(message) => message.encoded_body_len()?,
            Self::CalendarEventModeratorStatus(message) => message.encoded_body_len()?,
            Self::CalendarGetNumPending(message) => message.encoded_body_len()?,
            Self::CalendarEventSignup(message) => message.encoded_body_len()?,
            Self::CalendarComplain(message) => message.encoded_body_len(),
            Self::GmResponseResolve(message) => message.encoded_body_len(),
            Self::GmReportLag(message) => message.encoded_body_len(),
            Self::GrantLevel(message) => message.encoded_body_len()?,
            Self::AcceptLevelGrant(message) => message.encoded_body_len()?,
            Self::MinigameMove(message) => message.encoded_body_len(),
            Self::PlayDance(message) => message.encoded_body_len(),
            Self::StopDance(message) => message.encoded_body_len(),
            Self::SyncDance(message) => message.encoded_body_len(),
            Self::DanceQuery(message) => message.encoded_body_len(),
            Self::SetAllowLowLevelRaid1(message) => message.encoded_body_len()?,
            Self::SetAllowLowLevelRaid2(message) => message.encoded_body_len()?,
            Self::RedirectionFailed(message) => message.encoded_body_len()?,
            Self::SuspendCommsAck(message) => message.encoded_body_len()?,
            Self::RedirectionAuthProof(message) => message.encoded_body_len()?,
            Self::WorldTeleport(message) => message.encoded_body_len()?,
            Self::TeleportToUnit(message) => message.encoded_body_len()?,
            Self::MoveTeleportCheat(message) => message.encoded_body_len()?,
            Self::MoveTeleportAck(message) => message.encoded_body_len()?,
            Self::MoveWorldportAck(message) => message.encoded_body_len()?,
            Self::BinderActivate(message) => message.encoded_body_len()?,
            Self::LfgTeleport(message) => message.encoded_body_len()?,
            Self::MoveStartForward(message) => message.encoded_body_len()?,
            Self::MoveStop(message) => message.encoded_body_len()?,
            Self::MoveStartStrafeLeft(message) => message.encoded_body_len()?,
            Self::MoveStartStrafeRight(message) => message.encoded_body_len()?,
            Self::MoveStopStrafe(message) => message.encoded_body_len()?,
            Self::MoveJump(message) => message.encoded_body_len()?,
            Self::MoveStartTurnLeft(message) => message.encoded_body_len()?,
            Self::MoveStartTurnRight(message) => message.encoded_body_len()?,
            Self::MoveStopTurn(message) => message.encoded_body_len()?,
            Self::MoveStartPitchUp(message) => message.encoded_body_len()?,
            Self::MoveStartPitchDown(message) => message.encoded_body_len()?,
            Self::MoveStopPitch(message) => message.encoded_body_len()?,
            Self::MoveSetRunMode(message) => message.encoded_body_len()?,
            Self::MoveSetWalkMode(message) => message.encoded_body_len()?,
            Self::MoveFallLand(message) => message.encoded_body_len()?,
            Self::MoveStartSwim(message) => message.encoded_body_len()?,
            Self::MoveStopSwim(message) => message.encoded_body_len()?,
            Self::MoveSetFacing(message) => message.encoded_body_len()?,
            Self::MoveSetPitch(message) => message.encoded_body_len()?,
            Self::MoveHeartbeat(message) => message.encoded_body_len()?,
            Self::MoveStartAscend(message) => message.encoded_body_len()?,
            Self::MoveStopAscend(message) => message.encoded_body_len()?,
            Self::MoveStartDescend(message) => message.encoded_body_len()?,
            Self::QueryInspectAchievements(message) => message.encoded_body_len()?,
            Self::TutorialFlag(message) => message.encoded_body_len()?,
            Self::TutorialClear(message) => message.encoded_body_len()?,
            Self::TutorialReset(message) => message.encoded_body_len()?,
            Self::SetActionButton(message) => message.encoded_body_len()?,
            Self::SetSelection(message) => message.encoded_body_len()?,
            Self::DeleteEquipmentSet(message) => message.encoded_body_len()?,
            Self::RepopRequest(message) => message.encoded_body_len()?,
            Self::SetSheathed(message) => message.encoded_body_len()?,
            Self::ZoneUpdate(message) => message.encoded_body_len()?,
            Self::RequestAccountData(message) => message.encoded_body_len()?,
            Self::SetActionbarToggles(message) => message.encoded_body_len()?,
            Self::ReadyForAccountDataTimes(message) => message.encoded_body_len()?,
            Self::WardenData(message) => message.encoded_body_len()?,
            Self::OpeningCinematic(message) => message.encoded_body_len()?,
            Self::NextCinematicCamera(message) => message.encoded_body_len()?,
            Self::CompleteCinematic(message) => message.encoded_body_len()?,
            Self::ChangePlayerDifficulty(message) => message.encoded_body_len()?,
            Self::SetDungeonDifficulty(message) => message.encoded_body_len()?,
        };
        Ok(Some(body_length))
    }

    /// Encodes this owned message as body bytes, excluding opcode and frame header.
    ///
    /// # Errors
    /// Returns payload errors or [`FrameError::ClientFrameTooLarge`].
    #[expect(
        clippy::too_many_lines,
        reason = "static enum match delegates encoding to canonical owner codecs"
    )]
    #[must_use = "handle world body encoding errors"]
    pub fn encode_body(
        self,
        compression_level: ZlibCompressionLevel,
    ) -> Result<Vec<u8>, DispatchError> {
        if let Some(body_length) = self.encoded_body_len()? {
            validate_client_body_length(body_length)?;
        }
        match self {
            Self::PlayerLogout(message) => Ok(message.encode_body()?),
            Self::LogoutRequest(message) => Ok(message.encode_body()?),
            Self::LogoutCancel(message) => Ok(message.encode_body()?),
            Self::Ping(message) => Ok(message.encode_body()?),
            Self::TimeSyncResponse(message) => Ok(message.encode_body()?),
            Self::KeepAlive(message) => Ok(message.encode_body()?),
            Self::CompleteMovie(message) => Ok(message.encode_body()?),
            Self::MovementEvent(message) => Ok(message.encode_body()?),
            Self::CharmPortCheat(message) => Ok(message.encode_body()?),
            Self::MoveSetRawPosition(message) => Ok(message.encode_body()?),
            Self::CounterAck(message) => Ok(message.encode_body()?),
            Self::ScalarAck(message) => Ok(message.encode_body()?),
            Self::ForcePitchRateChangeAck(message) => Ok(message.encode_body()?),
            Self::MoveTimeSkipped(message) => Ok(message.encode_body()?),
            Self::MoveSplineDone(message) => Ok(message.encode_body()?),
            Self::MountSpecialAnimation(message) => Ok(message.encode_body()?),
            Self::TaxiNodeStatusQuery(message) => Ok(message.encode_body()?),
            Self::TaxiAvailableNodesQuery(message) => Ok(message.encode_body()?),
            Self::ActivateTaxi(message) => Ok(message.encode_body()?),
            Self::ActivateTaxiExpress(message) => Ok(message.encode_body()?),
            Self::CancelMountAura(message) => Ok(message.encode_body()?),
            Self::SetTaxiBenchmarkMode(message) => Ok(message.encode_body()?),
            Self::EnableTaxi(message) => Ok(message.encode_body()?),
            Self::DismissControlledVehicle(message) => Ok(message.encode_body()?),
            Self::RequestVehicleExit(message) => Ok(message.encode_body()?),
            Self::RequestVehiclePrevSeat(message) => Ok(message.encode_body()?),
            Self::RequestVehicleNextSeat(message) => Ok(message.encode_body()?),
            Self::RequestVehicleSwitchSeat(message) => Ok(message.encode_body()?),
            Self::ChangeSeatsOnControlledVehicle(message) => Ok(message.encode_body()?),
            Self::PlayerVehicleEnter(message) => Ok(message.encode_body()?),
            Self::ControllerEjectPassenger(message) => Ok(message.encode_body()?),
            Self::AttackSwing(message) => Ok(message.encode_body()?),
            Self::AttackStop(message) => Ok(message.encode_body()?),
            Self::DuelAccepted(message) => Ok(message.encode_body()?),
            Self::DuelCancelled(message) => Ok(message.encode_body()?),
            Self::QuestlogRemoveQuest(message) => Ok(message.encode_body()?),
            Self::AuctionRemoveItem(message) => Ok(message.encode_body()?),
            Self::SetActiveMover(message) => Ok(message.encode_body()?),
            Self::RemoveGlyph(message) => Ok(message.encode_body()?),
            Self::GameObjectUse(message) => Ok(message.encode_body()?),
            Self::AreaTrigger(message) => Ok(message.encode_body()?),
            Self::GameObjectReportUse(message) => Ok(message.encode_body()?),
            Self::BotDetected2(message) => Ok(message.encode_body()?),
            Self::BotDetected(message) => Ok(message.encode_body()?),
            Self::AuthSession(message) => {
                let body = message.prepare_body(compression_level)?.into_bytes();
                validate_client_body_length(body.len())?;
                Ok(body)
            }
            Self::QueryInspectAchievements(message) => Ok(message.encode_body()?),
            Self::TutorialFlag(message) => Ok(message.encode_body()?),
            Self::TutorialClear(message) => Ok(message.encode_body()?),
            Self::TutorialReset(message) => Ok(message.encode_body()?),
            Self::SetActionButton(message) => Ok(message.encode_body()?),
            Self::SetSelection(message) => Ok(message.encode_body()?),
            Self::DeleteEquipmentSet(message) => Ok(message.encode_body()?),
            Self::RepopRequest(message) => Ok(message.encode_body()?),
            Self::SetSheathed(message) => Ok(message.encode_body()?),
            Self::ZoneUpdate(message) => Ok(message.encode_body()?),
            Self::RequestAccountData(message) => Ok(message.encode_body()?),
            Self::UpdateAccountData(message) => {
                let body = message.prepare_body(compression_level)?.into_bytes();
                validate_client_body_length(body.len())?;
                Ok(body)
            }
            Self::SetActionbarToggles(message) => Ok(message.encode_body()?),
            Self::ReadyForAccountDataTimes(message) => Ok(message.encode_body()?),
            Self::WardenData(message) => Ok(message.encode_body()?),
            Self::OpeningCinematic(message) => Ok(message.encode_body()?),
            Self::NextCinematicCamera(message) => Ok(message.encode_body()?),
            Self::CompleteCinematic(message) => Ok(message.encode_body()?),
            Self::ChangePlayerDifficulty(message) => Ok(message.encode_body()?),
            Self::SetDungeonDifficulty(message) => Ok(message.encode_body()?),
            Self::GetMailList(message) => Ok(message.encode_body()?),
            Self::MailMarkAsRead(message) => Ok(message.encode_body()?),
            Self::MailTakeMoney(message) => Ok(message.encode_body()?),
            Self::MailTakeItem(message) => Ok(message.encode_body()?),
            Self::MailDelete(message) => Ok(message.encode_body()?),
            Self::MailCreateTextItem(message) => Ok(message.encode_body()?),
            Self::SendMail(message) => Ok(message.encode_body()?),
            Self::QueryNextMailTime(message) => Ok(message.encode_body()?),
            Self::MailReturnToSender(message) => Ok(message.encode_body()?),
            Self::CharCreate(message) => Ok(message.encode_body()?),
            Self::CharEnum(message) => Ok(message.encode_body()?),
            Self::CharDelete(message) => Ok(message.encode_body()?),
            Self::PlayerLogin(message) => Ok(message.encode_body()?),
            Self::CharRename(message) => Ok(message.encode_body()?),
            Self::AlterAppearance(message) => Ok(message.encode_body()?),
            Self::RealmSplit(message) => Ok(message.encode_body()?),
            Self::CharCustomize(message) => Ok(message.encode_body()?),
            Self::CharFactionChange(message) => Ok(message.encode_body()?),
            Self::CharRaceChange(message) => Ok(message.encode_body()?),
            Self::AreaSpiritHealerQuery(message) => Ok(message.encode_body()?),
            Self::CorpseMapPositionQuery(message) => Ok(message.encode_body()?),
            Self::CorpseQuery(message) => Ok(message.encode_body()?),
            Self::CreatureQuery(message) => Ok(message.encode_body()?),
            Self::GameobjectQuery(message) => Ok(message.encode_body()?),
            Self::ItemNameQuery(message) => Ok(message.encode_body()?),
            Self::ItemQuerySingle(message) => Ok(message.encode_body()?),
            Self::ItemTextQuery(message) => Ok(message.encode_body()?),
            Self::NameQuery(message) => Ok(message.encode_body()?),
            Self::NpcTextQuery(message) => Ok(message.encode_body()?),
            Self::PageTextQuery(message) => Ok(message.encode_body()?),
            Self::QueryTime(message) => Ok(message.encode_body()?),
            Self::WorldStateUiTimerUpdate(message) => Ok(message.encode_body()?),
            Self::ResurrectResponse(message) => Ok(message.encode_body()?),
            Self::ReclaimCorpse(message) => Ok(message.encode_body()?),
            Self::SpiritHealerActivate(message) => Ok(message.encode_body()?),
            Self::SelfRes(message) => Ok(message.encode_body()?),
            Self::HearthAndResurrect(message) => Ok(message.encode_body()?),
            Self::CastSpell(message) => Ok(message.encode_body()?),
            Self::CancelCast(message) => Ok(message.encode_body()?),
            Self::CancelChanneling(message) => Ok(message.encode_body()?),
            Self::PetCastSpell(message) => Ok(message.encode_body()?),
            Self::SpellClick(message) => Ok(message.encode_body()?),
            Self::UpdateMissileTrajectory(message) => Ok(message.encode_body()?),
            Self::UpdateProjectilePosition(message) => Ok(message.encode_body()?),
            Self::CancelAura(message) => Ok(message.encode_body()?),
            Self::CancelAutoRepeatSpell(message) => Ok(message.encode_body()?),
            Self::FarSight(message) => Ok(message.encode_body()?),
            Self::CancelGrowthAura(message) => Ok(message.encode_body()?),
            Self::SummonResponse(message) => Ok(message.encode_body()?),
            Self::CancelTempEnchantment(message) => Ok(message.encode_body()?),
            Self::GetMirrorimageData(message) => Ok(message.encode_body()?),
            Self::TotemDestroyed(message) => Ok(message.encode_body()?),
            Self::UnlearnSkill(message) => Ok(message.encode_body()?),
            Self::SkillBuyStep(message) => Ok(message.encode_body()?),
            Self::SkillBuyRank(message) => Ok(message.encode_body()?),
            Self::LearnTalent(message) => Ok(message.encode_body()?),
            Self::TalentWipeConfirm(message) => Ok(message.encode_body()?),
            Self::LearnPreviewTalents(message) => Ok(message.encode_body()?),
            Self::LearnPreviewTalentsPet(message) => Ok(message.encode_body()?),
            Self::UseItem(message) => Ok(message.encode_body()?),
            Self::OpenItem(message) => Ok(message.encode_body()?),
            Self::ReadItem(message) => Ok(message.encode_body()?),
            Self::AutoStoreGroundItem(message) => Ok(message.encode_body()?),
            Self::AutoEquipItem(message) => Ok(message.encode_body()?),
            Self::AutoStoreBagItem(message) => Ok(message.encode_body()?),
            Self::SwapItem(message) => Ok(message.encode_body()?),
            Self::SwapInvItem(message) => Ok(message.encode_body()?),
            Self::SplitItem(message) => Ok(message.encode_body()?),
            Self::AutoEquipItemSlot(message) => Ok(message.encode_body()?),
            Self::DestroyItem(message) => Ok(message.encode_body()?),
            Self::Inspect(message) => Ok(message.encode_body()?),
            Self::SetAmmo(message) => Ok(message.encode_body()?),
            Self::SocketGems(message) => Ok(message.encode_body()?),
            Self::WrapItem(message) => Ok(message.encode_body()?),
            Self::ToggleHelm(message) => Ok(message.encode_body()?),
            Self::ToggleCloak(message) => Ok(message.encode_body()?),
            Self::ItemRefundInfo(message) => Ok(message.encode_body()?),
            Self::ItemRefund(message) => Ok(message.encode_body()?),
            Self::EquipmentSetSave(message) => Ok(message.encode_body()?),
            Self::EquipmentSetUse(message) => Ok(message.encode_body()?),
            Self::ListInventory(message) => Ok(message.encode_body()?),
            Self::SellItem(message) => Ok(message.encode_body()?),
            Self::BuyItem(message) => Ok(message.encode_body()?),
            Self::BuyItemInSlot(message) => Ok(message.encode_body()?),
            Self::TrainerList(message) => Ok(message.encode_body()?),
            Self::TrainerBuySpell(message) => Ok(message.encode_body()?),
            Self::BankerActivate(message) => Ok(message.encode_body()?),
            Self::BuyBankSlot(message) => Ok(message.encode_body()?),
            Self::AuctionSellItem(message) => Ok(message.encode_body()?),
            Self::AutostoreBankItem(message) => Ok(message.encode_body()?),
            Self::AutobankItem(message) => Ok(message.encode_body()?),
            Self::BuybackItem(message) => Ok(message.encode_body()?),
            Self::RepairItem(message) => Ok(message.encode_body()?),
            Self::AutostoreLootItem(message) => Ok(message.encode_body()?),
            Self::StoreLootInSlot(message) => Ok(message.encode_body()?),
            Self::Loot(message) => Ok(message.encode_body()?),
            Self::LootMoney(message) => Ok(message.encode_body()?),
            Self::LootRelease(message) => Ok(message.encode_body()?),
            Self::RandomRollClient(message) => Ok(message.encode_body()?),
            Self::LootRoll(message) => Ok(message.encode_body()?),
            Self::LootMasterGive(message) => Ok(message.encode_body()?),
            Self::OptOutOfLoot(message) => Ok(message.encode_body()?),
            Self::InitiateTrade(message) => Ok(message.encode_body()?),
            Self::BeginTrade(message) => Ok(message.encode_body()?),
            Self::BusyTrade(message) => Ok(message.encode_body()?),
            Self::IgnoreTrade(message) => Ok(message.encode_body()?),
            Self::AcceptTrade(message) => Ok(message.encode_body()?),
            Self::UnacceptTrade(message) => Ok(message.encode_body()?),
            Self::CancelTrade(message) => Ok(message.encode_body()?),
            Self::SetTradeItem(message) => Ok(message.encode_body()?),
            Self::ClearTradeItem(message) => Ok(message.encode_body()?),
            Self::SetTradeGold(message) => Ok(message.encode_body()?),
            Self::AuctionHello(message) => Ok(message.encode_body()?),
            Self::AuctionListItems(message) => Ok(message.encode_body()?),
            Self::AuctionListOwnerItems(message) => Ok(message.encode_body()?),
            Self::AuctionPlaceBid(message) => Ok(message.encode_body()?),
            Self::AuctionListBidderItems(message) => Ok(message.encode_body()?),
            Self::AuctionListPendingSales(message) => Ok(message.encode_body()?),
            Self::GroupInvite(message) => Ok(message.encode_body()?),
            Self::GroupAccept(message) => Ok(message.encode_body()?),
            Self::GroupDecline(message) => Ok(message.encode_body()?),
            Self::GroupUninviteGuid(message) => Ok(message.encode_body()?),
            Self::GroupSetLeader(message) => Ok(message.encode_body()?),
            Self::LootMethod(message) => Ok(message.encode_body()?),
            Self::GroupDisband(message) => Ok(message.encode_body()?),
            Self::InstanceLockResponse(message) => Ok(message.encode_body()?),
            Self::MinimapPingClient(message) => Ok(message.encode_body()?),
            Self::GroupChangeSubGroup(message) => Ok(message.encode_body()?),
            Self::RequestPartyMemberStats(message) => Ok(message.encode_body()?),
            Self::GroupSwapSubGroup(message) => Ok(message.encode_body()?),
            Self::GroupRaidConvert(message) => Ok(message.encode_body()?),
            Self::GroupAssistantLeader(message) => Ok(message.encode_body()?),
            Self::SetSavedInstanceExtend(message) => Ok(message.encode_body()?),
            Self::RequestRaidInfo(message) => Ok(message.encode_body()?),
            Self::ResetInstances(message) => Ok(message.encode_body()?),
            Self::RaidTargetUpdateClient(message) => Ok(message.encode_body()?),
            Self::RaidReadyCheckClient(message) => Ok(message.encode_body()?),
            Self::LfdPartyLockInfoRequest(message) => Ok(message.encode_body()?),
            Self::PartyAssignment(message) => Ok(message.encode_body()?),
            Self::PartySilence(message) => Ok(message.encode_body()?),
            Self::PartyUnsilence(message) => Ok(message.encode_body()?),
            Self::RaidReadyCheckFinishedClient(message) => Ok(message.encode_body()?),
            Self::SetRaidDifficultyClient(message) => Ok(message.encode_body()?),
            Self::GuildDemote(message) => Ok(message.encode_body()?),
            Self::MessageChat(message) => Ok(message.encode_body()?),
            Self::JoinChannel(message) => Ok(message.encode_body()?),
            Self::LeaveChannel(message) => Ok(message.encode_body()?),
            Self::Emote(message) => Ok(message.encode_body()?),
            Self::TextEmote(message) => Ok(message.encode_body()?),
            Self::ChatIgnored(message) => Ok(message.encode_body()?),
            Self::ChatFiltered(message) => Ok(message.encode_body()?),
            Self::ChannelList(message) => Ok(message.encode_body()?),
            Self::ChannelPassword(message) => Ok(message.encode_body()?),
            Self::ChannelSetOwner(message) => Ok(message.encode_body()?),
            Self::ChannelOwner(message) => Ok(message.encode_body()?),
            Self::ChannelModerator(message) => Ok(message.encode_body()?),
            Self::ChannelUnmoderator(message) => Ok(message.encode_body()?),
            Self::ChannelMute(message) => Ok(message.encode_body()?),
            Self::ChannelUnmute(message) => Ok(message.encode_body()?),
            Self::ChannelInvite(message) => Ok(message.encode_body()?),
            Self::ChannelKick(message) => Ok(message.encode_body()?),
            Self::ChannelBan(message) => Ok(message.encode_body()?),
            Self::ChannelUnban(message) => Ok(message.encode_body()?),
            Self::ChannelAnnouncements(message) => Ok(message.encode_body()?),
            Self::VoiceSessionEnable(message) => Ok(message.encode_body()?),
            Self::ChannelSilenceVoice(message) => Ok(message.encode_body()?),
            Self::ChannelSilenceAll(message) => Ok(message.encode_body()?),
            Self::ChannelUnsilenceVoice(message) => Ok(message.encode_body()?),
            Self::ChannelUnsilenceAll(message) => Ok(message.encode_body()?),
            Self::ChannelDisplayList(message) => Ok(message.encode_body()?),
            Self::SetActiveVoiceChannel(message) => Ok(message.encode_body()?),
            Self::ChannelVoiceOn(message) => Ok(message.encode_body()?),
            Self::ChannelVoiceOff(message) => Ok(message.encode_body()?),
            Self::AddVoiceIgnore(message) => Ok(message.encode_body()?),
            Self::DeleteVoiceIgnore(message) => Ok(message.encode_body()?),
            Self::SetChannelWatch(message) => Ok(message.encode_body()?),
            Self::ClearChannelWatch(message) => Ok(message.encode_body()?),
            Self::GuildQuery(message) => Ok(message.encode_body()?),
            Self::GuildInvite(message) => Ok(message.encode_body()?),
            Self::GuildAccept(message) => Ok(message.encode_body()?),
            Self::GuildDecline(message) => Ok(message.encode_body()?),
            Self::GuildInfoRequest(message) => Ok(message.encode_body()?),
            Self::GuildRosterRequest(message) => Ok(message.encode_body()?),
            Self::GuildPromote(message) => Ok(message.encode_body()?),
            Self::GuildLeave(message) => Ok(message.encode_body()?),
            Self::GuildRemove(message) => Ok(message.encode_body()?),
            Self::GuildDisband(message) => Ok(message.encode_body()?),
            Self::GuildLeader(message) => Ok(message.encode_body()?),
            Self::GuildMotd(message) => Ok(message.encode_body()?),
            Self::SaveGuildEmblemClient(message) => Ok(message.encode_body()?),
            Self::GuildRank(message) => Ok(message.encode_body()?),
            Self::GuildAddRank(message) => Ok(message.encode_body()?),
            Self::GuildDelRank(message) => Ok(message.encode_body()?),
            Self::GuildSetPublicNote(message) => Ok(message.encode_body()?),
            Self::GuildSetOfficerNote(message) => Ok(message.encode_body()?),
            Self::GuildInfoText(message) => Ok(message.encode_body()?),
            Self::GuildPermissionsClient(message) => Ok(message.encode_body()?),
            Self::GuildEventLogQueryClient(message) => Ok(message.encode_body()?),
            Self::GuildBankerActivate(message) => Ok(message.encode_body()?),
            Self::GuildBankQueryTab(message) => Ok(message.encode_body()?),
            Self::GuildBankSwapItems(message) => Ok(message.encode_body()?),
            Self::GuildBankBuyTab(message) => Ok(message.encode_body()?),
            Self::GuildBankUpdateTab(message) => Ok(message.encode_body()?),
            Self::GuildBankDepositMoney(message) => Ok(message.encode_body()?),
            Self::GuildBankWithdrawMoney(message) => Ok(message.encode_body()?),
            Self::GuildBankLogQueryClient(message) => Ok(message.encode_body()?),
            Self::GuildBankMoneyWithdrawnClient(message) => Ok(message.encode_body()?),
            Self::GuildBankTextQueryClient(message) => Ok(message.encode_body()?),
            Self::SetGuildBankText(message) => Ok(message.encode_body()?),
            Self::PetitionShowlist(message) => Ok(message.encode_body()?),
            Self::PetitionBuy(message) => Ok(message.encode_body()?),
            Self::PetitionShowSignatures(message) => Ok(message.encode_body()?),
            Self::PetitionSign(message) => Ok(message.encode_body()?),
            Self::PetitionDeclineClient(message) => Ok(message.encode_body()?),
            Self::OfferPetition(message) => Ok(message.encode_body()?),
            Self::TurnInPetition(message) => Ok(message.encode_body()?),
            Self::PetitionQuery(message) => Ok(message.encode_body()?),
            Self::TabardVendorActivateClient(message) => Ok(message.encode_body()?),
            Self::PetitionRenameClient(message) => Ok(message.encode_body()?),
            Self::PetNameQuery(message) => Ok(message.encode_body()?),
            Self::PetSetAction(message) => Ok(message.encode_body()?),
            Self::PetAction(message) => Ok(message.encode_body()?),
            Self::PetAbandon(message) => Ok(message.encode_body()?),
            Self::PetRename(message) => Ok(message.encode_body()?),
            Self::PetCancelAura(message) => Ok(message.encode_body()?),
            Self::ListStabledPetsClient(message) => Ok(message.encode_body()?),
            Self::StablePet(message) => Ok(message.encode_body()?),
            Self::UnstablePet(message) => Ok(message.encode_body()?),
            Self::BuyStableSlot(message) => Ok(message.encode_body()?),
            Self::StableSwapPet(message) => Ok(message.encode_body()?),
            Self::RequestPetInfo(message) => Ok(message.encode_body()?),
            Self::PetStopAttack(message) => Ok(message.encode_body()?),
            Self::PetSpellAutocast(message) => Ok(message.encode_body()?),
            Self::PetLearnTalent(message) => Ok(message.encode_body()?),
            Self::DismissCritter(message) => Ok(message.encode_body()?),
            Self::SetFactionAtwar(message) => Ok(message.encode_body()?),
            Self::SetFactionInactive(message) => Ok(message.encode_body()?),
            Self::SetWatchedFaction(message) => Ok(message.encode_body()?),
            Self::DeclineChannelInvite(message) => Ok(message.encode_body()?),
            Self::Who(message) => Ok(message.encode_body()?),
            Self::Whois(message) => Ok(message.encode_body()?),
            Self::ContactList(message) => Ok(message.encode_body()?),
            Self::AddFriend(message) => Ok(message.encode_body()?),
            Self::DeleteFriend(message) => Ok(message.encode_body()?),
            Self::SetContactNotes(message) => Ok(message.encode_body()?),
            Self::AddIgnore(message) => Ok(message.encode_body()?),
            Self::DeleteIgnore(message) => Ok(message.encode_body()?),
            Self::StandStateChange(message) => Ok(message.encode_body()?),
            Self::PlayedTime(message) => Ok(message.encode_body()?),
            Self::SetTitle(message) => Ok(message.encode_body()?),
            Self::SetPlayerDeclinedNames(message) => Ok(message.encode_body()?),
            Self::GossipHello(message) => Ok(message.encode_body()?),
            Self::GossipSelectOption(message) => Ok(message.encode_body()?),
            Self::QuestQuery(message) => Ok(message.encode_body()?),
            Self::QuestgiverStatusQuery(message) => Ok(message.encode_body()?),
            Self::QuestgiverHello(message) => Ok(message.encode_body()?),
            Self::QuestgiverQueryQuest(message) => Ok(message.encode_body()?),
            Self::QuestgiverAcceptQuest(message) => Ok(message.encode_body()?),
            Self::QuestgiverCompleteQuest(message) => Ok(message.encode_body()?),
            Self::QuestgiverRequestReward(message) => Ok(message.encode_body()?),
            Self::QuestgiverChooseReward(message) => Ok(message.encode_body()?),
            Self::QuestConfirmAccept(message) => Ok(message.encode_body()?),
            Self::PushQuestToParty(message) => Ok(message.encode_body()?),
            Self::QuestPoiQuery(message) => Ok(message.encode_body()?),
            Self::QuestPushResultClient(message) => Ok(message.encode_body()?),
            Self::QuestgiverStatusMultipleQuery(message) => Ok(message.encode_body()?),
            Self::QueryQuestsCompleted(message) => Ok(message.encode_body()?),
            Self::BattlefieldList(message) => Ok(message.encode_body()?),
            Self::TogglePvp(message) => Ok(message.encode_body()?),
            Self::BattlefieldStatus(message) => Ok(message.encode_body()?),
            Self::BattlefieldPort(message) => Ok(message.encode_body()?),
            Self::InspectHonorStatsClient(message) => Ok(message.encode_body()?),
            Self::BattlegroundPlayerPositionsClient(message) => Ok(message.encode_body()?),
            Self::PvpLogDataClient(message) => Ok(message.encode_body()?),
            Self::LeaveBattlefield(message) => Ok(message.encode_body()?),
            Self::AreaSpiritHealerQueue(message) => Ok(message.encode_body()?),
            Self::BattlemasterHello(message) => Ok(message.encode_body()?),
            Self::BattlemasterJoin(message) => Ok(message.encode_body()?),
            Self::BattlemasterJoinArena(message) => Ok(message.encode_body()?),
            Self::ReportPvpAfk(message) => Ok(message.encode_body()?),
            Self::BattlefieldMgrEntryInviteResponse(message) => Ok(message.encode_body()?),
            Self::BattlefieldMgrQueueInviteResponse(message) => Ok(message.encode_body()?),
            Self::BattlefieldMgrQueueRequest(message) => Ok(message.encode_body()?),
            Self::BattlefieldMgrExitRequest(message) => Ok(message.encode_body()?),
            Self::ArenaTeamQuery(message) => Ok(message.encode_body()?),
            Self::ArenaTeamRoster(message) => Ok(message.encode_body()?),
            Self::ArenaTeamInvite(message) => Ok(message.encode_body()?),
            Self::ArenaTeamAccept(message) => Ok(message.encode_body()?),
            Self::ArenaTeamDecline(message) => Ok(message.encode_body()?),
            Self::ArenaTeamLeave(message) => Ok(message.encode_body()?),
            Self::ArenaTeamRemove(message) => Ok(message.encode_body()?),
            Self::ArenaTeamDisband(message) => Ok(message.encode_body()?),
            Self::ArenaTeamLeader(message) => Ok(message.encode_body()?),
            Self::InspectArenaTeamsClient(message) => Ok(message.encode_body()?),
            Self::CommentatorEnable(message) => Ok(message.encode_body()?),
            Self::CommentatorGetMapInfo(message) => Ok(message.encode_body()?),
            Self::CommentatorGetPlayerInfo(message) => Ok(message.encode_body()?),
            Self::CommentatorEnterInstance(message) => Ok(message.encode_body()?),
            Self::CommentatorExitInstance(message) => Ok(message.encode_body()?),
            Self::CommentatorInstanceCommand(message) => Ok(message.encode_body()?),
            Self::CommentatorSkirmishQueueCommand(message) => Ok(message.encode_body()?),
            Self::LfgGetStatus(message) => Ok(message.encode_body()?),
            Self::LfgJoin(message) => Ok(message.encode_body()?),
            Self::LfgLeave(message) => Ok(message.encode_body()?),
            Self::SearchLfgJoin(message) => Ok(message.encode_body()?),
            Self::SearchLfgLeave(message) => Ok(message.encode_body()?),
            Self::LfgProposalResult(message) => Ok(message.encode_body()?),
            Self::SetLfgComment(message) => Ok(message.encode_body()?),
            Self::LfgSetRoles(message) => Ok(message.encode_body()?),
            Self::LfgSetBootVote(message) => Ok(message.encode_body()?),
            Self::LfdPlayerLockInfoRequest(message) => Ok(message.encode_body()?),
            Self::Bug(message) => Ok(message.encode_body()?),
            Self::GmTicketCreate(message) => {
                let body = message.prepare_body(compression_level)?.into_bytes();
                validate_client_body_length(body.len())?;
                Ok(body)
            }
            Self::GmTicketUpdateText(message) => Ok(message.encode_body()?),
            Self::GmTicketGetTicket(message) => Ok(message.encode_body()?),
            Self::GmTicketDeleteTicket(message) => Ok(message.encode_body()?),
            Self::GmTicketSystemStatus(message) => Ok(message.encode_body()?),
            Self::GmSurveySubmit(message) => Ok(message.encode_body()?),
            Self::Complain(message) => Ok(message.encode_body()?),
            Self::CalendarGetCalendar(message) => Ok(message.encode_body()?),
            Self::CalendarGetEvent(message) => Ok(message.encode_body()?),
            Self::CalendarGuildFilter(message) => Ok(message.encode_body()?),
            Self::CalendarArenaTeam(message) => Ok(message.encode_body()?),
            Self::CalendarAddEvent(message) => Ok(message.encode_body()?),
            Self::CalendarUpdateEvent(message) => Ok(message.encode_body()?),
            Self::CalendarRemoveEvent(message) => Ok(message.encode_body()?),
            Self::CalendarCopyEvent(message) => Ok(message.encode_body()?),
            Self::CalendarEventInvite(message) => Ok(message.encode_body()?),
            Self::CalendarEventRsvp(message) => Ok(message.encode_body()?),
            Self::CalendarEventRemoveInvite(message) => Ok(message.encode_body()?),
            Self::CalendarEventStatus(message) => Ok(message.encode_body()?),
            Self::CalendarEventModeratorStatus(message) => Ok(message.encode_body()?),
            Self::CalendarGetNumPending(message) => Ok(message.encode_body()?),
            Self::CalendarEventSignup(message) => Ok(message.encode_body()?),
            Self::CalendarComplain(message) => Ok(message.encode_body()?),
            Self::GmResponseResolve(message) => Ok(message.encode_body()?),
            Self::GmReportLag(message) => Ok(message.encode_body()?),
            Self::GrantLevel(message) => Ok(message.encode_body()?),
            Self::AcceptLevelGrant(message) => Ok(message.encode_body()?),
            Self::MinigameMove(message) => Ok(message.encode_body()?),
            Self::PlayDance(message) => Ok(message.encode_body()?),
            Self::StopDance(message) => Ok(message.encode_body()?),
            Self::SyncDance(message) => Ok(message.encode_body()?),
            Self::DanceQuery(message) => Ok(message.encode_body()?),
            Self::SetAllowLowLevelRaid1(message) => Ok(message.encode_body()?),
            Self::SetAllowLowLevelRaid2(message) => Ok(message.encode_body()?),
            Self::RedirectionFailed(message) => Ok(message.encode_body()?),
            Self::SuspendCommsAck(message) => Ok(message.encode_body()?),
            Self::RedirectionAuthProof(message) => Ok(message.encode_body()?),
            Self::WorldTeleport(message) => Ok(message.encode_body()?),
            Self::TeleportToUnit(message) => Ok(message.encode_body()?),
            Self::MoveTeleportCheat(message) => Ok(message.encode_body()?),
            Self::MoveTeleportAck(message) => Ok(message.encode_body()?),
            Self::MoveWorldportAck(message) => Ok(message.encode_body()?),
            Self::BinderActivate(message) => Ok(message.encode_body()?),
            Self::LfgTeleport(message) => Ok(message.encode_body()?),
            Self::MoveStartForward(message) => Ok(message.encode_body()?),
            Self::MoveStop(message) => Ok(message.encode_body()?),
            Self::MoveStartStrafeLeft(message) => Ok(message.encode_body()?),
            Self::MoveStartStrafeRight(message) => Ok(message.encode_body()?),
            Self::MoveStopStrafe(message) => Ok(message.encode_body()?),
            Self::MoveJump(message) => Ok(message.encode_body()?),
            Self::MoveStartTurnLeft(message) => Ok(message.encode_body()?),
            Self::MoveStartTurnRight(message) => Ok(message.encode_body()?),
            Self::MoveStopTurn(message) => Ok(message.encode_body()?),
            Self::MoveStartPitchUp(message) => Ok(message.encode_body()?),
            Self::MoveStartPitchDown(message) => Ok(message.encode_body()?),
            Self::MoveStopPitch(message) => Ok(message.encode_body()?),
            Self::MoveSetRunMode(message) => Ok(message.encode_body()?),
            Self::MoveSetWalkMode(message) => Ok(message.encode_body()?),
            Self::MoveFallLand(message) => Ok(message.encode_body()?),
            Self::MoveStartSwim(message) => Ok(message.encode_body()?),
            Self::MoveStopSwim(message) => Ok(message.encode_body()?),
            Self::MoveSetFacing(message) => Ok(message.encode_body()?),
            Self::MoveSetPitch(message) => Ok(message.encode_body()?),
            Self::MoveHeartbeat(message) => Ok(message.encode_body()?),
            Self::MoveStartAscend(message) => Ok(message.encode_body()?),
            Self::MoveStopAscend(message) => Ok(message.encode_body()?),
            Self::MoveStartDescend(message) => Ok(message.encode_body()?),
        }
    }
}

/// Decodes one complete client-to-server world body through typed dispatch.
///
/// This static table admits SPEC-014 authentication, SPEC-015 character,
/// SPEC-016 liveness, SPEC-017 query, SPEC-029 death/resurrection, SPEC-030
/// spell-casting, SPEC-031 spell-state, SPEC-033 spellbook, SPEC-039 mail,
/// SPEC-044 chat/emote, SPEC-053 LFG/meetingstone, and SPEC-054 achievement
/// bodies; other catalogued codecs return `ClientCodecNotRouted` instead of
/// opaque payload fallback. Complete bodies reject suffix bytes in owner codec.
///
/// # Errors
/// Returns catalog direction/status, payload, and client-frame-limit errors.
#[expect(
    clippy::too_many_lines,
    reason = "typed decoder preserves ordered family routing and explicit unsupported-opcode handling"
)]
#[must_use = "handle world dispatch errors"]
pub fn decode_client_body(
    opcode: ClientOpcode,
    body: &[u8],
    limits: &WorldDecodeLimits,
) -> Result<ClientWorldMessage, DispatchError> {
    validate_client_body_length(body.len())?;
    let info = resolve_client_opcode(opcode)?;
    if let Some(message) = decode_client_settings_body(opcode, body, limits)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_warden_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_support_body(opcode, body, limits)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_referral_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_dance_minigame_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_legacy_service_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_redirection_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_transfer_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_player_movement_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_presentation_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_battleground_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_arena_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_inventory_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_vendor_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_loot_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_trade_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_auction_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_group_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_social_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_chat_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_channel_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_guild_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_guild_bank_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_guild_petition_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_pet_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_progression_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_gossip_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_quest_body(opcode, body)? {
        return Ok(message);
    }
    if let Some(message) = decode_client_movement_control_body(opcode, body)? {
        return Ok(message);
    }
    match opcode.value() {
        CmsgPlayerLogout::OPCODE => Ok(ClientWorldMessage::PlayerLogout(
            CmsgPlayerLogout::decode_body(body)?,
        )),
        CmsgLogoutRequest::OPCODE => Ok(ClientWorldMessage::LogoutRequest(
            CmsgLogoutRequest::decode_body(body)?,
        )),
        CmsgLogoutCancel::OPCODE => Ok(ClientWorldMessage::LogoutCancel(
            CmsgLogoutCancel::decode_body(body)?,
        )),
        CmsgPing::OPCODE => Ok(ClientWorldMessage::Ping(CmsgPing::decode_body(body)?)),
        CmsgTimeSyncResponse::OPCODE => Ok(ClientWorldMessage::TimeSyncResponse(
            CmsgTimeSyncResponse::decode_body(body)?,
        )),
        CmsgKeepAlive::OPCODE => Ok(ClientWorldMessage::KeepAlive(CmsgKeepAlive::decode_body(
            body,
        )?)),
        CmsgCompleteMovie::OPCODE => Ok(ClientWorldMessage::CompleteMovie(
            CmsgCompleteMovie::decode_body(body)?,
        )),
        CmsgMoveCharmPortCheat::OPCODE => Ok(ClientWorldMessage::CharmPortCheat(
            CmsgMoveCharmPortCheat::decode_body(body)?,
        )),
        CmsgMoveSetRawPosition::OPCODE => Ok(ClientWorldMessage::MoveSetRawPosition(
            CmsgMoveSetRawPosition::decode_body(body)?,
        )),
        CmsgGameObjectUse::OPCODE => Ok(ClientWorldMessage::GameObjectUse(
            CmsgGameObjectUse::decode_body(body)?,
        )),
        CmsgAreaTrigger::OPCODE => Ok(ClientWorldMessage::AreaTrigger(
            CmsgAreaTrigger::decode_body(body)?,
        )),
        CmsgGameObjectReportUse::OPCODE => Ok(ClientWorldMessage::GameObjectReportUse(
            CmsgGameObjectReportUse::decode_body(body)?,
        )),
        CmsgQuestlogRemoveQuest::OPCODE => Ok(ClientWorldMessage::QuestlogRemoveQuest(
            CmsgQuestlogRemoveQuest::decode_body(body)?,
        )),
        CmsgAuctionRemoveItem::OPCODE => Ok(ClientWorldMessage::AuctionRemoveItem(
            CmsgAuctionRemoveItem::decode_body(body)?,
        )),
        CmsgSetActiveMover::OPCODE => Ok(ClientWorldMessage::SetActiveMover(
            CmsgSetActiveMover::decode_body(body)?,
        )),
        CmsgRemoveGlyph::OPCODE => Ok(ClientWorldMessage::RemoveGlyph(
            CmsgRemoveGlyph::decode_body(body)?,
        )),
        CmsgBotDetected2::OPCODE => Ok(ClientWorldMessage::BotDetected2(
            CmsgBotDetected2::decode_body(body)?,
        )),
        CmsgBotDetected::OPCODE => Ok(ClientWorldMessage::BotDetected(
            CmsgBotDetected::decode_body(body)?,
        )),
        CmsgAuthSession::OPCODE => Ok(ClientWorldMessage::AuthSession(
            CmsgAuthSession::decode_body(body, limits.decompressed_output_limit)?,
        )),
        CmsgQueryInspectAchievements::OPCODE => Ok(ClientWorldMessage::QueryInspectAchievements(
            CmsgQueryInspectAchievements::decode_body(body)?,
        )),
        CmsgGetMailList::OPCODE => Ok(ClientWorldMessage::GetMailList(
            CmsgGetMailList::decode_body(body)?,
        )),
        CmsgMailMarkAsRead::OPCODE => Ok(ClientWorldMessage::MailMarkAsRead(
            CmsgMailMarkAsRead::decode_body(body)?,
        )),
        CmsgMailTakeMoney::OPCODE => Ok(ClientWorldMessage::MailTakeMoney(
            CmsgMailTakeMoney::decode_body(body)?,
        )),
        CmsgMailTakeItem::OPCODE => Ok(ClientWorldMessage::MailTakeItem(
            CmsgMailTakeItem::decode_body(body)?,
        )),
        CmsgMailDelete::OPCODE => Ok(ClientWorldMessage::MailDelete(CmsgMailDelete::decode_body(
            body,
        )?)),
        CmsgMailCreateTextItem::OPCODE => Ok(ClientWorldMessage::MailCreateTextItem(
            CmsgMailCreateTextItem::decode_body(body)?,
        )),
        CmsgSendMail::OPCODE => Ok(ClientWorldMessage::SendMail(CmsgSendMail::decode_body(
            body,
        )?)),
        CmsgQueryNextMailTime::OPCODE => Ok(ClientWorldMessage::QueryNextMailTime(
            CmsgQueryNextMailTime::decode_body(body)?,
        )),
        CmsgMailReturnToSender::OPCODE => Ok(ClientWorldMessage::MailReturnToSender(
            CmsgMailReturnToSender::decode_body(body)?,
        )),
        CmsgCharCreate::OPCODE => Ok(ClientWorldMessage::CharCreate(CmsgCharCreate::decode_body(
            body,
        )?)),
        CmsgCharEnum::OPCODE => Ok(ClientWorldMessage::CharEnum(CmsgCharEnum::decode_body(
            body,
        )?)),
        CmsgCharDelete::OPCODE => Ok(ClientWorldMessage::CharDelete(CmsgCharDelete::decode_body(
            body,
        )?)),
        CmsgPlayerLogin::OPCODE => Ok(ClientWorldMessage::PlayerLogin(
            CmsgPlayerLogin::decode_body(body)?,
        )),
        CmsgCharRename::OPCODE => Ok(ClientWorldMessage::CharRename(CmsgCharRename::decode_body(
            body,
        )?)),
        CmsgAlterAppearance::OPCODE => Ok(ClientWorldMessage::AlterAppearance(
            CmsgAlterAppearance::decode_body(body)?,
        )),
        CmsgRealmSplit::OPCODE => Ok(ClientWorldMessage::RealmSplit(CmsgRealmSplit::decode_body(
            body,
        )?)),
        CmsgCharCustomize::OPCODE => Ok(ClientWorldMessage::CharCustomize(
            CmsgCharCustomize::decode_body(body)?,
        )),
        CmsgCharFactionChange::OPCODE => Ok(ClientWorldMessage::CharFactionChange(
            CmsgCharFactionChange::decode_body(body)?,
        )),
        CmsgCharRaceChange::OPCODE => Ok(ClientWorldMessage::CharRaceChange(
            CmsgCharRaceChange::decode_body(body)?,
        )),
        CmsgResurrectResponse::OPCODE => Ok(ClientWorldMessage::ResurrectResponse(
            CmsgResurrectResponse::decode_body(body)?,
        )),
        CmsgReclaimCorpse::OPCODE => Ok(ClientWorldMessage::ReclaimCorpse(
            CmsgReclaimCorpse::decode_body(body)?,
        )),
        CmsgSpiritHealerActivate::OPCODE => Ok(ClientWorldMessage::SpiritHealerActivate(
            CmsgSpiritHealerActivate::decode_body(body)?,
        )),
        CmsgSelfRes::OPCODE => Ok(ClientWorldMessage::SelfRes(CmsgSelfRes::decode_body(body)?)),
        CmsgHearthAndResurrect::OPCODE => Ok(ClientWorldMessage::HearthAndResurrect(
            CmsgHearthAndResurrect::decode_body(body)?,
        )),
        _ => decode_client_spell_body(opcode, body, info.canonical_name()),
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one static opcode match keeps SPEC-020 direction and owner-kind routing explicit"
)]
fn decode_client_movement_control_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        0x00B6 => Some(ClientWorldMessage::MovementEvent(
            CmsgMovementEvent::decode_body(ClientMovementKind::StartBackward, body)?,
        )),
        0x02CA => Some(ClientWorldMessage::MovementEvent(
            CmsgMovementEvent::decode_body(ClientMovementKind::FallReset, body)?,
        )),
        0x02D1 => Some(ClientWorldMessage::MovementEvent(
            CmsgMovementEvent::decode_body(ClientMovementKind::NotActiveMover, body)?,
        )),
        0x0346 => Some(ClientWorldMessage::MovementEvent(
            CmsgMovementEvent::decode_body(ClientMovementKind::SetFly, body)?,
        )),
        0x038D => Some(ClientWorldMessage::MovementEvent(
            CmsgMovementEvent::decode_body(ClientMovementKind::ChangeTransport, body)?,
        )),
        0x00E9 => Some(ClientWorldMessage::CounterAck(CmsgCounterAck::decode_body(
            ClientCounterAckKind::Root,
            body,
        )?)),
        0x00EB => Some(ClientWorldMessage::CounterAck(CmsgCounterAck::decode_body(
            ClientCounterAckKind::Unroot,
            body,
        )?)),
        0x00F0 => Some(ClientWorldMessage::CounterAck(CmsgCounterAck::decode_body(
            ClientCounterAckKind::KnockBack,
            body,
        )?)),
        0x04CF => Some(ClientWorldMessage::CounterAck(CmsgCounterAck::decode_body(
            ClientCounterAckKind::DisableGravity,
            body,
        )?)),
        0x04D1 => Some(ClientWorldMessage::CounterAck(CmsgCounterAck::decode_body(
            ClientCounterAckKind::EnableGravity,
            body,
        )?)),
        0x00E3 => Some(ClientWorldMessage::ScalarAck(CmsgScalarAck::decode_body(
            ClientScalarAckKind::Run,
            body,
        )?)),
        0x00E5 => Some(ClientWorldMessage::ScalarAck(CmsgScalarAck::decode_body(
            ClientScalarAckKind::RunBack,
            body,
        )?)),
        0x00E7 => Some(ClientWorldMessage::ScalarAck(CmsgScalarAck::decode_body(
            ClientScalarAckKind::Swim,
            body,
        )?)),
        0x00F6 => Some(ClientWorldMessage::ScalarAck(CmsgScalarAck::decode_body(
            ClientScalarAckKind::Hover,
            body,
        )?)),
        0x02CF => Some(ClientWorldMessage::ScalarAck(CmsgScalarAck::decode_body(
            ClientScalarAckKind::FeatherFall,
            body,
        )?)),
        0x02D0 => Some(ClientWorldMessage::ScalarAck(CmsgScalarAck::decode_body(
            ClientScalarAckKind::WaterWalk,
            body,
        )?)),
        0x02DB => Some(ClientWorldMessage::ScalarAck(CmsgScalarAck::decode_body(
            ClientScalarAckKind::Walk,
            body,
        )?)),
        0x02DD => Some(ClientWorldMessage::ScalarAck(CmsgScalarAck::decode_body(
            ClientScalarAckKind::SwimBack,
            body,
        )?)),
        0x02DF => Some(ClientWorldMessage::ScalarAck(CmsgScalarAck::decode_body(
            ClientScalarAckKind::Turn,
            body,
        )?)),
        0x0340 => Some(ClientWorldMessage::ScalarAck(CmsgScalarAck::decode_body(
            ClientScalarAckKind::TransitionSwimFly,
            body,
        )?)),
        0x0345 => Some(ClientWorldMessage::ScalarAck(CmsgScalarAck::decode_body(
            ClientScalarAckKind::CanFly,
            body,
        )?)),
        0x0382 => Some(ClientWorldMessage::ScalarAck(CmsgScalarAck::decode_body(
            ClientScalarAckKind::Flight,
            body,
        )?)),
        0x0384 => Some(ClientWorldMessage::ScalarAck(CmsgScalarAck::decode_body(
            ClientScalarAckKind::FlightBack,
            body,
        )?)),
        0x0517 => Some(ClientWorldMessage::ScalarAck(CmsgScalarAck::decode_body(
            ClientScalarAckKind::CollisionHeight,
            body,
        )?)),
        CmsgForcePitchRateChangeAck::OPCODE => Some(ClientWorldMessage::ForcePitchRateChangeAck(
            CmsgForcePitchRateChangeAck::decode_body(body)?,
        )),
        CmsgMoveTimeSkipped::OPCODE => Some(ClientWorldMessage::MoveTimeSkipped(
            CmsgMoveTimeSkipped::decode_body(body)?,
        )),
        CmsgMoveSplineDone::OPCODE => Some(ClientWorldMessage::MoveSplineDone(
            CmsgMoveSplineDone::decode_body(body)?,
        )),
        CmsgMountspecialAnim::OPCODE => Some(ClientWorldMessage::MountSpecialAnimation(
            CmsgMountspecialAnim::decode_body(body)?,
        )),
        CmsgTaxinodeStatusQuery::OPCODE => Some(ClientWorldMessage::TaxiNodeStatusQuery(
            CmsgTaxinodeStatusQuery::decode_body(body)?,
        )),
        CmsgTaxiqueryavailablenodes::OPCODE => Some(ClientWorldMessage::TaxiAvailableNodesQuery(
            CmsgTaxiqueryavailablenodes::decode_body(body)?,
        )),
        TaxiActivation::OPCODE => Some(ClientWorldMessage::ActivateTaxi(
            TaxiActivation::decode_body(body)?,
        )),
        CmsgActivatetaxiexpress::OPCODE => Some(ClientWorldMessage::ActivateTaxiExpress(
            CmsgActivatetaxiexpress::decode_body(body)?,
        )),
        CmsgCancelMountAura::OPCODE => Some(ClientWorldMessage::CancelMountAura(
            CmsgCancelMountAura::decode_body(body)?,
        )),
        CmsgSetTaxiBenchmarkMode::OPCODE => Some(ClientWorldMessage::SetTaxiBenchmarkMode(
            CmsgSetTaxiBenchmarkMode::decode_body(body)?,
        )),
        CmsgEnabletaxi::OPCODE => Some(ClientWorldMessage::EnableTaxi(
            CmsgEnabletaxi::decode_body(body)?,
        )),
        CmsgDismissControlledVehicle::OPCODE => Some(ClientWorldMessage::DismissControlledVehicle(
            CmsgDismissControlledVehicle::decode_body(body)?,
        )),
        CmsgRequestVehicleExit::OPCODE => Some(ClientWorldMessage::RequestVehicleExit(
            CmsgRequestVehicleExit::decode_body(body)?,
        )),
        CmsgRequestVehiclePrevSeat::OPCODE => Some(ClientWorldMessage::RequestVehiclePrevSeat(
            CmsgRequestVehiclePrevSeat::decode_body(body)?,
        )),
        CmsgRequestVehicleNextSeat::OPCODE => Some(ClientWorldMessage::RequestVehicleNextSeat(
            CmsgRequestVehicleNextSeat::decode_body(body)?,
        )),
        CmsgRequestVehicleSwitchSeat::OPCODE => Some(ClientWorldMessage::RequestVehicleSwitchSeat(
            CmsgRequestVehicleSwitchSeat::decode_body(body)?,
        )),
        CmsgChangeSeatsOnControlledVehicle::OPCODE => {
            Some(ClientWorldMessage::ChangeSeatsOnControlledVehicle(
                CmsgChangeSeatsOnControlledVehicle::decode_body(body)?,
            ))
        }
        CmsgPlayerVehicleEnter::OPCODE => Some(ClientWorldMessage::PlayerVehicleEnter(
            CmsgPlayerVehicleEnter::decode_body(body)?,
        )),
        CmsgControllerEjectPassenger::OPCODE => Some(ClientWorldMessage::ControllerEjectPassenger(
            CmsgControllerEjectPassenger::decode_body(body)?,
        )),
        CmsgAttackSwing::OPCODE => Some(ClientWorldMessage::AttackSwing(
            CmsgAttackSwing::decode_body(body)?,
        )),
        CmsgAttackStop::OPCODE => Some(ClientWorldMessage::AttackStop(
            CmsgAttackStop::decode_body(body)?,
        )),
        CmsgDuelAccepted::OPCODE => Some(ClientWorldMessage::DuelAccepted(
            CmsgDuelAccepted::decode_body(body)?,
        )),
        CmsgDuelCancelled::OPCODE => Some(ClientWorldMessage::DuelCancelled(
            CmsgDuelCancelled::decode_body(body)?,
        )),
        _ => None,
    };
    Ok(message)
}

fn decode_client_settings_body(
    opcode: ClientOpcode,
    body: &[u8],
    limits: &WorldDecodeLimits,
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgTutorialFlag::OPCODE => {
            ClientWorldMessage::TutorialFlag(CmsgTutorialFlag::decode_body(body)?)
        }
        CmsgTutorialClear::OPCODE => {
            ClientWorldMessage::TutorialClear(CmsgTutorialClear::decode_body(body)?)
        }
        CmsgTutorialReset::OPCODE => {
            ClientWorldMessage::TutorialReset(CmsgTutorialReset::decode_body(body)?)
        }
        CmsgSetActionButton::OPCODE => {
            ClientWorldMessage::SetActionButton(CmsgSetActionButton::decode_body(body)?)
        }
        CmsgSetSelection::OPCODE => {
            ClientWorldMessage::SetSelection(CmsgSetSelection::decode_body(body)?)
        }
        CmsgDeleteEquipmentSet::OPCODE => {
            ClientWorldMessage::DeleteEquipmentSet(CmsgDeleteEquipmentSet::decode_body(body)?)
        }
        CmsgRepopRequest::OPCODE => {
            ClientWorldMessage::RepopRequest(CmsgRepopRequest::decode_body(body)?)
        }
        CmsgSetSheathed::OPCODE => {
            ClientWorldMessage::SetSheathed(CmsgSetSheathed::decode_body(body)?)
        }
        CmsgZoneUpdate::OPCODE => {
            ClientWorldMessage::ZoneUpdate(CmsgZoneUpdate::decode_body(body)?)
        }
        CmsgRequestAccountData::OPCODE => {
            ClientWorldMessage::RequestAccountData(CmsgRequestAccountData::decode_body(body)?)
        }
        CmsgUpdateAccountData::OPCODE => ClientWorldMessage::UpdateAccountData(
            CmsgUpdateAccountData::decode_body(body, limits.decompressed_output_limit)?,
        ),
        CmsgSetActionbarToggles::OPCODE => {
            ClientWorldMessage::SetActionbarToggles(CmsgSetActionbarToggles::decode_body(body)?)
        }
        CmsgReadyForAccountDataTimes::OPCODE => ClientWorldMessage::ReadyForAccountDataTimes(
            CmsgReadyForAccountDataTimes::decode_body(body)?,
        ),
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_warden_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    if opcode.value() == CmsgWardenData::OPCODE {
        return Ok(Some(ClientWorldMessage::WardenData(
            CmsgWardenData::decode_body(body)?,
        )));
    }
    Ok(None)
}

fn decode_client_support_body(
    opcode: ClientOpcode,
    body: &[u8],
    limits: &WorldDecodeLimits,
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgBug::OPCODE => ClientWorldMessage::Bug(CmsgBug::decode_body(body)?),
        CmsgGmTicketCreate::OPCODE => ClientWorldMessage::GmTicketCreate(
            CmsgGmTicketCreate::decode_body(body, limits.decompressed_output_limit)?,
        ),
        CmsgGmTicketUpdateText::OPCODE => {
            ClientWorldMessage::GmTicketUpdateText(CmsgGmTicketUpdateText::decode_body(body)?)
        }
        CmsgGmTicketGetTicket::OPCODE => {
            ClientWorldMessage::GmTicketGetTicket(CmsgGmTicketGetTicket::decode_body(body)?)
        }
        CmsgGmTicketDeleteTicket::OPCODE => {
            ClientWorldMessage::GmTicketDeleteTicket(CmsgGmTicketDeleteTicket::decode_body(body)?)
        }
        CmsgGmTicketSystemStatus::OPCODE => {
            ClientWorldMessage::GmTicketSystemStatus(CmsgGmTicketSystemStatus::decode_body(body)?)
        }
        CmsgGmSurveySubmit::OPCODE => {
            ClientWorldMessage::GmSurveySubmit(CmsgGmSurveySubmit::decode_body(body)?)
        }
        CmsgComplain::OPCODE => ClientWorldMessage::Complain(CmsgComplain::decode_body(body)?),
        CmsgCalendarGetCalendar::OPCODE => {
            ClientWorldMessage::CalendarGetCalendar(CmsgCalendarGetCalendar::decode_body(body)?)
        }
        CmsgCalendarGetEvent::OPCODE => {
            ClientWorldMessage::CalendarGetEvent(CmsgCalendarGetEvent::decode_body(body)?)
        }
        CmsgCalendarGuildFilter::OPCODE => {
            ClientWorldMessage::CalendarGuildFilter(CmsgCalendarGuildFilter::decode_body(body)?)
        }
        CmsgCalendarArenaTeam::OPCODE => {
            ClientWorldMessage::CalendarArenaTeam(CmsgCalendarArenaTeam::decode_body(body)?)
        }
        CmsgCalendarAddEvent::OPCODE => {
            ClientWorldMessage::CalendarAddEvent(CmsgCalendarAddEvent::decode_body(body)?)
        }
        CmsgCalendarUpdateEvent::OPCODE => {
            ClientWorldMessage::CalendarUpdateEvent(CmsgCalendarUpdateEvent::decode_body(body)?)
        }
        CmsgCalendarRemoveEvent::OPCODE => {
            ClientWorldMessage::CalendarRemoveEvent(CmsgCalendarRemoveEvent::decode_body(body)?)
        }
        CmsgCalendarCopyEvent::OPCODE => {
            ClientWorldMessage::CalendarCopyEvent(CmsgCalendarCopyEvent::decode_body(body)?)
        }
        CmsgCalendarEventInvite::OPCODE => {
            ClientWorldMessage::CalendarEventInvite(CmsgCalendarEventInvite::decode_body(body)?)
        }
        CmsgCalendarEventRsvp::OPCODE => {
            ClientWorldMessage::CalendarEventRsvp(CmsgCalendarEventRsvp::decode_body(body)?)
        }
        CmsgCalendarEventRemoveInvite::OPCODE => ClientWorldMessage::CalendarEventRemoveInvite(
            CmsgCalendarEventRemoveInvite::decode_body(body)?,
        ),
        CmsgCalendarEventStatus::OPCODE => {
            ClientWorldMessage::CalendarEventStatus(CmsgCalendarEventStatus::decode_body(body)?)
        }
        CmsgCalendarEventModeratorStatus::OPCODE => {
            ClientWorldMessage::CalendarEventModeratorStatus(
                CmsgCalendarEventModeratorStatus::decode_body(body)?,
            )
        }
        CmsgCalendarGetNumPending::OPCODE => {
            ClientWorldMessage::CalendarGetNumPending(CmsgCalendarGetNumPending::decode_body(body)?)
        }
        CmsgCalendarEventSignup::OPCODE => {
            ClientWorldMessage::CalendarEventSignup(CmsgCalendarEventSignup::decode_body(body)?)
        }
        CmsgCalendarComplain::OPCODE => {
            ClientWorldMessage::CalendarComplain(CmsgCalendarComplain::decode_body(body)?)
        }
        CmsgGmResponseResolve::OPCODE => {
            ClientWorldMessage::GmResponseResolve(CmsgGmResponseResolve::decode_body(body)?)
        }
        CmsgGmReportLag::OPCODE => {
            ClientWorldMessage::GmReportLag(CmsgGmReportLag::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_referral_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    match opcode.value() {
        CmsgGrantLevel::OPCODE => Ok(Some(ClientWorldMessage::GrantLevel(
            CmsgGrantLevel::decode_body(body)?,
        ))),
        CmsgAcceptLevelGrant::OPCODE => Ok(Some(ClientWorldMessage::AcceptLevelGrant(
            CmsgAcceptLevelGrant::decode_body(body)?,
        ))),
        _ => Ok(None),
    }
}

fn decode_client_dance_minigame_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgMinigameMove::OPCODE => {
            ClientWorldMessage::MinigameMove(CmsgMinigameMove::decode_body(body)?)
        }
        CmsgPlayDance::OPCODE => ClientWorldMessage::PlayDance(CmsgPlayDance::decode_body(body)?),
        CmsgStopDance::OPCODE => ClientWorldMessage::StopDance(CmsgStopDance::decode_body(body)?),
        CmsgSyncDance::OPCODE => ClientWorldMessage::SyncDance(CmsgSyncDance::decode_body(body)?),
        CmsgDanceQuery::OPCODE => {
            ClientWorldMessage::DanceQuery(CmsgDanceQuery::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_legacy_service_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    match opcode.value() {
        CmsgSetAllowLowLevelRaid1::OPCODE => Ok(Some(ClientWorldMessage::SetAllowLowLevelRaid1(
            CmsgSetAllowLowLevelRaid1::decode_body(body)?,
        ))),
        CmsgSetAllowLowLevelRaid2::OPCODE => Ok(Some(ClientWorldMessage::SetAllowLowLevelRaid2(
            CmsgSetAllowLowLevelRaid2::decode_body(body)?,
        ))),
        _ => Ok(None),
    }
}

fn decode_client_redirection_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgRedirectionFailed::OPCODE => {
            ClientWorldMessage::RedirectionFailed(CmsgRedirectionFailed::decode_body(body)?)
        }
        CmsgSuspendCommsAck::OPCODE => {
            ClientWorldMessage::SuspendCommsAck(CmsgSuspendCommsAck::decode_body(body)?)
        }
        CmsgRedirectionAuthProof::OPCODE => {
            ClientWorldMessage::RedirectionAuthProof(CmsgRedirectionAuthProof::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_player_movement_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        MsgMoveStartForward::OPCODE => {
            ClientWorldMessage::MoveStartForward(MsgMoveStartForward::decode_body(body)?)
        }
        MsgMoveStop::OPCODE => ClientWorldMessage::MoveStop(MsgMoveStop::decode_body(body)?),
        MsgMoveStartStrafeLeft::OPCODE => {
            ClientWorldMessage::MoveStartStrafeLeft(MsgMoveStartStrafeLeft::decode_body(body)?)
        }
        MsgMoveStartStrafeRight::OPCODE => {
            ClientWorldMessage::MoveStartStrafeRight(MsgMoveStartStrafeRight::decode_body(body)?)
        }
        MsgMoveStopStrafe::OPCODE => {
            ClientWorldMessage::MoveStopStrafe(MsgMoveStopStrafe::decode_body(body)?)
        }
        MsgMoveJump::OPCODE => ClientWorldMessage::MoveJump(MsgMoveJump::decode_body(body)?),
        MsgMoveStartTurnLeft::OPCODE => {
            ClientWorldMessage::MoveStartTurnLeft(MsgMoveStartTurnLeft::decode_body(body)?)
        }
        MsgMoveStartTurnRight::OPCODE => {
            ClientWorldMessage::MoveStartTurnRight(MsgMoveStartTurnRight::decode_body(body)?)
        }
        MsgMoveStopTurn::OPCODE => {
            ClientWorldMessage::MoveStopTurn(MsgMoveStopTurn::decode_body(body)?)
        }
        MsgMoveStartPitchUp::OPCODE => {
            ClientWorldMessage::MoveStartPitchUp(MsgMoveStartPitchUp::decode_body(body)?)
        }
        MsgMoveStartPitchDown::OPCODE => {
            ClientWorldMessage::MoveStartPitchDown(MsgMoveStartPitchDown::decode_body(body)?)
        }
        MsgMoveStopPitch::OPCODE => {
            ClientWorldMessage::MoveStopPitch(MsgMoveStopPitch::decode_body(body)?)
        }
        MsgMoveSetRunMode::OPCODE => {
            ClientWorldMessage::MoveSetRunMode(MsgMoveSetRunMode::decode_body(body)?)
        }
        MsgMoveSetWalkMode::OPCODE => {
            ClientWorldMessage::MoveSetWalkMode(MsgMoveSetWalkMode::decode_body(body)?)
        }
        MsgMoveFallLand::OPCODE => {
            ClientWorldMessage::MoveFallLand(MsgMoveFallLand::decode_body(body)?)
        }
        MsgMoveStartSwim::OPCODE => {
            ClientWorldMessage::MoveStartSwim(MsgMoveStartSwim::decode_body(body)?)
        }
        MsgMoveStopSwim::OPCODE => {
            ClientWorldMessage::MoveStopSwim(MsgMoveStopSwim::decode_body(body)?)
        }
        MsgMoveSetFacing::OPCODE => {
            ClientWorldMessage::MoveSetFacing(MsgMoveSetFacing::decode_body(body)?)
        }
        MsgMoveSetPitch::OPCODE => {
            ClientWorldMessage::MoveSetPitch(MsgMoveSetPitch::decode_body(body)?)
        }
        MsgMoveHeartbeat::OPCODE => {
            ClientWorldMessage::MoveHeartbeat(MsgMoveHeartbeat::decode_body(body)?)
        }
        MsgMoveStartAscend::OPCODE => {
            ClientWorldMessage::MoveStartAscend(MsgMoveStartAscend::decode_body(body)?)
        }
        MsgMoveStopAscend::OPCODE => {
            ClientWorldMessage::MoveStopAscend(MsgMoveStopAscend::decode_body(body)?)
        }
        MsgMoveStartDescend::OPCODE => {
            ClientWorldMessage::MoveStartDescend(MsgMoveStartDescend::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_transfer_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgWorldTeleport::OPCODE => {
            ClientWorldMessage::WorldTeleport(CmsgWorldTeleport::decode_body(body)?)
        }
        CmsgTeleportToUnit::OPCODE => {
            ClientWorldMessage::TeleportToUnit(CmsgTeleportToUnit::decode_body(body)?)
        }
        CmsgMoveTeleportCheat::OPCODE => {
            ClientWorldMessage::MoveTeleportCheat(CmsgMoveTeleportCheat::decode_body(body)?)
        }
        CmsgMoveTeleportAck::OPCODE => {
            ClientWorldMessage::MoveTeleportAck(CmsgMoveTeleportAck::decode_body(body)?)
        }
        CmsgMoveWorldportAck::OPCODE => {
            ClientWorldMessage::MoveWorldportAck(CmsgMoveWorldportAck::decode_body(body)?)
        }
        CmsgBinderActivate::OPCODE => {
            ClientWorldMessage::BinderActivate(CmsgBinderActivate::decode_body(body)?)
        }
        CmsgLfgTeleport::OPCODE => {
            ClientWorldMessage::LfgTeleport(CmsgLfgTeleport::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_presentation_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgOpeningCinematic::OPCODE => {
            ClientWorldMessage::OpeningCinematic(CmsgOpeningCinematic::decode_body(body)?)
        }
        CmsgNextCinematicCamera::OPCODE => {
            ClientWorldMessage::NextCinematicCamera(CmsgNextCinematicCamera::decode_body(body)?)
        }
        CmsgCompleteCinematic::OPCODE => {
            ClientWorldMessage::CompleteCinematic(CmsgCompleteCinematic::decode_body(body)?)
        }
        CmsgChangePlayerDifficulty::OPCODE => ClientWorldMessage::ChangePlayerDifficulty(
            CmsgChangePlayerDifficulty::decode_body(body)?,
        ),
        CmsgSetDungeonDifficulty::OPCODE => {
            ClientWorldMessage::SetDungeonDifficulty(CmsgSetDungeonDifficulty::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_battleground_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgBattlefieldList::OPCODE => {
            ClientWorldMessage::BattlefieldList(CmsgBattlefieldList::decode_body(body)?)
        }
        CmsgTogglePvp::OPCODE => ClientWorldMessage::TogglePvp(CmsgTogglePvp::decode_body(body)?),
        CmsgBattlefieldStatus::OPCODE => {
            ClientWorldMessage::BattlefieldStatus(CmsgBattlefieldStatus::decode_body(body)?)
        }
        CmsgBattlefieldPort::OPCODE => {
            ClientWorldMessage::BattlefieldPort(CmsgBattlefieldPort::decode_body(body)?)
        }
        CmsgInspectHonorStats::OPCODE => {
            ClientWorldMessage::InspectHonorStatsClient(CmsgInspectHonorStats::decode_body(body)?)
        }
        CmsgBattlegroundPlayerPositions::OPCODE => {
            ClientWorldMessage::BattlegroundPlayerPositionsClient(
                CmsgBattlegroundPlayerPositions::decode_body(body)?,
            )
        }
        CmsgPvpLogData::OPCODE => {
            ClientWorldMessage::PvpLogDataClient(CmsgPvpLogData::decode_body(body)?)
        }
        CmsgLeaveBattlefield::OPCODE => {
            ClientWorldMessage::LeaveBattlefield(CmsgLeaveBattlefield::decode_body(body)?)
        }
        CmsgAreaSpiritHealerQueue::OPCODE => {
            ClientWorldMessage::AreaSpiritHealerQueue(CmsgAreaSpiritHealerQueue::decode_body(body)?)
        }
        CmsgBattlemasterHello::OPCODE => {
            ClientWorldMessage::BattlemasterHello(CmsgBattlemasterHello::decode_body(body)?)
        }
        CmsgBattlemasterJoin::OPCODE => {
            ClientWorldMessage::BattlemasterJoin(CmsgBattlemasterJoin::decode_body(body)?)
        }
        CmsgBattlemasterJoinArena::OPCODE => {
            ClientWorldMessage::BattlemasterJoinArena(CmsgBattlemasterJoinArena::decode_body(body)?)
        }
        CmsgReportPvpAfk::OPCODE => {
            ClientWorldMessage::ReportPvpAfk(CmsgReportPvpAfk::decode_body(body)?)
        }
        CmsgBattlefieldMgrEntryInviteResponse::OPCODE => {
            ClientWorldMessage::BattlefieldMgrEntryInviteResponse(
                CmsgBattlefieldMgrEntryInviteResponse::decode_body(body)?,
            )
        }
        CmsgBattlefieldMgrQueueInviteResponse::OPCODE => {
            ClientWorldMessage::BattlefieldMgrQueueInviteResponse(
                CmsgBattlefieldMgrQueueInviteResponse::decode_body(body)?,
            )
        }
        CmsgBattlefieldMgrQueueRequest::OPCODE => ClientWorldMessage::BattlefieldMgrQueueRequest(
            CmsgBattlefieldMgrQueueRequest::decode_body(body)?,
        ),
        CmsgBattlefieldMgrExitRequest::OPCODE => ClientWorldMessage::BattlefieldMgrExitRequest(
            CmsgBattlefieldMgrExitRequest::decode_body(body)?,
        ),
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_arena_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgArenaTeamQuery::OPCODE => {
            ClientWorldMessage::ArenaTeamQuery(CmsgArenaTeamQuery::decode_body(body)?)
        }
        CmsgArenaTeamRoster::OPCODE => {
            ClientWorldMessage::ArenaTeamRoster(CmsgArenaTeamRoster::decode_body(body)?)
        }
        CmsgArenaTeamInvite::OPCODE => {
            ClientWorldMessage::ArenaTeamInvite(CmsgArenaTeamInvite::decode_body(body)?)
        }
        CmsgArenaTeamAccept::OPCODE => {
            ClientWorldMessage::ArenaTeamAccept(CmsgArenaTeamAccept::decode_body(body)?)
        }
        CmsgArenaTeamDecline::OPCODE => {
            ClientWorldMessage::ArenaTeamDecline(CmsgArenaTeamDecline::decode_body(body)?)
        }
        CmsgArenaTeamLeave::OPCODE => {
            ClientWorldMessage::ArenaTeamLeave(CmsgArenaTeamLeave::decode_body(body)?)
        }
        CmsgArenaTeamRemove::OPCODE => {
            ClientWorldMessage::ArenaTeamRemove(CmsgArenaTeamRemove::decode_body(body)?)
        }
        CmsgArenaTeamDisband::OPCODE => {
            ClientWorldMessage::ArenaTeamDisband(CmsgArenaTeamDisband::decode_body(body)?)
        }
        CmsgArenaTeamLeader::OPCODE => {
            ClientWorldMessage::ArenaTeamLeader(CmsgArenaTeamLeader::decode_body(body)?)
        }
        CmsgInspectArenaTeamsClient::OPCODE => ClientWorldMessage::InspectArenaTeamsClient(
            CmsgInspectArenaTeamsClient::decode_body(body)?,
        ),
        CmsgCommentatorEnable::OPCODE => {
            ClientWorldMessage::CommentatorEnable(CmsgCommentatorEnable::decode_body(body)?)
        }
        CmsgCommentatorGetMapInfo::OPCODE => {
            ClientWorldMessage::CommentatorGetMapInfo(CmsgCommentatorGetMapInfo::decode_body(body)?)
        }
        CmsgCommentatorGetPlayerInfo::OPCODE => ClientWorldMessage::CommentatorGetPlayerInfo(
            CmsgCommentatorGetPlayerInfo::decode_body(body)?,
        ),
        CmsgCommentatorEnterInstance::OPCODE => ClientWorldMessage::CommentatorEnterInstance(
            CmsgCommentatorEnterInstance::decode_body(body)?,
        ),
        CmsgCommentatorExitInstance::OPCODE => ClientWorldMessage::CommentatorExitInstance(
            CmsgCommentatorExitInstance::decode_body(body)?,
        ),
        CmsgCommentatorInstanceCommand::OPCODE => ClientWorldMessage::CommentatorInstanceCommand(
            CmsgCommentatorInstanceCommand::decode_body(body)?,
        ),
        CmsgCommentatorSkirmishQueueCommand::OPCODE => {
            ClientWorldMessage::CommentatorSkirmishQueueCommand(
                CmsgCommentatorSkirmishQueueCommand::decode_body(body)?,
            )
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_group_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgGroupInvite::OPCODE => {
            ClientWorldMessage::GroupInvite(CmsgGroupInvite::decode_body(body)?)
        }
        CmsgGroupAccept::OPCODE => {
            ClientWorldMessage::GroupAccept(CmsgGroupAccept::decode_body(body)?)
        }
        CmsgGroupDecline::OPCODE => {
            ClientWorldMessage::GroupDecline(CmsgGroupDecline::decode_body(body)?)
        }
        CmsgGroupUninviteGuid::OPCODE => {
            ClientWorldMessage::GroupUninviteGuid(CmsgGroupUninviteGuid::decode_body(body)?)
        }
        CmsgGroupSetLeader::OPCODE => {
            ClientWorldMessage::GroupSetLeader(CmsgGroupSetLeader::decode_body(body)?)
        }
        CmsgLootMethod::OPCODE => {
            ClientWorldMessage::LootMethod(CmsgLootMethod::decode_body(body)?)
        }
        CmsgGroupDisband::OPCODE => {
            ClientWorldMessage::GroupDisband(CmsgGroupDisband::decode_body(body)?)
        }
        CmsgInstanceLockResponse::OPCODE => {
            ClientWorldMessage::InstanceLockResponse(CmsgInstanceLockResponse::decode_body(body)?)
        }
        CmsgMinimapPing::OPCODE => {
            ClientWorldMessage::MinimapPingClient(CmsgMinimapPing::decode_body(body)?)
        }
        CmsgGroupChangeSubGroup::OPCODE => {
            ClientWorldMessage::GroupChangeSubGroup(CmsgGroupChangeSubGroup::decode_body(body)?)
        }
        CmsgRequestPartyMemberStats::OPCODE => ClientWorldMessage::RequestPartyMemberStats(
            CmsgRequestPartyMemberStats::decode_body(body)?,
        ),
        CmsgGroupSwapSubGroup::OPCODE => {
            ClientWorldMessage::GroupSwapSubGroup(CmsgGroupSwapSubGroup::decode_body(body)?)
        }
        CmsgGroupRaidConvert::OPCODE => {
            ClientWorldMessage::GroupRaidConvert(CmsgGroupRaidConvert::decode_body(body)?)
        }
        CmsgGroupAssistantLeader::OPCODE => {
            ClientWorldMessage::GroupAssistantLeader(CmsgGroupAssistantLeader::decode_body(body)?)
        }
        CmsgSetSavedInstanceExtend::OPCODE => ClientWorldMessage::SetSavedInstanceExtend(
            CmsgSetSavedInstanceExtend::decode_body(body)?,
        ),
        CmsgRequestRaidInfo::OPCODE => {
            ClientWorldMessage::RequestRaidInfo(CmsgRequestRaidInfo::decode_body(body)?)
        }
        CmsgResetInstances::OPCODE => {
            ClientWorldMessage::ResetInstances(CmsgResetInstances::decode_body(body)?)
        }
        CmsgRaidTargetUpdate::OPCODE => {
            ClientWorldMessage::RaidTargetUpdateClient(CmsgRaidTargetUpdate::decode_body(body)?)
        }
        CmsgRaidReadyCheck::OPCODE => {
            ClientWorldMessage::RaidReadyCheckClient(CmsgRaidReadyCheck::decode_body(body)?)
        }
        CmsgLfdPartyLockInfoRequest::OPCODE => ClientWorldMessage::LfdPartyLockInfoRequest(
            CmsgLfdPartyLockInfoRequest::decode_body(body)?,
        ),
        CmsgPartyAssignment::OPCODE => {
            ClientWorldMessage::PartyAssignment(CmsgPartyAssignment::decode_body(body)?)
        }
        CmsgPartySilence::OPCODE => {
            ClientWorldMessage::PartySilence(CmsgPartySilence::decode_body(body)?)
        }
        CmsgPartyUnsilence::OPCODE => {
            ClientWorldMessage::PartyUnsilence(CmsgPartyUnsilence::decode_body(body)?)
        }
        CmsgRaidReadyCheckFinished::OPCODE => ClientWorldMessage::RaidReadyCheckFinishedClient(
            CmsgRaidReadyCheckFinished::decode_body(body)?,
        ),
        CmsgSetRaidDifficulty::OPCODE => {
            ClientWorldMessage::SetRaidDifficultyClient(CmsgSetRaidDifficulty::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_social_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgWho::OPCODE => ClientWorldMessage::Who(CmsgWho::decode_body(body)?),
        CmsgWhois::OPCODE => ClientWorldMessage::Whois(CmsgWhois::decode_body(body)?),
        CmsgContactList::OPCODE => {
            ClientWorldMessage::ContactList(CmsgContactList::decode_body(body)?)
        }
        CmsgAddFriend::OPCODE => ClientWorldMessage::AddFriend(CmsgAddFriend::decode_body(body)?),
        CmsgDelFriend::OPCODE => {
            ClientWorldMessage::DeleteFriend(CmsgDelFriend::decode_body(body)?)
        }
        CmsgSetContactNotes::OPCODE => {
            ClientWorldMessage::SetContactNotes(CmsgSetContactNotes::decode_body(body)?)
        }
        CmsgAddIgnore::OPCODE => ClientWorldMessage::AddIgnore(CmsgAddIgnore::decode_body(body)?),
        CmsgDelIgnore::OPCODE => {
            ClientWorldMessage::DeleteIgnore(CmsgDelIgnore::decode_body(body)?)
        }
        CmsgStandStateChange::OPCODE => {
            ClientWorldMessage::StandStateChange(CmsgStandStateChange::decode_body(body)?)
        }
        CmsgPlayedTime::OPCODE => {
            ClientWorldMessage::PlayedTime(CmsgPlayedTime::decode_body(body)?)
        }
        CmsgSetTitle::OPCODE => ClientWorldMessage::SetTitle(CmsgSetTitle::decode_body(body)?),
        CmsgSetPlayerDeclinedNames::OPCODE => ClientWorldMessage::SetPlayerDeclinedNames(
            CmsgSetPlayerDeclinedNames::decode_body(body)?,
        ),
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_chat_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgGuildDemote::OPCODE => {
            ClientWorldMessage::GuildDemote(CmsgGuildDemote::decode_body(body)?)
        }
        CmsgMessageChat::OPCODE => {
            ClientWorldMessage::MessageChat(CmsgMessageChat::decode_body(body)?)
        }
        CmsgJoinChannel::OPCODE => {
            ClientWorldMessage::JoinChannel(CmsgJoinChannel::decode_body(body)?)
        }
        CmsgLeaveChannel::OPCODE => {
            ClientWorldMessage::LeaveChannel(CmsgLeaveChannel::decode_body(body)?)
        }
        CmsgEmote::OPCODE => ClientWorldMessage::Emote(CmsgEmote::decode_body(body)?),
        CmsgTextEmote::OPCODE => ClientWorldMessage::TextEmote(CmsgTextEmote::decode_body(body)?),
        CmsgChatIgnored::OPCODE => {
            ClientWorldMessage::ChatIgnored(CmsgChatIgnored::decode_body(body)?)
        }
        CmsgChatFiltered::OPCODE => {
            ClientWorldMessage::ChatFiltered(CmsgChatFiltered::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_channel_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgChannelList::OPCODE => {
            ClientWorldMessage::ChannelList(CmsgChannelList::decode_body(body)?)
        }
        CmsgChannelPassword::OPCODE => {
            ClientWorldMessage::ChannelPassword(CmsgChannelPassword::decode_body(body)?)
        }
        CmsgChannelSetOwner::OPCODE => {
            ClientWorldMessage::ChannelSetOwner(CmsgChannelSetOwner::decode_body(body)?)
        }
        CmsgChannelOwner::OPCODE => {
            ClientWorldMessage::ChannelOwner(CmsgChannelOwner::decode_body(body)?)
        }
        CmsgChannelModerator::OPCODE => {
            ClientWorldMessage::ChannelModerator(CmsgChannelModerator::decode_body(body)?)
        }
        CmsgChannelUnmoderator::OPCODE => {
            ClientWorldMessage::ChannelUnmoderator(CmsgChannelUnmoderator::decode_body(body)?)
        }
        CmsgChannelMute::OPCODE => {
            ClientWorldMessage::ChannelMute(CmsgChannelMute::decode_body(body)?)
        }
        CmsgChannelUnmute::OPCODE => {
            ClientWorldMessage::ChannelUnmute(CmsgChannelUnmute::decode_body(body)?)
        }
        CmsgChannelInvite::OPCODE => {
            ClientWorldMessage::ChannelInvite(CmsgChannelInvite::decode_body(body)?)
        }
        CmsgChannelKick::OPCODE => {
            ClientWorldMessage::ChannelKick(CmsgChannelKick::decode_body(body)?)
        }
        CmsgChannelBan::OPCODE => {
            ClientWorldMessage::ChannelBan(CmsgChannelBan::decode_body(body)?)
        }
        CmsgChannelUnban::OPCODE => {
            ClientWorldMessage::ChannelUnban(CmsgChannelUnban::decode_body(body)?)
        }
        CmsgChannelAnnouncements::OPCODE => {
            ClientWorldMessage::ChannelAnnouncements(CmsgChannelAnnouncements::decode_body(body)?)
        }
        CmsgVoiceSessionEnable::OPCODE => {
            ClientWorldMessage::VoiceSessionEnable(CmsgVoiceSessionEnable::decode_body(body)?)
        }
        CmsgChannelSilenceVoice::OPCODE => {
            ClientWorldMessage::ChannelSilenceVoice(CmsgChannelSilenceVoice::decode_body(body)?)
        }
        CmsgChannelSilenceAll::OPCODE => {
            ClientWorldMessage::ChannelSilenceAll(CmsgChannelSilenceAll::decode_body(body)?)
        }
        CmsgChannelUnsilenceVoice::OPCODE => {
            ClientWorldMessage::ChannelUnsilenceVoice(CmsgChannelUnsilenceVoice::decode_body(body)?)
        }
        CmsgChannelUnsilenceAll::OPCODE => {
            ClientWorldMessage::ChannelUnsilenceAll(CmsgChannelUnsilenceAll::decode_body(body)?)
        }
        CmsgChannelDisplayList::OPCODE => {
            ClientWorldMessage::ChannelDisplayList(CmsgChannelDisplayList::decode_body(body)?)
        }
        CmsgSetActiveVoiceChannel::OPCODE => {
            ClientWorldMessage::SetActiveVoiceChannel(CmsgSetActiveVoiceChannel::decode_body(body)?)
        }
        CmsgChannelVoiceOn::OPCODE => {
            ClientWorldMessage::ChannelVoiceOn(CmsgChannelVoiceOn::decode_body(body)?)
        }
        CmsgChannelVoiceOff::OPCODE => {
            ClientWorldMessage::ChannelVoiceOff(CmsgChannelVoiceOff::decode_body(body)?)
        }
        CmsgAddVoiceIgnore::OPCODE => {
            ClientWorldMessage::AddVoiceIgnore(CmsgAddVoiceIgnore::decode_body(body)?)
        }
        CmsgDelVoiceIgnore::OPCODE => {
            ClientWorldMessage::DeleteVoiceIgnore(CmsgDelVoiceIgnore::decode_body(body)?)
        }
        CmsgSetChannelWatch::OPCODE => {
            ClientWorldMessage::SetChannelWatch(CmsgSetChannelWatch::decode_body(body)?)
        }
        CmsgClearChannelWatch::OPCODE => {
            ClientWorldMessage::ClearChannelWatch(CmsgClearChannelWatch::decode_body(body)?)
        }
        CmsgDeclineChannelInvite::OPCODE => {
            ClientWorldMessage::DeclineChannelInvite(CmsgDeclineChannelInvite::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_guild_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgGuildQuery::OPCODE => {
            ClientWorldMessage::GuildQuery(CmsgGuildQuery::decode_body(body)?)
        }
        CmsgGuildInvite::OPCODE => {
            ClientWorldMessage::GuildInvite(CmsgGuildInvite::decode_body(body)?)
        }
        CmsgGuildAccept::OPCODE => {
            ClientWorldMessage::GuildAccept(CmsgGuildAccept::decode_body(body)?)
        }
        CmsgGuildDecline::OPCODE => {
            ClientWorldMessage::GuildDecline(CmsgGuildDecline::decode_body(body)?)
        }
        CmsgGuildInfo::OPCODE => {
            ClientWorldMessage::GuildInfoRequest(CmsgGuildInfo::decode_body(body)?)
        }
        CmsgGuildRoster::OPCODE => {
            ClientWorldMessage::GuildRosterRequest(CmsgGuildRoster::decode_body(body)?)
        }
        CmsgGuildPromote::OPCODE => {
            ClientWorldMessage::GuildPromote(CmsgGuildPromote::decode_body(body)?)
        }
        CmsgGuildLeave::OPCODE => {
            ClientWorldMessage::GuildLeave(CmsgGuildLeave::decode_body(body)?)
        }
        CmsgGuildRemove::OPCODE => {
            ClientWorldMessage::GuildRemove(CmsgGuildRemove::decode_body(body)?)
        }
        CmsgGuildDisband::OPCODE => {
            ClientWorldMessage::GuildDisband(CmsgGuildDisband::decode_body(body)?)
        }
        CmsgGuildLeader::OPCODE => {
            ClientWorldMessage::GuildLeader(CmsgGuildLeader::decode_body(body)?)
        }
        CmsgGuildMotd::OPCODE => ClientWorldMessage::GuildMotd(CmsgGuildMotd::decode_body(body)?),
        CmsgSaveGuildEmblem::OPCODE => {
            ClientWorldMessage::SaveGuildEmblemClient(CmsgSaveGuildEmblem::decode_body(body)?)
        }
        CmsgGuildRank::OPCODE => ClientWorldMessage::GuildRank(CmsgGuildRank::decode_body(body)?),
        CmsgGuildAddRank::OPCODE => {
            ClientWorldMessage::GuildAddRank(CmsgGuildAddRank::decode_body(body)?)
        }
        CmsgGuildDelRank::OPCODE => {
            ClientWorldMessage::GuildDelRank(CmsgGuildDelRank::decode_body(body)?)
        }
        CmsgGuildSetPublicNote::OPCODE => {
            ClientWorldMessage::GuildSetPublicNote(CmsgGuildSetPublicNote::decode_body(body)?)
        }
        CmsgGuildSetOfficerNote::OPCODE => {
            ClientWorldMessage::GuildSetOfficerNote(CmsgGuildSetOfficerNote::decode_body(body)?)
        }
        CmsgGuildInfoText::OPCODE => {
            ClientWorldMessage::GuildInfoText(CmsgGuildInfoText::decode_body(body)?)
        }
        CmsgGuildPermissions::OPCODE => {
            ClientWorldMessage::GuildPermissionsClient(CmsgGuildPermissions::decode_body(body)?)
        }
        CmsgGuildEventLogQuery::OPCODE => {
            ClientWorldMessage::GuildEventLogQueryClient(CmsgGuildEventLogQuery::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_guild_bank_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgGuildBankerActivate::OPCODE => {
            ClientWorldMessage::GuildBankerActivate(CmsgGuildBankerActivate::decode_body(body)?)
        }
        CmsgGuildBankQueryTab::OPCODE => {
            ClientWorldMessage::GuildBankQueryTab(CmsgGuildBankQueryTab::decode_body(body)?)
        }
        CmsgGuildBankSwapItems::OPCODE => {
            ClientWorldMessage::GuildBankSwapItems(CmsgGuildBankSwapItems::decode_body(body)?)
        }
        CmsgGuildBankBuyTab::OPCODE => {
            ClientWorldMessage::GuildBankBuyTab(CmsgGuildBankBuyTab::decode_body(body)?)
        }
        CmsgGuildBankUpdateTab::OPCODE => {
            ClientWorldMessage::GuildBankUpdateTab(CmsgGuildBankUpdateTab::decode_body(body)?)
        }
        CmsgGuildBankDepositMoney::OPCODE => {
            ClientWorldMessage::GuildBankDepositMoney(CmsgGuildBankDepositMoney::decode_body(body)?)
        }
        CmsgGuildBankWithdrawMoney::OPCODE => ClientWorldMessage::GuildBankWithdrawMoney(
            CmsgGuildBankWithdrawMoney::decode_body(body)?,
        ),
        CmsgGuildBankLogQuery::OPCODE => {
            ClientWorldMessage::GuildBankLogQueryClient(CmsgGuildBankLogQuery::decode_body(body)?)
        }
        CmsgGuildBankMoneyWithdrawn::OPCODE => ClientWorldMessage::GuildBankMoneyWithdrawnClient(
            CmsgGuildBankMoneyWithdrawn::decode_body(body)?,
        ),
        CmsgGuildBankTextQuery::OPCODE => {
            ClientWorldMessage::GuildBankTextQueryClient(CmsgGuildBankTextQuery::decode_body(body)?)
        }
        CmsgSetGuildBankText::OPCODE => {
            ClientWorldMessage::SetGuildBankText(CmsgSetGuildBankText::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_guild_petition_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgPetitionShowlist::OPCODE => {
            ClientWorldMessage::PetitionShowlist(CmsgPetitionShowlist::decode_body(body)?)
        }
        CmsgPetitionBuy::OPCODE => {
            ClientWorldMessage::PetitionBuy(CmsgPetitionBuy::decode_body(body)?)
        }
        CmsgPetitionShowSignatures::OPCODE => ClientWorldMessage::PetitionShowSignatures(
            CmsgPetitionShowSignatures::decode_body(body)?,
        ),
        CmsgPetitionSign::OPCODE => {
            ClientWorldMessage::PetitionSign(CmsgPetitionSign::decode_body(body)?)
        }
        MsgPetitionDecline::CLIENT_OPCODE => {
            ClientWorldMessage::PetitionDeclineClient(MsgPetitionDecline::decode_body(body)?)
        }
        CmsgOfferPetition::OPCODE => {
            ClientWorldMessage::OfferPetition(CmsgOfferPetition::decode_body(body)?)
        }
        CmsgTurnInPetition::OPCODE => {
            ClientWorldMessage::TurnInPetition(CmsgTurnInPetition::decode_body(body)?)
        }
        CmsgPetitionQuery::OPCODE => {
            ClientWorldMessage::PetitionQuery(CmsgPetitionQuery::decode_body(body)?)
        }
        MsgTabardVendorActivate::CLIENT_OPCODE => ClientWorldMessage::TabardVendorActivateClient(
            MsgTabardVendorActivate::decode_body(body)?,
        ),
        MsgPetitionRename::CLIENT_OPCODE => {
            ClientWorldMessage::PetitionRenameClient(MsgPetitionRename::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_pet_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgPetNameQuery::OPCODE => {
            ClientWorldMessage::PetNameQuery(CmsgPetNameQuery::decode_body(body)?)
        }
        CmsgPetSetAction::OPCODE => {
            ClientWorldMessage::PetSetAction(CmsgPetSetAction::decode_body(body)?)
        }
        CmsgPetAction::OPCODE => ClientWorldMessage::PetAction(CmsgPetAction::decode_body(body)?),
        CmsgPetAbandon::OPCODE => {
            ClientWorldMessage::PetAbandon(CmsgPetAbandon::decode_body(body)?)
        }
        CmsgPetRename::OPCODE => ClientWorldMessage::PetRename(CmsgPetRename::decode_body(body)?),
        CmsgPetCancelAura::OPCODE => {
            ClientWorldMessage::PetCancelAura(CmsgPetCancelAura::decode_body(body)?)
        }
        CmsgListStabledPets::OPCODE => {
            ClientWorldMessage::ListStabledPetsClient(CmsgListStabledPets::decode_body(body)?)
        }
        CmsgStablePet::OPCODE => ClientWorldMessage::StablePet(CmsgStablePet::decode_body(body)?),
        CmsgUnstablePet::OPCODE => {
            ClientWorldMessage::UnstablePet(CmsgUnstablePet::decode_body(body)?)
        }
        CmsgBuyStableSlot::OPCODE => {
            ClientWorldMessage::BuyStableSlot(CmsgBuyStableSlot::decode_body(body)?)
        }
        CmsgStableSwapPet::OPCODE => {
            ClientWorldMessage::StableSwapPet(CmsgStableSwapPet::decode_body(body)?)
        }
        CmsgRequestPetInfo::OPCODE => {
            ClientWorldMessage::RequestPetInfo(CmsgRequestPetInfo::decode_body(body)?)
        }
        CmsgPetStopAttack::OPCODE => {
            ClientWorldMessage::PetStopAttack(CmsgPetStopAttack::decode_body(body)?)
        }
        CmsgPetSpellAutocast::OPCODE => {
            ClientWorldMessage::PetSpellAutocast(CmsgPetSpellAutocast::decode_body(body)?)
        }
        CmsgPetLearnTalent::OPCODE => {
            ClientWorldMessage::PetLearnTalent(CmsgPetLearnTalent::decode_body(body)?)
        }
        CmsgDismissCritter::OPCODE => {
            ClientWorldMessage::DismissCritter(CmsgDismissCritter::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_progression_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgSetFactionAtwar::OPCODE => {
            ClientWorldMessage::SetFactionAtwar(CmsgSetFactionAtwar::decode_body(body)?)
        }
        CmsgSetFactionInactive::OPCODE => {
            ClientWorldMessage::SetFactionInactive(CmsgSetFactionInactive::decode_body(body)?)
        }
        CmsgSetWatchedFaction::OPCODE => {
            ClientWorldMessage::SetWatchedFaction(CmsgSetWatchedFaction::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_gossip_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgGossipHello::OPCODE => {
            ClientWorldMessage::GossipHello(CmsgGossipHello::decode_body(body)?)
        }
        CmsgGossipSelectOption::OPCODE => {
            ClientWorldMessage::GossipSelectOption(CmsgGossipSelectOption::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_quest_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgQuestQuery::OPCODE => {
            ClientWorldMessage::QuestQuery(CmsgQuestQuery::decode_body(body)?)
        }
        CmsgQuestgiverStatusQuery::OPCODE => {
            ClientWorldMessage::QuestgiverStatusQuery(CmsgQuestgiverStatusQuery::decode_body(body)?)
        }
        CmsgQuestgiverHello::OPCODE => {
            ClientWorldMessage::QuestgiverHello(CmsgQuestgiverHello::decode_body(body)?)
        }
        CmsgQuestgiverQueryQuest::OPCODE => {
            ClientWorldMessage::QuestgiverQueryQuest(CmsgQuestgiverQueryQuest::decode_body(body)?)
        }
        CmsgQuestgiverAcceptQuest::OPCODE => {
            ClientWorldMessage::QuestgiverAcceptQuest(CmsgQuestgiverAcceptQuest::decode_body(body)?)
        }
        CmsgQuestgiverCompleteQuest::OPCODE => ClientWorldMessage::QuestgiverCompleteQuest(
            CmsgQuestgiverCompleteQuest::decode_body(body)?,
        ),
        CmsgQuestgiverRequestReward::OPCODE => ClientWorldMessage::QuestgiverRequestReward(
            CmsgQuestgiverRequestReward::decode_body(body)?,
        ),
        CmsgQuestgiverChooseReward::OPCODE => ClientWorldMessage::QuestgiverChooseReward(
            CmsgQuestgiverChooseReward::decode_body(body)?,
        ),
        CmsgQuestConfirmAccept::OPCODE => {
            ClientWorldMessage::QuestConfirmAccept(CmsgQuestConfirmAccept::decode_body(body)?)
        }
        CmsgPushQuestToParty::OPCODE => {
            ClientWorldMessage::PushQuestToParty(CmsgPushQuestToParty::decode_body(body)?)
        }
        CmsgQuestPoiQuery::OPCODE => {
            ClientWorldMessage::QuestPoiQuery(CmsgQuestPoiQuery::decode_body(body)?)
        }
        CmsgQuestPushResult::OPCODE => {
            ClientWorldMessage::QuestPushResultClient(CmsgQuestPushResult::decode_body(body)?)
        }
        CmsgQuestgiverStatusMultipleQuery::OPCODE => {
            ClientWorldMessage::QuestgiverStatusMultipleQuery(
                CmsgQuestgiverStatusMultipleQuery::decode_body(body)?,
            )
        }
        CmsgQueryQuestsCompleted::OPCODE => {
            ClientWorldMessage::QueryQuestsCompleted(CmsgQueryQuestsCompleted::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_auction_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgAuctionHello::OPCODE => {
            ClientWorldMessage::AuctionHello(CmsgAuctionHello::decode_body(body)?)
        }
        CmsgAuctionListItems::OPCODE => {
            ClientWorldMessage::AuctionListItems(CmsgAuctionListItems::decode_body(body)?)
        }
        CmsgAuctionListOwnerItems::OPCODE => {
            ClientWorldMessage::AuctionListOwnerItems(CmsgAuctionListOwnerItems::decode_body(body)?)
        }
        CmsgAuctionPlaceBid::OPCODE => {
            ClientWorldMessage::AuctionPlaceBid(CmsgAuctionPlaceBid::decode_body(body)?)
        }
        CmsgAuctionListBidderItems::OPCODE => ClientWorldMessage::AuctionListBidderItems(
            CmsgAuctionListBidderItems::decode_body(body)?,
        ),
        CmsgAuctionListPendingSales::OPCODE => ClientWorldMessage::AuctionListPendingSales(
            CmsgAuctionListPendingSales::decode_body(body)?,
        ),
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_trade_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgInitiateTrade::OPCODE => {
            ClientWorldMessage::InitiateTrade(CmsgInitiateTrade::decode_body(body)?)
        }
        CmsgBeginTrade::OPCODE => {
            ClientWorldMessage::BeginTrade(CmsgBeginTrade::decode_body(body)?)
        }
        CmsgBusyTrade::OPCODE => ClientWorldMessage::BusyTrade(CmsgBusyTrade::decode_body(body)?),
        CmsgIgnoreTrade::OPCODE => {
            ClientWorldMessage::IgnoreTrade(CmsgIgnoreTrade::decode_body(body)?)
        }
        CmsgAcceptTrade::OPCODE => {
            ClientWorldMessage::AcceptTrade(CmsgAcceptTrade::decode_body(body)?)
        }
        CmsgUnacceptTrade::OPCODE => {
            ClientWorldMessage::UnacceptTrade(CmsgUnacceptTrade::decode_body(body)?)
        }
        CmsgCancelTrade::OPCODE => {
            ClientWorldMessage::CancelTrade(CmsgCancelTrade::decode_body(body)?)
        }
        CmsgSetTradeItem::OPCODE => {
            ClientWorldMessage::SetTradeItem(CmsgSetTradeItem::decode_body(body)?)
        }
        CmsgClearTradeItem::OPCODE => {
            ClientWorldMessage::ClearTradeItem(CmsgClearTradeItem::decode_body(body)?)
        }
        CmsgSetTradeGold::OPCODE => {
            ClientWorldMessage::SetTradeGold(CmsgSetTradeGold::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_loot_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    let message = match opcode.value() {
        CmsgAutostoreLootItem::OPCODE => {
            ClientWorldMessage::AutostoreLootItem(CmsgAutostoreLootItem::decode_body(body)?)
        }
        CmsgStoreLootInSlot::OPCODE => {
            ClientWorldMessage::StoreLootInSlot(CmsgStoreLootInSlot::decode_body(body)?)
        }
        CmsgLoot::OPCODE => ClientWorldMessage::Loot(CmsgLoot::decode_body(body)?),
        CmsgLootMoney::OPCODE => ClientWorldMessage::LootMoney(CmsgLootMoney::decode_body(body)?),
        CmsgLootRelease::OPCODE => {
            ClientWorldMessage::LootRelease(CmsgLootRelease::decode_body(body)?)
        }
        value if value == MsgRandomRollClient::OPCODE => {
            ClientWorldMessage::RandomRollClient(MsgRandomRollClient::decode_body(body)?)
        }
        CmsgLootRoll::OPCODE => ClientWorldMessage::LootRoll(CmsgLootRoll::decode_body(body)?),
        CmsgLootMasterGive::OPCODE => {
            ClientWorldMessage::LootMasterGive(CmsgLootMasterGive::decode_body(body)?)
        }
        CmsgOptOutOfLoot::OPCODE => {
            ClientWorldMessage::OptOutOfLoot(CmsgOptOutOfLoot::decode_body(body)?)
        }
        _ => return Ok(None),
    };
    Ok(Some(message))
}

fn decode_client_vendor_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    if opcode.value() == CmsgListInventory::OPCODE {
        return Ok(Some(ClientWorldMessage::ListInventory(
            CmsgListInventory::decode_body(body)?,
        )));
    }
    if opcode.value() == CmsgSellItem::OPCODE {
        return Ok(Some(ClientWorldMessage::SellItem(
            CmsgSellItem::decode_body(body)?,
        )));
    }
    if opcode.value() == CmsgBuyItem::OPCODE {
        return Ok(Some(ClientWorldMessage::BuyItem(CmsgBuyItem::decode_body(
            body,
        )?)));
    }
    if opcode.value() == CmsgBuyItemInSlot::OPCODE {
        return Ok(Some(ClientWorldMessage::BuyItemInSlot(
            CmsgBuyItemInSlot::decode_body(body)?,
        )));
    }
    if opcode.value() == CmsgTrainerList::OPCODE {
        return Ok(Some(ClientWorldMessage::TrainerList(
            CmsgTrainerList::decode_body(body)?,
        )));
    }
    if opcode.value() == CmsgTrainerBuySpell::OPCODE {
        return Ok(Some(ClientWorldMessage::TrainerBuySpell(
            CmsgTrainerBuySpell::decode_body(body)?,
        )));
    }
    if opcode.value() == CmsgBankerActivate::OPCODE {
        return Ok(Some(ClientWorldMessage::BankerActivate(
            CmsgBankerActivate::decode_body(body)?,
        )));
    }
    if opcode.value() == CmsgBuyBankSlot::OPCODE {
        return Ok(Some(ClientWorldMessage::BuyBankSlot(
            CmsgBuyBankSlot::decode_body(body)?,
        )));
    }
    if opcode.value() == CmsgAuctionSellItem::OPCODE {
        return Ok(Some(ClientWorldMessage::AuctionSellItem(
            CmsgAuctionSellItem::decode_body(body)?,
        )));
    }
    if opcode.value() == CmsgAutostoreBankItem::OPCODE {
        return Ok(Some(ClientWorldMessage::AutostoreBankItem(
            CmsgAutostoreBankItem::decode_body(body)?,
        )));
    }
    if opcode.value() == CmsgAutobankItem::OPCODE {
        return Ok(Some(ClientWorldMessage::AutobankItem(
            CmsgAutobankItem::decode_body(body)?,
        )));
    }
    if opcode.value() == CmsgBuybackItem::OPCODE {
        return Ok(Some(ClientWorldMessage::BuybackItem(
            CmsgBuybackItem::decode_body(body)?,
        )));
    }
    if opcode.value() == CmsgRepairItem::OPCODE {
        return Ok(Some(ClientWorldMessage::RepairItem(
            CmsgRepairItem::decode_body(body)?,
        )));
    }
    Ok(None)
}

#[expect(
    clippy::too_many_lines,
    reason = "one opcode chain routes admitted inventory messages to their owner decoders"
)]
fn decode_client_inventory_body(
    opcode: ClientOpcode,
    body: &[u8],
) -> Result<Option<ClientWorldMessage>, DispatchError> {
    if opcode.value() == CmsgUseItem::OPCODE {
        return Ok(Some(ClientWorldMessage::UseItem(CmsgUseItem::decode_body(
            body,
        )?)));
    }
    if opcode.value() == u32::from(CmsgOpenItem::OPCODE) {
        return Ok(Some(ClientWorldMessage::OpenItem(
            CmsgOpenItem::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgReadItem::OPCODE) {
        return Ok(Some(ClientWorldMessage::ReadItem(
            CmsgReadItem::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgAutoStoreGroundItem::OPCODE) {
        return Ok(Some(ClientWorldMessage::AutoStoreGroundItem(
            CmsgAutoStoreGroundItem::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgAutoEquipItem::OPCODE) {
        return Ok(Some(ClientWorldMessage::AutoEquipItem(
            CmsgAutoEquipItem::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgAutoStoreBagItem::OPCODE) {
        return Ok(Some(ClientWorldMessage::AutoStoreBagItem(
            CmsgAutoStoreBagItem::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgSwapItem::OPCODE) {
        return Ok(Some(ClientWorldMessage::SwapItem(
            CmsgSwapItem::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgSwapInvItem::OPCODE) {
        return Ok(Some(ClientWorldMessage::SwapInvItem(
            CmsgSwapInvItem::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgSplitItem::OPCODE) {
        return Ok(Some(ClientWorldMessage::SplitItem(
            CmsgSplitItem::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgAutoEquipItemSlot::OPCODE) {
        return Ok(Some(ClientWorldMessage::AutoEquipItemSlot(
            CmsgAutoEquipItemSlot::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgDestroyItem::OPCODE) {
        return Ok(Some(ClientWorldMessage::DestroyItem(
            CmsgDestroyItem::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgInspect::OPCODE) {
        return Ok(Some(ClientWorldMessage::Inspect(CmsgInspect::decode_body(
            body,
        )?)));
    }
    if opcode.value() == u32::from(CmsgSetAmmo::OPCODE) {
        return Ok(Some(ClientWorldMessage::SetAmmo(CmsgSetAmmo::decode_body(
            body,
        )?)));
    }
    if opcode.value() == u32::from(CmsgSocketGems::OPCODE) {
        return Ok(Some(ClientWorldMessage::SocketGems(
            CmsgSocketGems::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgWrapItem::OPCODE) {
        return Ok(Some(ClientWorldMessage::WrapItem(
            CmsgWrapItem::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgToggleHelm::OPCODE) {
        return Ok(Some(ClientWorldMessage::ToggleHelm(
            CmsgToggleHelm::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgToggleCloak::OPCODE) {
        return Ok(Some(ClientWorldMessage::ToggleCloak(
            CmsgToggleCloak::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgItemRefundInfo::OPCODE) {
        return Ok(Some(ClientWorldMessage::ItemRefundInfo(
            CmsgItemRefundInfo::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgItemRefund::OPCODE) {
        return Ok(Some(ClientWorldMessage::ItemRefund(
            CmsgItemRefund::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgEquipmentSetSave::OPCODE) {
        return Ok(Some(ClientWorldMessage::EquipmentSetSave(
            CmsgEquipmentSetSave::decode_body(body)?,
        )));
    }
    if opcode.value() == u32::from(CmsgEquipmentSetUse::OPCODE) {
        return Ok(Some(ClientWorldMessage::EquipmentSetUse(
            CmsgEquipmentSetUse::decode_body(body)?,
        )));
    }
    Ok(None)
}

fn decode_client_spell_body(
    opcode: ClientOpcode,
    body: &[u8],
    canonical_name: &'static str,
) -> Result<ClientWorldMessage, DispatchError> {
    match opcode.value() {
        CmsgCastSpell::OPCODE => Ok(ClientWorldMessage::CastSpell(CmsgCastSpell::decode_body(
            body,
        )?)),
        CmsgCancelCast::OPCODE => Ok(ClientWorldMessage::CancelCast(CmsgCancelCast::decode_body(
            body,
        )?)),
        CmsgCancelChanneling::OPCODE => Ok(ClientWorldMessage::CancelChanneling(
            CmsgCancelChanneling::decode_body(body)?,
        )),
        CmsgPetCastSpell::OPCODE => Ok(ClientWorldMessage::PetCastSpell(
            CmsgPetCastSpell::decode_body(body)?,
        )),
        CmsgSpellClick::OPCODE => Ok(ClientWorldMessage::SpellClick(CmsgSpellClick::decode_body(
            body,
        )?)),
        CmsgUpdateMissileTrajectory::OPCODE => Ok(ClientWorldMessage::UpdateMissileTrajectory(
            CmsgUpdateMissileTrajectory::decode_body(body)?,
        )),
        CmsgUpdateProjectilePosition::OPCODE => Ok(ClientWorldMessage::UpdateProjectilePosition(
            CmsgUpdateProjectilePosition::decode_body(body)?,
        )),
        CmsgCancelAura::OPCODE => Ok(ClientWorldMessage::CancelAura(CmsgCancelAura::decode_body(
            body,
        )?)),
        CmsgCancelAutoRepeatSpell::OPCODE => Ok(ClientWorldMessage::CancelAutoRepeatSpell(
            CmsgCancelAutoRepeatSpell::decode_body(body)?,
        )),
        CmsgFarSight::OPCODE => Ok(ClientWorldMessage::FarSight(CmsgFarSight::decode_body(
            body,
        )?)),
        CmsgCancelGrowthAura::OPCODE => Ok(ClientWorldMessage::CancelGrowthAura(
            CmsgCancelGrowthAura::decode_body(body)?,
        )),
        CmsgSummonResponse::OPCODE => Ok(ClientWorldMessage::SummonResponse(
            CmsgSummonResponse::decode_body(body)?,
        )),
        CmsgCancelTempEnchantment::OPCODE => Ok(ClientWorldMessage::CancelTempEnchantment(
            CmsgCancelTempEnchantment::decode_body(body)?,
        )),
        CmsgGetMirrorimageData::OPCODE => Ok(ClientWorldMessage::GetMirrorimageData(
            CmsgGetMirrorimageData::decode_body(body)?,
        )),
        CmsgTotemDestroyed::OPCODE => Ok(ClientWorldMessage::TotemDestroyed(
            CmsgTotemDestroyed::decode_body(body)?,
        )),
        CmsgUnlearnSkill::OPCODE => Ok(ClientWorldMessage::UnlearnSkill(
            CmsgUnlearnSkill::decode_body(body)?,
        )),
        CmsgSkillBuyStep::OPCODE => Ok(ClientWorldMessage::SkillBuyStep(
            CmsgSkillBuyStep::decode_body(body)?,
        )),
        CmsgSkillBuyRank::OPCODE => Ok(ClientWorldMessage::SkillBuyRank(
            CmsgSkillBuyRank::decode_body(body)?,
        )),
        CmsgLearnTalent::OPCODE => Ok(ClientWorldMessage::LearnTalent(
            CmsgLearnTalent::decode_body(body)?,
        )),
        CmsgTalentWipeConfirmClient::OPCODE => Ok(ClientWorldMessage::TalentWipeConfirm(
            CmsgTalentWipeConfirmClient::decode_body(body)?,
        )),
        CmsgLearnPreviewTalents::OPCODE => Ok(ClientWorldMessage::LearnPreviewTalents(
            CmsgLearnPreviewTalents::decode_body(body)?,
        )),
        CmsgLearnPreviewTalentsPet::OPCODE => Ok(ClientWorldMessage::LearnPreviewTalentsPet(
            CmsgLearnPreviewTalentsPet::decode_body(body)?,
        )),
        _ => decode_client_query_body(opcode, body, canonical_name),
    }
}

fn decode_client_query_body(
    opcode: ClientOpcode,
    body: &[u8],
    canonical_name: &'static str,
) -> Result<ClientWorldMessage, DispatchError> {
    match opcode.value() {
        CmsgAreaSpiritHealerQuery::OPCODE => Ok(ClientWorldMessage::AreaSpiritHealerQuery(
            CmsgAreaSpiritHealerQuery::decode_body(body)?,
        )),
        CmsgCorpseMapPositionQuery::OPCODE => Ok(ClientWorldMessage::CorpseMapPositionQuery(
            CmsgCorpseMapPositionQuery::decode_body(body)?,
        )),
        CmsgCorpseQuery::OPCODE => Ok(ClientWorldMessage::CorpseQuery(
            CmsgCorpseQuery::decode_body(body)?,
        )),
        CmsgCreatureQuery::OPCODE => Ok(ClientWorldMessage::CreatureQuery(
            CmsgCreatureQuery::decode_body(body)?,
        )),
        CmsgGameobjectQuery::OPCODE => Ok(ClientWorldMessage::GameobjectQuery(
            CmsgGameobjectQuery::decode_body(body)?,
        )),
        CmsgItemNameQuery::OPCODE => Ok(ClientWorldMessage::ItemNameQuery(
            CmsgItemNameQuery::decode_body(body)?,
        )),
        CmsgItemQuerySingle::OPCODE => Ok(ClientWorldMessage::ItemQuerySingle(
            CmsgItemQuerySingle::decode_body(body)?,
        )),
        CmsgItemTextQuery::OPCODE => Ok(ClientWorldMessage::ItemTextQuery(
            CmsgItemTextQuery::decode_body(body)?,
        )),
        CmsgNameQuery::OPCODE => Ok(ClientWorldMessage::NameQuery(CmsgNameQuery::decode_body(
            body,
        )?)),
        CmsgNpcTextQuery::OPCODE => Ok(ClientWorldMessage::NpcTextQuery(
            CmsgNpcTextQuery::decode_body(body)?,
        )),
        CmsgPageTextQuery::OPCODE => Ok(ClientWorldMessage::PageTextQuery(
            CmsgPageTextQuery::decode_body(body)?,
        )),
        CmsgQueryTime::OPCODE => Ok(ClientWorldMessage::QueryTime(CmsgQueryTime::decode_body(
            body,
        )?)),
        CmsgWorldStateUiTimerUpdate::OPCODE => Ok(ClientWorldMessage::WorldStateUiTimerUpdate(
            CmsgWorldStateUiTimerUpdate::decode_body(body)?,
        )),
        CmsgLfgGetStatus::OPCODE => Ok(ClientWorldMessage::LfgGetStatus(
            CmsgLfgGetStatus::decode_body(body)?,
        )),
        CmsgLfgJoin::OPCODE => Ok(ClientWorldMessage::LfgJoin(CmsgLfgJoin::decode_body(body)?)),
        CmsgLfgLeave::OPCODE => Ok(ClientWorldMessage::LfgLeave(CmsgLfgLeave::decode_body(
            body,
        )?)),
        CmsgSearchLfgJoin::OPCODE => Ok(ClientWorldMessage::SearchLfgJoin(
            CmsgSearchLfgJoin::decode_body(body)?,
        )),
        CmsgSearchLfgLeave::OPCODE => Ok(ClientWorldMessage::SearchLfgLeave(
            CmsgSearchLfgLeave::decode_body(body)?,
        )),
        CmsgLfgProposalResult::OPCODE => Ok(ClientWorldMessage::LfgProposalResult(
            CmsgLfgProposalResult::decode_body(body)?,
        )),
        CmsgSetLfgComment::OPCODE => Ok(ClientWorldMessage::SetLfgComment(
            CmsgSetLfgComment::decode_body(body)?,
        )),
        CmsgLfgSetRoles::OPCODE => Ok(ClientWorldMessage::LfgSetRoles(
            CmsgLfgSetRoles::decode_body(body)?,
        )),
        CmsgLfgSetBootVote::OPCODE => Ok(ClientWorldMessage::LfgSetBootVote(
            CmsgLfgSetBootVote::decode_body(body)?,
        )),
        CmsgLfdPlayerLockInfoRequest::OPCODE => Ok(ClientWorldMessage::LfdPlayerLockInfoRequest(
            CmsgLfdPlayerLockInfoRequest::decode_body(body)?,
        )),
        _ => Err(DispatchError::ClientCodecNotRouted {
            opcode,
            canonical_name,
        }),
    }
}

/// Prepared server body with exact encoded size and opcode.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct PreparedServerBody {
    opcode: ServerOpcode,
    body: Vec<u8>,
}

impl PreparedServerBody {
    /// Returns the server opcode prepared with this body.
    pub const fn opcode(&self) -> ServerOpcode {
        self.opcode
    }

    /// Borrows complete body bytes, excluding opcode and frame header.
    #[must_use]
    pub fn body(&self) -> &[u8] {
        &self.body
    }

    /// Returns exact encoded body length.
    #[must_use]
    pub fn body_len(&self) -> usize {
        self.body.len()
    }

    /// Consumes prepared body and returns its bytes.
    #[must_use]
    pub fn into_body(self) -> Vec<u8> {
        self.body
    }
}

/// One typed result for a length-delimited movement child.
#[expect(
    clippy::large_enum_variant,
    reason = "boxing typed children would add infallible allocations to decode paths"
)]
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub enum MiniMoveDispatch {
    /// Child opcode resolved to a typed server message.
    Typed(ServerWorldMessage),
    /// Unknown opcode; original bounded child record is retained exactly.
    Unknown(MiniMoveMessage),
}

/// One successfully decoded server-to-client world body.
#[expect(
    clippy::large_enum_variant,
    reason = "Boxing owned payloads would add infallible allocations to decode paths"
)]
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub enum ServerWorldMessage {
    /// One ordinary typed server payload.
    Payload(ServerWorldPayload),
    /// A typed compound sequence of server payloads.
    MultiplePackets(SmsgMultiplePackets),
}

impl ServerWorldMessage {
    /// Returns the exact server opcode represented by this message.
    pub const fn opcode(&self) -> ServerOpcode {
        match self {
            Self::Payload(payload) => payload.opcode(),
            Self::MultiplePackets(_) => ServerOpcode::new(SmsgMultiplePackets::OPCODE),
        }
    }

    /// Prepares this owned message as complete body bytes, excluding frame header.
    ///
    /// Compression happens once; returned bytes provide exact size for framing.
    /// No partial body escapes on failure.
    ///
    /// # Errors
    /// Returns payload/envelope errors or [`FrameError::ServerFrameTooLarge`].
    #[must_use = "handle world body preparation errors"]
    pub fn prepare_body(
        self,
        compression_level: ZlibCompressionLevel,
    ) -> Result<PreparedServerBody, DispatchError> {
        let opcode = self.opcode();
        let body = match self {
            Self::Payload(payload) => payload.encode_body(compression_level)?,
            Self::MultiplePackets(message) => {
                match message.encode_body_with_limit(compression_level, SERVER_BODY_MAXIMUM) {
                    Ok(body) => body,
                    Err(EnvelopeError::EncodedBodyLimitExceeded { attempted, maximum }) => {
                        return Err(FrameError::ServerFrameTooLarge {
                            body_length: attempted,
                            maximum,
                        }
                        .into());
                    }
                    Err(source) => return Err(DispatchError::Envelope(source)),
                }
            }
        };
        validate_server_body_length(body.len())?;
        Ok(PreparedServerBody { opcode, body })
    }

    /// Encodes this owned message as body bytes, excluding opcode and frame header.
    ///
    /// # Errors
    /// Returns payload/envelope errors or [`FrameError::ServerFrameTooLarge`].
    #[must_use = "handle world body encoding errors"]
    pub fn encode_body(
        self,
        compression_level: ZlibCompressionLevel,
    ) -> Result<Vec<u8>, DispatchError> {
        self.prepare_body(compression_level)
            .map(PreparedServerBody::into_body)
    }
}

/// Decodes one complete server-to-client world body through typed dispatch.
///
/// The complete supplied body is consumed. Context slices are traversed in
/// wire order, including nested `SMSG_MULTIPLE_PACKETS` children; caller data
/// remains borrowed and unchanged. A server body larger than existing frame
/// maximum is rejected before parsing.
///
/// # Errors
/// Returns catalog direction/status, payload, envelope, context, trailing-byte,
/// or server-frame-limit errors with typed sources.
#[must_use = "handle world dispatch errors"]
pub fn decode_server_body(
    opcode: ServerOpcode,
    body: &[u8],
    limits: &WorldDecodeLimits,
    context: &ServerDecodeContext<'_>,
) -> Result<ServerWorldMessage, DispatchError> {
    let mut cursor = ServerDecodeCursor::new(*context);
    let message = decode_server_body_with_cursor(opcode, body, limits, &mut cursor)?;
    cursor.finish().map_err(DispatchError::ServerPayload)?;
    Ok(message)
}

fn decode_server_body_with_cursor(
    opcode: ServerOpcode,
    body: &[u8],
    limits: &WorldDecodeLimits,
    cursor: &mut ServerDecodeCursor<'_>,
) -> Result<ServerWorldMessage, DispatchError> {
    validate_server_body_length(body.len())?;
    resolve_server_opcode(opcode)?;

    if opcode.value() == SmsgMultiplePackets::OPCODE {
        return SmsgMultiplePackets::decode_body_with_cursor(body, limits, cursor)
            .map(ServerWorldMessage::MultiplePackets)
            .map_err(DispatchError::Envelope);
    }

    let mut reader = Reader::new(body);
    let payload =
        ServerWorldPayload::decode_from_reader_with_context(opcode, &mut reader, limits, cursor)?;
    reader.finish()?;
    Ok(ServerWorldMessage::Payload(payload))
}

/// Dispatches one typed movement-envelope message's length-delimited children.
///
/// This one-layer adapter consumes SPEC-013 owner values without cloning their
/// records. Nested movement envelopes remain typed owner values and can be
/// traversed by repeating this call. One context cursor spans all records and
/// nested `SMSG_MULTIPLE_PACKETS` children.
///
/// # Errors
/// Returns a typed failure for a non-movement envelope, known-unimplemented,
/// wrong-direction, malformed, or implemented-but-unrouted children. Unknown
/// opcodes are returned with their original raw record.
#[must_use = "handle mini-move dispatch results"]
pub fn decode_mini_move_envelope(
    message: ServerWorldMessage,
    limits: &WorldDecodeLimits,
    context: &ServerDecodeContext<'_>,
) -> Result<Vec<MiniMoveDispatch>, DispatchError> {
    let envelope_opcode = message.opcode();
    let moves = match message {
        ServerWorldMessage::Payload(ServerWorldPayload::SmsgMultipleMoves(moves)) => {
            moves.into_moves()
        }
        ServerWorldMessage::Payload(ServerWorldPayload::SmsgCompressedMoves(moves)) => {
            moves.into_moves()
        }
        _ => {
            return Err(DispatchError::NotMiniMoveEnvelope {
                opcode: envelope_opcode,
            });
        }
    };
    decode_mini_moves(moves, limits, context)
}

/// Dispatches one owned sequence of length-delimited movement child records.
///
/// Nested movement envelopes remain typed one-layer results; one context cursor
/// spans all records and nested `SMSG_MULTIPLE_PACKETS` children.
///
/// # Errors
/// Returns a typed failure for known-unimplemented, wrong-direction, malformed,
/// or implemented-but-unrouted children. Unknown opcodes are returned with
/// their original raw records.
#[must_use = "handle mini-move dispatch results"]
pub fn decode_mini_moves(
    moves: Vec<MiniMoveMessage>,
    limits: &WorldDecodeLimits,
    context: &ServerDecodeContext<'_>,
) -> Result<Vec<MiniMoveDispatch>, DispatchError> {
    let mut cursor = ServerDecodeCursor::new(*context);
    let mut decoded = Vec::new();
    decoded
        .try_reserve_exact(moves.len())
        .map_err(|source| DispatchError::MiniMoveAllocation { source })?;

    for (index, mini_move) in moves.into_iter().enumerate() {
        let opcode = mini_move.opcode();
        if matches!(
            resolve_server_opcode(opcode),
            Err(OpcodeError::UnknownOpcode { .. })
        ) {
            decoded.push(MiniMoveDispatch::Unknown(mini_move));
            continue;
        }

        let message = decode_server_body_with_cursor(opcode, mini_move.body(), limits, &mut cursor)
            .map_err(|source| DispatchError::MiniMoveChild {
                index,
                opcode,
                source: Box::new(source),
            })?;
        decoded.push(MiniMoveDispatch::Typed(message));
    }

    cursor.finish().map_err(DispatchError::ServerPayload)?;
    Ok(decoded)
}

/// Encodes one movement-child layer into owner mini records.
///
/// Typed children use static server-body preparation. Unknown children preserve
/// their original bounded records exactly.
///
/// # Errors
/// Returns child body, mini-length, allocation, or dispatch errors without
/// exposing a partial result.
#[must_use = "handle mini-move encoding errors"]
pub fn encode_mini_moves(
    moves: Vec<MiniMoveDispatch>,
    compression_level: ZlibCompressionLevel,
) -> Result<Vec<MiniMoveMessage>, DispatchError> {
    let mut encoded = Vec::new();
    encoded
        .try_reserve_exact(moves.len())
        .map_err(|source| DispatchError::MiniMoveAllocation { source })?;

    for (index, mini_move) in moves.into_iter().enumerate() {
        match mini_move {
            MiniMoveDispatch::Unknown(original) => encoded.push(original),
            MiniMoveDispatch::Typed(message) => {
                let opcode = message.opcode();
                let prepared = message.prepare_body(compression_level).map_err(|source| {
                    DispatchError::MiniMoveEncode {
                        index,
                        opcode,
                        source: Box::new(source),
                    }
                })?;
                let body =
                    MiniMoveMessage::new(opcode, prepared.into_body()).map_err(|source| {
                        DispatchError::MiniMoveEncode {
                            index,
                            opcode,
                            source: Box::new(DispatchError::Envelope(source)),
                        }
                    })?;
                encoded.push(body);
            }
        }
    }
    Ok(encoded)
}

fn validate_client_body_length(body_length: usize) -> Result<(), DispatchError> {
    if body_length > super::CLIENT_BODY_MAXIMUM {
        return Err(FrameError::ClientFrameTooLarge {
            body_length,
            maximum: super::CLIENT_BODY_MAXIMUM,
        }
        .into());
    }
    Ok(())
}

fn validate_server_body_length(body_length: usize) -> Result<(), DispatchError> {
    if body_length > SERVER_BODY_MAXIMUM {
        return Err(FrameError::ServerFrameTooLarge {
            body_length,
            maximum: SERVER_BODY_MAXIMUM,
        }
        .into());
    }
    Ok(())
}
