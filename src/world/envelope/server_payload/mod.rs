//! Owned typed server-to-client payloads used inside world envelopes.
//!
//! Payload ownership remains with each message family. This sum is an
//! envelope-facing representation, not a replacement for those codecs.

pub use self::error::ServerPayloadError;
use crate::codec::ReadError;
use crate::codec::reader::Reader;
use crate::compression::ZlibCompressionLevel;
use crate::world::envelope::{
    CompressedMoves, CompressedUpdateObject, MultipleMoves, ServerDecodeContext, WorldDecodeLimits,
};
use crate::world::messages::achievement::{
    SmsgAchievementDeleted, SmsgAchievementEarned, SmsgAllAchievementData, SmsgCriteriaDeleted,
    SmsgCriteriaUpdate, SmsgRespondInspectAchievements, SmsgServerFirstAchievement,
};
use crate::world::messages::arena::{
    SmsgArenaError, SmsgArenaTeamChangeFailedQueued, SmsgArenaTeamCommandResult,
    SmsgArenaTeamEvent, SmsgArenaTeamInvite, SmsgArenaTeamQueryResponse, SmsgArenaTeamRoster,
    SmsgArenaTeamStats, SmsgArenaUnitDestroyed, SmsgCommentatorMapInfo, SmsgCommentatorPlayerInfo,
    SmsgCommentatorSkirmishQueueResult1, SmsgCommentatorSkirmishQueueResult2,
    SmsgCommentatorStateChanged, SmsgInspectArenaTeamsServer,
};
use crate::world::messages::auction::{
    SmsgAuctionBidderListResult, SmsgAuctionBidderNotification, SmsgAuctionCommandResult,
    SmsgAuctionHello, SmsgAuctionListPendingSales, SmsgAuctionListResult,
    SmsgAuctionOwnerListResult, SmsgAuctionOwnerNotification, SmsgAuctionRemovedNotification,
};
use crate::world::messages::authentication::{
    AuthenticationError, SmsgAddonInfo, SmsgAuthChallenge, SmsgAuthResponse,
};
use crate::world::messages::battleground::{
    SmsgAreaSpiritHealerTime, SmsgBattlefieldList, SmsgBattlefieldMgrEjectPending,
    SmsgBattlefieldMgrEjected, SmsgBattlefieldMgrEntered, SmsgBattlefieldMgrEntryInvite,
    SmsgBattlefieldMgrQueueInvite, SmsgBattlefieldMgrQueueRequestResponse,
    SmsgBattlefieldMgrStateChange, SmsgBattlefieldPortDenied, SmsgBattlefieldStatus,
    SmsgBattlegroundInfoThrottled, SmsgBattlegroundPlayerJoined, SmsgBattlegroundPlayerLeft,
    SmsgBattlegroundPlayerPositions, SmsgInspectHonorStats, SmsgPvpCredit, SmsgPvpLogData,
    SmsgRemovedFromPvpQueue, SmsgReportPvpAfkResult,
};
use crate::world::messages::calendar::{
    SmsgCalendarArenaTeam, SmsgCalendarClearPendingAction, SmsgCalendarCommandResult,
    SmsgCalendarEventInvite, SmsgCalendarEventInviteAlert, SmsgCalendarEventInviteNotes,
    SmsgCalendarEventInviteNotesAlert, SmsgCalendarEventInviteRemoved,
    SmsgCalendarEventInviteRemovedAlert, SmsgCalendarEventInviteStatusAlert,
    SmsgCalendarEventModeratorStatusAlert, SmsgCalendarEventRemovedAlert, SmsgCalendarEventStatus,
    SmsgCalendarEventUpdatedAlert, SmsgCalendarFilterGuild, SmsgCalendarRaidLockoutAdded,
    SmsgCalendarRaidLockoutRemoved, SmsgCalendarRaidLockoutUpdated, SmsgCalendarSendCalendar,
    SmsgCalendarSendEvent, SmsgCalendarSendNumPending,
};
use crate::world::messages::channel::{
    ChannelError, SmsgAvailableVoiceChannel, SmsgChannelList, SmsgChannelMemberCount,
    SmsgChannelNotify, SmsgComsatConnectFail, SmsgComsatDisconnect, SmsgComsatReconnectTry,
    SmsgVoiceChatStatus, SmsgVoiceParentalControls, SmsgVoiceSessionLeave,
    SmsgVoiceSessionRosterUpdate, SmsgVoiceSetTalkerMuted, SmsgVoicesessionFull,
};
use crate::world::messages::character::{
    SmsgBarberShopResult, SmsgCharCreate, SmsgCharCustomize, SmsgCharDelete, SmsgCharEnum,
    SmsgCharFactionChange, SmsgCharRename, SmsgCharacterLoginFailed, SmsgEnableBarberShop,
    SmsgInvalidPromotionCode, SmsgLoginVerifyWorld, SmsgRealmSplit,
};
use crate::world::messages::chat::{
    SmsgChatNotInParty, SmsgChatPlayerNotFound, SmsgChatRestricted, SmsgChatWrongFaction,
    SmsgDefenseMessage, SmsgEmote, SmsgExpectedSpamRecords, SmsgGmMessageChat, SmsgMessageChat,
    SmsgMotd, SmsgNotification, SmsgServerMessage, SmsgTextEmote, SmsgUserlistAdd,
    SmsgUserlistRemove, SmsgUserlistUpdate,
};
use crate::world::messages::client_settings::{
    SmsgAccountDataTimes, SmsgActionButtons, SmsgClientcacheVersion, SmsgTutorialFlags,
    SmsgUpdateAccountData, SmsgUpdateAccountDataComplete,
};
use crate::world::messages::combat_control::{
    SmsgAiReaction, SmsgAttackStart, SmsgAttackStop, SmsgAttackSwingBadFacing,
    SmsgAttackSwingCantAttack, SmsgAttackSwingDeadTarget, SmsgAttackSwingNotInRange,
    SmsgAttackerStateUpdate, SmsgCancelCombat, SmsgDuelComplete, SmsgDuelCountdown,
    SmsgDuelInBounds, SmsgDuelOutOfBounds, SmsgDuelRequested, SmsgDuelWinner,
    SmsgDurabilityDamageDeath, SmsgEnvironmentalDamageLog, SmsgProcResist,
    SmsgResetRangedCombatTimer, SmsgZoneUnderAttack,
};
use crate::world::messages::combat_log::{
    SmsgCombatEventFailed, SmsgCombatLogMultiple, SmsgDamageCalcLog, SmsgDispelFailed,
    SmsgEnchantmentLog, SmsgHighestThreatUpdate, SmsgPartyKillLog, SmsgPeriodicAuraLog,
    SmsgSpellDamageShield, SmsgSpellDispelLog, SmsgSpellEnergizeLog, SmsgSpellHealLog,
    SmsgSpellInstakillLog, SmsgSpellLogExecute, SmsgSpellLogMiss, SmsgSpellNonMeleeDamageLog,
    SmsgSpellOrDamageImmune, SmsgSpellStealLog, SmsgThreatClear, SmsgThreatRemove,
    SmsgThreatUpdate,
};
use crate::world::messages::console::{SmsgForceActionShow, SmsgGodmode};
use crate::world::messages::dance_minigame::{
    SmsgDanceQueryResponse, SmsgInvalidateDance, SmsgLearnedDanceMoves, SmsgMinigameSetup,
    SmsgMinigameState, SmsgNotifyDance, SmsgPlayDance, SmsgStopDance,
};
use crate::world::messages::death::{
    SmsgCorpseNotInInstance, SmsgCorpseReclaimDelay, SmsgDeathReleaseLoc, SmsgForcedDeathUpdate,
    SmsgPlayerBindError, SmsgPreResurrect, SmsgResurrectFailed, SmsgResurrectRequest,
    SmsgSpiritHealerConfirm,
};
use crate::world::messages::diagnostic::{
    SmsgCheckForBots, SmsgCooldownCheat, SmsgTestDropRateResult,
};
use crate::world::messages::gamemaster::{
    SmsgGmResponseDbError, SmsgGmResponseReceived, SmsgGmResponseStatusUpdate, SmsgGmTicketCreate,
    SmsgGmTicketDeleteTicket, SmsgGmTicketGetTicket, SmsgGmTicketStatusUpdate,
    SmsgGmTicketSystemStatus, SmsgGmTicketUpdateText,
};
use crate::world::messages::gameobject::{
    SmsgAreaTriggerMessage, SmsgDestructibleBuildingDamage, SmsgGameObjectCustomAnimation,
    SmsgGameObjectDespawnAnimation, SmsgGameObjectPageText, SmsgGameObjectResetState,
    SmsgPlayObjectSound,
};
use crate::world::messages::gossip::{
    SmsgGossipComplete, SmsgGossipMessage, SmsgGossipPoi, SmsgNpcTextUpdate,
};
use crate::world::messages::group::{
    GroupError, SmsgEchoPartySquelch, SmsgGroupActionThrottled, SmsgGroupCancel, SmsgGroupDecline,
    SmsgGroupDestroyed, SmsgGroupInvite, SmsgGroupJoinedBattleground, SmsgGroupList,
    SmsgGroupSetLeader, SmsgGroupUninvite, SmsgInstanceDifficulty, SmsgInstanceReset,
    SmsgInstanceResetFailed, SmsgInstanceSaveCreated, SmsgMinimapPing, SmsgNotifyPartySquelch,
    SmsgPartyCommandResult, SmsgPartyMemberStats, SmsgPartyMemberStatsFull, SmsgRaidGroupOnly,
    SmsgRaidInstanceInfo, SmsgRaidInstanceMessage, SmsgRaidReadyCheck, SmsgRaidReadyCheckConfirm,
    SmsgRaidReadyCheckError, SmsgRaidReadyCheckFinished, SmsgRaidTargetUpdate, SmsgRealGroupUpdate,
    SmsgResetFailedNotify, SmsgSetPhaseShift, SmsgSetRaidDifficulty,
    SmsgUpdateInstanceEncounterUnit, SmsgUpdateInstanceOwnership, SmsgUpdateLastInstance,
};
use crate::world::messages::guild::bank::{
    SmsgGuildBankList, SmsgGuildBankLogQuery, SmsgGuildBankMoneyWithdrawn, SmsgGuildBankTextQuery,
};
use crate::world::messages::guild::petition::{
    MsgPetitionDecline, MsgPetitionRename, MsgTabardVendorActivate, SmsgOfferPetitionError,
    SmsgPetitionQueryResponse, SmsgPetitionShowSignatures, SmsgPetitionShowlist,
    SmsgPetitionSignResults, SmsgTurnInPetitionResults,
};
use crate::world::messages::guild::{
    SmsgGuildCommandResult, SmsgGuildDecline, SmsgGuildEvent, SmsgGuildEventLogQuery,
    SmsgGuildInfo, SmsgGuildInvite, SmsgGuildPermissions, SmsgGuildQueryResponse, SmsgGuildRoster,
    SmsgSaveGuildEmblem,
};
use crate::world::messages::inventory::{
    SmsgBuyFailed, SmsgEquipmentSetList, SmsgEquipmentSetSaved, SmsgEquipmentSetUseResult,
    SmsgInventoryChangeFailure, SmsgItemCooldown, SmsgItemEnchantTimeUpdate, SmsgItemPushResult,
    SmsgItemRefundInfoResponse, SmsgItemRefundResult, SmsgItemTimeUpdate, SmsgOpenContainer,
    SmsgReadItemFailed, SmsgReadItemOk, SmsgSocketGemsResult,
};
use crate::world::messages::lfg::{
    KickReasonContext, LfgError, SmsgKickReason, SmsgLfgBootProposalUpdate, SmsgLfgDisabled,
    SmsgLfgJoinResult, SmsgLfgOfferContinue, SmsgLfgPartyInfo, SmsgLfgPlayerInfo,
    SmsgLfgPlayerReward, SmsgLfgProposalUpdate, SmsgLfgQueueStatus, SmsgLfgRoleCheckUpdate,
    SmsgLfgRoleChosen, SmsgLfgUpdateParty, SmsgLfgUpdatePlayer, SmsgLfgUpdateSearch,
    SmsgOpenLfgDungeonFinder, SmsgUpdateLfgList,
};
use crate::world::messages::liveness::{
    SmsgLoginSettimespeed, SmsgLogoutCancelAck, SmsgLogoutComplete, SmsgLogoutResponse, SmsgPong,
    SmsgTimeSyncRequest, SmsgTriggerMovie,
};
use crate::world::messages::loot::{
    MsgRandomRollServer, SmsgLootAllPassed, SmsgLootClearMoney, SmsgLootItemNotify, SmsgLootList,
    SmsgLootMasterList, SmsgLootMoneyNotify, SmsgLootReleaseResponse, SmsgLootRemoved,
    SmsgLootResponse, SmsgLootRoll, SmsgLootRollWon, SmsgLootSlotChanged, SmsgLootStartRoll,
};
use crate::world::messages::mail::{
    SmsgMailListResult, SmsgQueryNextMailTime, SmsgReceivedMail, SmsgSendMailResult,
    SmsgShowMailbox,
};
use crate::world::messages::monster_movement::{
    SmsgFlightSplineSync, SmsgMonsterMove, SmsgMonsterMoveTransport, SplineRate, SplineRateKind,
    SplineState, SplineStateKind,
};
use crate::world::messages::movement_control::{
    ServerCounterKind, ServerMovementKind, ServerRateKind, ServerRateUpdateKind,
    SmsgClientControlUpdate, SmsgCounterCommand, SmsgForceRunSpeedChange, SmsgMoveKnockBack,
    SmsgMoveKnockBackBroadcast, SmsgMoveSetCanTransitionBetweenSwimAndFly, SmsgMoveSetCollisionHgt,
    SmsgMoveTimeSkipped, SmsgMoveUnsetCanTransitionBetweenSwimAndFly, SmsgMovementUpdate,
    SmsgRateCommand, SmsgRateUpdate,
};
use crate::world::messages::object_update::{SmsgDestroyObject, SmsgUpdateObject};
use crate::world::messages::pet::{
    SmsgListStabledPets, SmsgPetActionFeedback, SmsgPetActionSound, SmsgPetBroken,
    SmsgPetDismissSound, SmsgPetGodMode, SmsgPetGuids, SmsgPetLearnedSpell, SmsgPetMode,
    SmsgPetNameInvalid, SmsgPetNameQueryResponse, SmsgPetRenameable, SmsgPetSpells,
    SmsgPetTameFailure, SmsgPetUnlearnedSpell, SmsgPetUpdateComboPoints, SmsgStableResult,
};
use crate::world::messages::player_movement::{
    MsgMoveFallLand, MsgMoveHeartbeat, MsgMoveJump, MsgMoveSetFacing, MsgMoveSetPitch,
    MsgMoveSetRunMode, MsgMoveSetWalkMode, MsgMoveStartAscend, MsgMoveStartDescend,
    MsgMoveStartForward, MsgMoveStartPitchDown, MsgMoveStartPitchUp, MsgMoveStartStrafeLeft,
    MsgMoveStartStrafeRight, MsgMoveStartSwim, MsgMoveStartTurnLeft, MsgMoveStartTurnRight,
    MsgMoveStop, MsgMoveStopAscend, MsgMoveStopPitch, MsgMoveStopStrafe, MsgMoveStopSwim,
    MsgMoveStopTurn, SmsgMoveUpdateCanTransitionBetweenSwimAndFly,
};
use crate::world::messages::presentation::{
    SmsgCameraShake, SmsgChangePlayerDifficultyResult, SmsgForceDisplayUpdate, SmsgGameSpeedSet,
    SmsgGameTimeSet, SmsgGameTimeUpdate, SmsgInitWorldStates, SmsgOverrideLight, SmsgPlayMusic,
    SmsgPlaySound, SmsgPlayTimeWarning, SmsgServerTime, SmsgSetDungeonDifficulty, SmsgSummonCancel,
    SmsgTriggerCinematic, SmsgUpdateWorldState, SmsgWeather,
};
use crate::world::messages::progression::{
    SmsgExplorationExperience, SmsgInitializeFactions, SmsgLevelUpInfo, SmsgLogXpGain,
    SmsgSetFactionAtwar, SmsgSetFactionStanding, SmsgSetFactionVisible, SmsgSetForcedReactions,
    SmsgToggleXpGain,
};
use crate::world::messages::query::{
    SmsgCorpseMapPositionQueryResponse, SmsgCorpseQuery, SmsgCreatureQueryResponse,
    SmsgGameobjectQueryResponse, SmsgInspectResultsUpdate, SmsgInstanceLockWarningQuery,
    SmsgItemNameQueryResponse, SmsgItemQueryMultipleResponse, SmsgItemQuerySingleResponse,
    SmsgItemTextQueryResponse, SmsgNameQueryResponse, SmsgPageTextQueryResponse,
    SmsgQueryTimeResponse, SmsgWorldStateUiTimerUpdate,
};
use crate::world::messages::quest::{
    SmsgQueryQuestsCompletedResponse, SmsgQuestConfirmAccept, SmsgQuestForceRemove,
    SmsgQuestLogFull, SmsgQuestPoiQueryResponse, SmsgQuestPushResult, SmsgQuestQueryResponse,
    SmsgQuestUpdateAddKill, SmsgQuestUpdateAddPvpKill, SmsgQuestUpdateComplete,
    SmsgQuestUpdateFailed, SmsgQuestUpdateFailedTimer, SmsgQuestgiverOfferReward,
    SmsgQuestgiverQuestComplete, SmsgQuestgiverQuestDetails, SmsgQuestgiverQuestFailed,
    SmsgQuestgiverQuestInvalid, SmsgQuestgiverQuestList, SmsgQuestgiverRequestItems,
    SmsgQuestgiverStatus, SmsgQuestgiverStatusMultiple,
};
use crate::world::messages::redirection::{
    SmsgForceSendQueuedPackets, SmsgRedirectClient, SmsgSuspendComms,
};
use crate::world::messages::referral::{
    SmsgProposeLevelGrant, SmsgReferAFriendExpired, SmsgReferAFriendFailure,
};
use crate::world::messages::social::{
    SmsgComplainResult, SmsgContactList, SmsgCrossedInebriationThreshold, SmsgFeatureSystemStatus,
    SmsgFriendStatus, SmsgInvalidatePlayer, SmsgPlayedTime, SmsgRWhois,
    SmsgSetPlayerDeclinedNamesResult, SmsgStandStateUpdate, SmsgTitleEarned, SmsgWho, SmsgWhois,
    SocialError,
};
use crate::world::messages::spell_cast::{SmsgCastFailed, SmsgPetCastFailed, SpellCastError};
use crate::world::messages::spell_cast::{
    SmsgChannelStart, SmsgChannelUpdate, SmsgNotifyDestLocSpellCast, SmsgResumeCastBar,
    SmsgSetProjectilePosition, SmsgSpellDelayed, SmsgSpellFailedOther, SmsgSpellFailure,
    SmsgSpellGo, SmsgSpellStart, SmsgSpellUpdateChainTargets,
};
use crate::world::messages::spell_state::{
    SmsgAddRunePower, SmsgAuraUpdate, SmsgAuraUpdateAll, SmsgBreakTarget, SmsgCancelAutoRepeat,
    SmsgClearCooldown, SmsgClearFarSightImmediate, SmsgClearTarget, SmsgConvertRune,
    SmsgCooldownEvent, SmsgFeignDeathResisted, SmsgFishEscaped, SmsgFishNotHooked,
    SmsgHealthUpdate, SmsgMirrorimageData, SmsgModifyCooldown, SmsgPauseMirrorTimer,
    SmsgPlaySpellImpact, SmsgPlaySpellVisual, SmsgPlayerSkinned, SmsgPowerUpdate, SmsgResyncRunes,
    SmsgSetFlatSpellModifier, SmsgSetPctSpellModifier, SmsgSpellBreakLog, SmsgSpellCooldown,
    SmsgStartMirrorTimer, SmsgStopMirrorTimer, SmsgSummonRequest, SmsgTotemCreated,
    SmsgUpdateComboPoints, SpellStateError,
};
use crate::world::messages::spellbook::{
    SmsgInitialSpells, SmsgInspectTalent, SmsgLearnedSpell, SmsgRemovedSpell,
    SmsgSendUnlearnSpells, SmsgSetProficiency, SmsgSupercededSpell, SmsgTalentWipeConfirmServer,
    SmsgTalentsInfo,
};
use crate::world::messages::taxi::{
    SmsgActivatetaxireply, SmsgDismount, SmsgDismountresult, SmsgMountresult, SmsgMountspecialAnim,
    SmsgNewTaxiPath, SmsgShowtaxinodes, SmsgTaxinodeStatus,
};
use crate::world::messages::trade::{SmsgTradeStatus, SmsgTradeStatusExtended, TradeError};
use crate::world::messages::transfer::{
    SmsgBinderConfirm, SmsgBindpointupdate, SmsgBindzonereply, SmsgLfgTeleportDenied,
    SmsgMoveTeleport, SmsgMoveTeleportAck, SmsgNewWorld, SmsgPlayerbound, SmsgTransferAborted,
    SmsgTransferPending, TeleportError,
};
use crate::world::messages::vehicle::{SmsgOnCancelExpectedRideVehicleAura, SmsgPlayerVehicleData};
use crate::world::messages::vendor::{
    SmsgBuyBankSlotResult, SmsgBuyItem, SmsgListInventory, SmsgSellItem, SmsgShowBank,
    SmsgTrainerBuyFailed, SmsgTrainerBuySucceeded, SmsgTrainerList,
};
use crate::world::messages::warden::SmsgWardenData;
use crate::world::opcode::{ServerOpcode, resolve_server_opcode};

mod error;

/// Per-decode indices for caller-supplied server codec context.
pub(crate) struct ServerDecodeCursor<'a> {
    context: ServerDecodeContext<'a>,
    addon_index: usize,
    kick_reason_index: usize,
}

impl<'a> ServerDecodeCursor<'a> {
    pub(crate) const fn new(context: ServerDecodeContext<'a>) -> Self {
        Self {
            context,
            addon_index: 0,
            kick_reason_index: 0,
        }
    }

    pub(crate) fn next_addon_count(&mut self) -> Result<usize, ServerPayloadError> {
        let count = self
            .context
            .expected_addon_counts
            .get(self.addon_index)
            .copied()
            .ok_or(ServerPayloadError::MissingAddonCountContext {
                message_index: self.addon_index,
            })?;
        self.addon_index =
            self.addon_index
                .checked_add(1)
                .ok_or(ServerPayloadError::ContextIndexOverflow {
                    field: "addon count",
                })?;
        Ok(count)
    }

    pub(crate) fn next_kick_reason_context(
        &mut self,
    ) -> Result<KickReasonContext, ServerPayloadError> {
        let context = self
            .context
            .kick_reason_contexts
            .get(self.kick_reason_index)
            .copied()
            .ok_or(ServerPayloadError::MissingKickReasonContext {
                message_index: self.kick_reason_index,
            })?;
        self.kick_reason_index = self.kick_reason_index.checked_add(1).ok_or(
            ServerPayloadError::ContextIndexOverflow {
                field: "kick-reason context",
            },
        )?;
        Ok(context)
    }

    pub(crate) fn finish(&self) -> Result<(), ServerPayloadError> {
        let unused_addon_counts = self
            .context
            .expected_addon_counts
            .len()
            .checked_sub(self.addon_index)
            .ok_or(ServerPayloadError::ContextIndexOverflow {
                field: "remaining addon counts",
            })?;
        if unused_addon_counts > 0 {
            return Err(ServerPayloadError::UnusedAddonCountContext {
                unused: unused_addon_counts,
            });
        }
        let unused_kick_reason_contexts = self
            .context
            .kick_reason_contexts
            .len()
            .checked_sub(self.kick_reason_index)
            .ok_or(ServerPayloadError::ContextIndexOverflow {
                field: "remaining kick-reason contexts",
            })?;
        if unused_kick_reason_contexts > 0 {
            return Err(ServerPayloadError::UnusedKickReasonContext {
                unused: unused_kick_reason_contexts,
            });
        }
        Ok(())
    }
}

/// One admitted, typed server-to-client payload in a compound world message.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub enum ServerWorldPayload {
    /// `SMSG_CHECK_FOR_BOTS` (`0x0015`), owned by SPEC-064.
    SmsgCheckForBots(SmsgCheckForBots),
    /// `SMSG_COOLDOWN_CHEAT` (`0x01E1`), owned by SPEC-064.
    SmsgCooldownCheat(SmsgCooldownCheat),
    /// `SMSG_TEST_DROP_RATE_RESULT` (`0x0295`), owned by SPEC-064.
    SmsgTestDropRateResult(SmsgTestDropRateResult),
    /// `SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE` (`0x039B`), owned by SPEC-064.
    /// Native shares `ReceiveSingleItem` parser with SPEC-017 `0x0058`.
    SmsgCheatDumpItemsDebugOnlyResponse(SmsgItemQuerySingleResponse),
    /// `SMSG_FORCEACTIONSHOW` (`0x001B`), owned by SPEC-062.
    SmsgForceActionShow(SmsgForceActionShow),
    /// `SMSG_GODMODE` (`0x0023`), owned by SPEC-062.
    SmsgGodmode(SmsgGodmode),
    /// `MSG_MOVE_START_BACKWARD` (`0x00B6`), owned by SPEC-020.
    SmsgMovementUpdate(SmsgMovementUpdate),
    /// Typed SPEC-020 server movement counter command.
    SmsgCounterCommand(SmsgCounterCommand),
    /// Typed SPEC-020 server movement rate command.
    SmsgRateCommand(SmsgRateCommand),
    /// `SMSG_MOVE_KNOCK_BACK` (`0x00EF`), owned by SPEC-020.
    SmsgMoveKnockBack(SmsgMoveKnockBack),
    /// `MSG_MOVE_KNOCK_BACK` (`0x00F1`), owned by SPEC-020.
    SmsgMoveKnockBackBroadcast(SmsgMoveKnockBackBroadcast),
    /// `SMSG_MONSTER_MOVE` (`0x00DD`), owned by SPEC-021.
    SmsgMonsterMove(SmsgMonsterMove),
    /// `SMSG_MONSTER_MOVE_TRANSPORT` (`0x02AE`), owned by SPEC-021.
    SmsgMonsterMoveTransport(SmsgMonsterMoveTransport),
    /// `SMSG_SPLINE_SET_*` rate notifications, owned by SPEC-021.
    SplineRate(SplineRate),
    /// `SMSG_SPLINE_MOVE_*` state notifications, owned by SPEC-021.
    SplineState(SplineState),
    /// `SMSG_FLIGHT_SPLINE_SYNC` (`0x0388`), owned by SPEC-021.
    SmsgFlightSplineSync(SmsgFlightSplineSync),
    /// `SMSG_MOUNTRESULT` (`0x016E`), owned by SPEC-023.
    SmsgMountResult(SmsgMountresult),
    /// `SMSG_DISMOUNTRESULT` (`0x016F`), owned by SPEC-023.
    SmsgDismountResult(SmsgDismountresult),
    /// `SMSG_MOUNTSPECIAL_ANIM` (`0x0172`), owned by SPEC-023.
    SmsgMountSpecialAnimation(SmsgMountspecialAnim),
    /// `SMSG_SHOWTAXINODES` (`0x01A9`), owned by SPEC-023.
    SmsgShowTaxiNodes(SmsgShowtaxinodes),
    /// `SMSG_TAXINODE_STATUS` (`0x01AB`), owned by SPEC-023.
    SmsgTaxiNodeStatus(SmsgTaxinodeStatus),
    /// `SMSG_ACTIVATETAXIREPLY` (`0x01AE`), owned by SPEC-023.
    SmsgActivateTaxiReply(SmsgActivatetaxireply),
    /// `SMSG_NEW_TAXI_PATH` (`0x01AF`), owned by SPEC-023.
    SmsgNewTaxiPath(SmsgNewTaxiPath),
    /// `SMSG_DISMOUNT` (`0x03AC`), owned by SPEC-023.
    SmsgDismount(SmsgDismount),
    /// `SMSG_ON_CANCEL_EXPECTED_RIDE_VEHICLE_AURA` (`0x049D`), owned by SPEC-024.
    SmsgOnCancelExpectedRideVehicleAura(SmsgOnCancelExpectedRideVehicleAura),
    /// `SMSG_PLAYER_VEHICLE_DATA` (`0x04A7`), owned by SPEC-024.
    SmsgPlayerVehicleData(SmsgPlayerVehicleData),
    /// `SMSG_AI_REACTION` (`0x013C`), owned by SPEC-028.
    SmsgAiReaction(SmsgAiReaction),
    /// `SMSG_ATTACKSTART` (`0x0143`), owned by SPEC-028.
    SmsgAttackStart(SmsgAttackStart),
    /// `SMSG_ATTACKSTOP` (`0x0144`), owned by SPEC-028.
    SmsgAttackStop(SmsgAttackStop),
    /// `SMSG_ATTACKSWING_NOTINRANGE` (`0x0145`), owned by SPEC-028.
    SmsgAttackSwingNotInRange(SmsgAttackSwingNotInRange),
    /// `SMSG_ATTACKSWING_BADFACING` (`0x0146`), owned by SPEC-028.
    SmsgAttackSwingBadFacing(SmsgAttackSwingBadFacing),
    /// `SMSG_ATTACKSWING_DEADTARGET` (`0x0148`), owned by SPEC-028.
    SmsgAttackSwingDeadTarget(SmsgAttackSwingDeadTarget),
    /// `SMSG_ATTACKSWING_CANT_ATTACK` (`0x0149`), owned by SPEC-028.
    SmsgAttackSwingCantAttack(SmsgAttackSwingCantAttack),
    /// `SMSG_ATTACKERSTATEUPDATE` (`0x014A`), owned by SPEC-028.
    SmsgAttackerStateUpdate(SmsgAttackerStateUpdate),
    /// `SMSG_CANCEL_COMBAT` (`0x014E`), owned by SPEC-028.
    SmsgCancelCombat(SmsgCancelCombat),
    /// `SMSG_DUEL_REQUESTED` (`0x0167`), owned by SPEC-028.
    SmsgDuelRequested(SmsgDuelRequested),
    /// `SMSG_DUEL_OUTOFBOUNDS` (`0x0168`), owned by SPEC-028.
    SmsgDuelOutOfBounds(SmsgDuelOutOfBounds),
    /// `SMSG_DUEL_INBOUNDS` (`0x0169`), owned by SPEC-028.
    SmsgDuelInBounds(SmsgDuelInBounds),
    /// `SMSG_DUEL_COMPLETE` (`0x016A`), owned by SPEC-028.
    SmsgDuelComplete(SmsgDuelComplete),
    /// `SMSG_DUEL_WINNER` (`0x016B`), owned by SPEC-028.
    SmsgDuelWinner(SmsgDuelWinner),
    /// `SMSG_ENVIRONMENTAL_DAMAGE_LOG` (`0x01FC`), owned by SPEC-028.
    SmsgEnvironmentalDamageLog(SmsgEnvironmentalDamageLog),
    /// `SMSG_ZONE_UNDER_ATTACK` (`0x0254`), owned by SPEC-028.
    SmsgZoneUnderAttack(SmsgZoneUnderAttack),
    /// `SMSG_PROCRESIST` (`0x0260`), owned by SPEC-028.
    SmsgProcResist(SmsgProcResist),
    /// `SMSG_RESET_RANGED_COMBAT_TIMER` (`0x0298`), owned by SPEC-028.
    SmsgResetRangedCombatTimer(SmsgResetRangedCombatTimer),
    /// `SMSG_DUEL_COUNTDOWN` (`0x02B7`), owned by SPEC-028.
    SmsgDuelCountdown(SmsgDuelCountdown),
    /// `SMSG_DURABILITY_DAMAGE_DEATH` (`0x02BD`), owned by SPEC-028.
    SmsgDurabilityDamageDeath(SmsgDurabilityDamageDeath),
    /// `SMSG_CLIENT_CONTROL_UPDATE` (`0x0159`), owned by SPEC-020.
    SmsgClientControlUpdate(SmsgClientControlUpdate),
    /// `MSG_MOVE_TIME_SKIPPED` (`0x0319`), owned by SPEC-020.
    SmsgMoveTimeSkipped(SmsgMoveTimeSkipped),
    /// `SMSG_MOVE_SET_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY` (`0x033E`), owned by SPEC-020.
    SmsgMoveSetCanTransitionBetweenSwimAndFly(SmsgMoveSetCanTransitionBetweenSwimAndFly),
    /// `SMSG_MOVE_UNSET_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY` (`0x033F`), owned by SPEC-020.
    SmsgMoveUnsetCanTransitionBetweenSwimAndFly(SmsgMoveUnsetCanTransitionBetweenSwimAndFly),
    /// `MSG_MOVE_SET_COLLISION_HGT` (`0x0518`), owned by SPEC-020.
    SmsgMoveSetCollisionHgt(SmsgMoveSetCollisionHgt),
    /// `SMSG_FORCE_RUN_SPEED_CHANGE` (`0x00E2`), owned by SPEC-020.
    SmsgForceRunSpeedChange(SmsgForceRunSpeedChange),
    /// A typed SPEC-020 movement rate update, direction-specific by kind.
    SmsgRateUpdate(SmsgRateUpdate),
    /// `SMSG_DESTRUCTIBLE_BUILDING_DAMAGE` (`0x0032`), owned by SPEC-027.
    SmsgDestructibleBuildingDamage(SmsgDestructibleBuildingDamage),
    /// `SMSG_GAMEOBJECT_CUSTOM_ANIM` (`0x00B3`), owned by SPEC-027.
    SmsgGameObjectCustomAnimation(SmsgGameObjectCustomAnimation),
    /// `SMSG_GAMEOBJECT_PAGETEXT` (`0x01DF`), owned by SPEC-027.
    SmsgGameObjectPageText(SmsgGameObjectPageText),
    /// `SMSG_GAMEOBJECT_DESPAWN_ANIM` (`0x0215`), owned by SPEC-027.
    SmsgGameObjectDespawnAnimation(SmsgGameObjectDespawnAnimation),
    /// `SMSG_PLAY_OBJECT_SOUND` (`0x0278`), owned by SPEC-027.
    SmsgPlayObjectSound(SmsgPlayObjectSound),
    /// `SMSG_GAMEOBJECT_RESET_STATE` (`0x02A7`), owned by SPEC-027.
    SmsgGameObjectResetState(SmsgGameObjectResetState),
    /// `SMSG_AREA_TRIGGER_MESSAGE` (`0x02B8`), owned by SPEC-027.
    SmsgAreaTriggerMessage(SmsgAreaTriggerMessage),
    /// `SMSG_CALENDAR_SEND_CALENDAR` (`0x0436`), owned by SPEC-055.
    SmsgCalendarSendCalendar(SmsgCalendarSendCalendar),
    /// `SMSG_CALENDAR_SEND_EVENT` (`0x0437`), owned by SPEC-055.
    SmsgCalendarSendEvent(SmsgCalendarSendEvent),
    /// `SMSG_CALENDAR_FILTER_GUILD` (`0x0438`), owned by SPEC-055.
    SmsgCalendarFilterGuild(SmsgCalendarFilterGuild),
    /// `SMSG_CALENDAR_ARENA_TEAM` (`0x0439`), owned by SPEC-055.
    SmsgCalendarArenaTeam(SmsgCalendarArenaTeam),
    /// `SMSG_CALENDAR_EVENT_INVITE` (`0x043A`), owned by SPEC-055.
    SmsgCalendarEventInvite(SmsgCalendarEventInvite),
    /// `SMSG_CALENDAR_EVENT_INVITE_REMOVED` (`0x043B`), owned by SPEC-055.
    SmsgCalendarEventInviteRemoved(SmsgCalendarEventInviteRemoved),
    /// `SMSG_CALENDAR_EVENT_STATUS` (`0x043C`), owned by SPEC-055.
    SmsgCalendarEventStatus(SmsgCalendarEventStatus),
    /// `SMSG_CALENDAR_COMMAND_RESULT` (`0x043D`), owned by SPEC-055.
    SmsgCalendarCommandResult(SmsgCalendarCommandResult),
    /// `SMSG_CALENDAR_RAID_LOCKOUT_ADDED` (`0x043E`), owned by SPEC-055.
    SmsgCalendarRaidLockoutAdded(SmsgCalendarRaidLockoutAdded),
    /// `SMSG_CALENDAR_RAID_LOCKOUT_REMOVED` (`0x043F`), owned by SPEC-055.
    SmsgCalendarRaidLockoutRemoved(SmsgCalendarRaidLockoutRemoved),
    /// `SMSG_CALENDAR_EVENT_INVITE_ALERT` (`0x0440`), owned by SPEC-055.
    SmsgCalendarEventInviteAlert(SmsgCalendarEventInviteAlert),
    /// `SMSG_CALENDAR_EVENT_INVITE_REMOVED_ALERT` (`0x0441`), owned by SPEC-055.
    SmsgCalendarEventInviteRemovedAlert(SmsgCalendarEventInviteRemovedAlert),
    /// `SMSG_CALENDAR_EVENT_INVITE_STATUS_ALERT` (`0x0442`), owned by SPEC-055.
    SmsgCalendarEventInviteStatusAlert(SmsgCalendarEventInviteStatusAlert),
    /// `SMSG_CALENDAR_EVENT_REMOVED_ALERT` (`0x0443`), owned by SPEC-055.
    SmsgCalendarEventRemovedAlert(SmsgCalendarEventRemovedAlert),
    /// `SMSG_CALENDAR_EVENT_UPDATED_ALERT` (`0x0444`), owned by SPEC-055.
    SmsgCalendarEventUpdatedAlert(SmsgCalendarEventUpdatedAlert),
    /// `SMSG_CALENDAR_EVENT_MODERATOR_STATUS_ALERT` (`0x0445`), owned by SPEC-055.
    SmsgCalendarEventModeratorStatusAlert(SmsgCalendarEventModeratorStatusAlert),
    /// `SMSG_CALENDAR_SEND_NUM_PENDING` (`0x0448`), owned by SPEC-055.
    SmsgCalendarSendNumPending(SmsgCalendarSendNumPending),
    /// `SMSG_CALENDAR_EVENT_INVITE_NOTES` (`0x0460`), owned by SPEC-055.
    SmsgCalendarEventInviteNotes(SmsgCalendarEventInviteNotes),
    /// `SMSG_CALENDAR_EVENT_INVITE_NOTES_ALERT` (`0x0461`), owned by SPEC-055.
    SmsgCalendarEventInviteNotesAlert(SmsgCalendarEventInviteNotesAlert),
    /// `SMSG_CALENDAR_RAID_LOCKOUT_UPDATED` (`0x0471`), owned by SPEC-055.
    SmsgCalendarRaidLockoutUpdated(SmsgCalendarRaidLockoutUpdated),
    /// `SMSG_CALENDAR_CLEAR_PENDING_ACTION` (`0x04BB`), owned by SPEC-055.
    SmsgCalendarClearPendingAction(SmsgCalendarClearPendingAction),
    /// `SMSG_ACCOUNT_DATA_TIMES` (`0x0209`), owned by SPEC-056.
    SmsgAccountDataTimes(SmsgAccountDataTimes),
    /// `SMSG_ACTION_BUTTONS` (`0x0129`), owned by SPEC-056.
    SmsgActionButtons(SmsgActionButtons),
    /// `SMSG_UPDATE_ACCOUNT_DATA` (`0x020C`), compressed remainder from SPEC-056.
    SmsgUpdateAccountData(SmsgUpdateAccountData),
    /// `SMSG_UPDATE_ACCOUNT_DATA_COMPLETE` (`0x0463`), owned by SPEC-056.
    SmsgUpdateAccountDataComplete(SmsgUpdateAccountDataComplete),
    /// `SMSG_CLIENTCACHE_VERSION` (`0x04AB`), owned by SPEC-056.
    SmsgClientcacheVersion(SmsgClientcacheVersion),
    /// `SMSG_ACHIEVEMENT_EARNED` (`0x0468`), owned by SPEC-054.
    SmsgAchievementEarned(SmsgAchievementEarned),
    /// `SMSG_CRITERIA_UPDATE` (`0x046A`), owned by SPEC-054.
    SmsgCriteriaUpdate(SmsgCriteriaUpdate),
    /// `SMSG_RESPOND_INSPECT_ACHIEVEMENTS` (`0x046C`), owned by SPEC-054.
    SmsgRespondInspectAchievements(SmsgRespondInspectAchievements),
    /// `SMSG_ALL_ACHIEVEMENT_DATA` (`0x047D`), owned by SPEC-054.
    SmsgAllAchievementData(SmsgAllAchievementData),
    /// `SMSG_SERVER_FIRST_ACHIEVEMENT` (`0x0498`), owned by SPEC-054.
    SmsgServerFirstAchievement(SmsgServerFirstAchievement),
    /// `SMSG_CRITERIA_DELETED` (`0x049E`), owned by SPEC-054.
    SmsgCriteriaDeleted(SmsgCriteriaDeleted),
    /// `SMSG_ACHIEVEMENT_DELETED` (`0x049F`), owned by SPEC-054.
    SmsgAchievementDeleted(SmsgAchievementDeleted),
    /// `SMSG_ADDON_INFO` (`0x02EF`), uses ordered caller-supplied count context.
    SmsgAddonInfo(SmsgAddonInfo),
    /// `SMSG_KICK_REASON` (`0x03C5`), uses ordered caller-supplied glue context.
    SmsgKickReason(SmsgKickReason),
    /// `SMSG_CAST_FAILED` (`0x0130`), remainder-selected tails from SPEC-030.
    SmsgCastFailed(SmsgCastFailed),
    /// `SMSG_PET_CAST_FAILED` (`0x0138`), remainder-selected tails from SPEC-030.
    SmsgPetCastFailed(SmsgPetCastFailed),
    /// `SMSG_SPELL_COOLDOWN` (`0x0134`), remainder entries from SPEC-031.
    SmsgSpellCooldown(SmsgSpellCooldown),
    /// `SMSG_AURA_UPDATE_ALL` (`0x0495`), remainder records from SPEC-031.
    SmsgAuraUpdateAll(SmsgAuraUpdateAll),
    /// `SMSG_TRADE_STATUS` (`0x0120`), owned by SPEC-037.
    SmsgTradeStatus(SmsgTradeStatus),
    /// `SMSG_TRADE_STATUS_EXTENDED` (`0x0121`), remainder records from SPEC-037.
    SmsgTradeStatusExtended(SmsgTradeStatusExtended),
    /// S→C `MSG_RAID_TARGET_UPDATE` (`0x0321`), remainder entries from SPEC-042.
    SmsgRaidTargetUpdate(SmsgRaidTargetUpdate),
    /// `SMSG_AUTH_CHALLENGE` (`0x01EC`), owned by SPEC-014.
    SmsgAuthChallenge(SmsgAuthChallenge),
    /// `SMSG_AUTH_RESPONSE` (`0x01EE`), owned by SPEC-014.
    SmsgAuthResponse(SmsgAuthResponse),
    /// `SMSG_CHANNEL_NOTIFY` (`0x0099`), owned by SPEC-045.
    SmsgChannelNotify(SmsgChannelNotify),
    /// `SMSG_CHANNEL_LIST` (`0x009B`), owned by SPEC-045.
    SmsgChannelList(SmsgChannelList),
    /// `SMSG_VOICE_SESSION_ROSTER_UPDATE` (`0x039E`), owned by SPEC-045.
    SmsgVoiceSessionRosterUpdate(SmsgVoiceSessionRosterUpdate),
    /// `SMSG_VOICE_SESSION_LEAVE` (`0x039F`), owned by SPEC-045.
    SmsgVoiceSessionLeave(SmsgVoiceSessionLeave),
    /// `SMSG_VOICE_SET_TALKER_MUTED` (`0x03A2`), owned by SPEC-045.
    SmsgVoiceSetTalkerMuted(SmsgVoiceSetTalkerMuted),
    /// `SMSG_VOICE_PARENTAL_CONTROLS` (`0x03B1`), owned by SPEC-045.
    SmsgVoiceParentalControls(SmsgVoiceParentalControls),
    /// `SMSG_CHANNEL_MEMBER_COUNT` (`0x03D5`), owned by SPEC-045.
    SmsgChannelMemberCount(SmsgChannelMemberCount),
    /// `SMSG_AVAILABLE_VOICE_CHANNEL` (`0x03DA`), owned by SPEC-045.
    SmsgAvailableVoiceChannel(SmsgAvailableVoiceChannel),
    /// `SMSG_COMSAT_RECONNECT_TRY` (`0x03E0`), owned by SPEC-045.
    SmsgComsatReconnectTry(SmsgComsatReconnectTry),
    /// `SMSG_COMSAT_DISCONNECT` (`0x03E1`), owned by SPEC-045.
    SmsgComsatDisconnect(SmsgComsatDisconnect),
    /// `SMSG_COMSAT_CONNECT_FAIL` (`0x03E2`), owned by SPEC-045.
    SmsgComsatConnectFail(SmsgComsatConnectFail),
    /// `SMSG_VOICE_CHAT_STATUS` (`0x03E3`), owned by SPEC-045.
    SmsgVoiceChatStatus(SmsgVoiceChatStatus),
    /// `SMSG_VOICESESSION_FULL` (`0x03FC`), owned by SPEC-045.
    SmsgVoicesessionFull(SmsgVoicesessionFull),
    /// `SMSG_GUILD_QUERY_RESPONSE` (`0x0055`), owned by SPEC-046.
    SmsgGuildQueryResponse(SmsgGuildQueryResponse),
    /// `SMSG_GUILD_INVITE` (`0x0083`), owned by SPEC-046.
    SmsgGuildInvite(SmsgGuildInvite),
    /// `SMSG_GUILD_DECLINE` (`0x0086`), owned by SPEC-046.
    SmsgGuildDecline(SmsgGuildDecline),
    /// `SMSG_GUILD_INFO` (`0x0088`), owned by SPEC-046.
    SmsgGuildInfo(SmsgGuildInfo),
    /// `SMSG_GUILD_ROSTER` (`0x008A`), owned by SPEC-046.
    SmsgGuildRoster(SmsgGuildRoster),
    /// `SMSG_GUILD_EVENT` (`0x0092`), owned by SPEC-046.
    SmsgGuildEvent(SmsgGuildEvent),
    /// `SMSG_GUILD_COMMAND_RESULT` (`0x0093`), owned by SPEC-046.
    SmsgGuildCommandResult(SmsgGuildCommandResult),
    /// S→C `MSG_SAVE_GUILD_EMBLEM` (`0x01F1`), owned by SPEC-046.
    SmsgSaveGuildEmblem(SmsgSaveGuildEmblem),
    /// S→C `MSG_GUILD_PERMISSIONS` (`0x03FD`), owned by SPEC-046.
    SmsgGuildPermissions(SmsgGuildPermissions),
    /// S→C `MSG_GUILD_EVENT_LOG_QUERY` (`0x03FF`), owned by SPEC-046.
    SmsgGuildEventLogQuery(SmsgGuildEventLogQuery),
    /// `SMSG_GUILD_BANK_LIST` (`0x03E8`), owned by SPEC-047.
    SmsgGuildBankList(SmsgGuildBankList),
    /// S→C `MSG_GUILD_BANK_LOG_QUERY` (`0x03EE`), owned by SPEC-047.
    SmsgGuildBankLogQuery(SmsgGuildBankLogQuery),
    /// S→C `MSG_GUILD_BANK_MONEY_WITHDRAWN` (`0x03FE`), owned by SPEC-047.
    SmsgGuildBankMoneyWithdrawn(SmsgGuildBankMoneyWithdrawn),
    /// S→C `MSG_QUERY_GUILD_BANK_TEXT` (`0x040A`), owned by SPEC-047.
    SmsgGuildBankTextQuery(SmsgGuildBankTextQuery),
    /// `SMSG_PETITION_SHOWLIST` (`0x01BC`), owned by SPEC-048.
    SmsgPetitionShowlist(SmsgPetitionShowlist),
    /// `SMSG_PETITION_SHOW_SIGNATURES` (`0x01BF`), owned by SPEC-048.
    SmsgPetitionShowSignatures(SmsgPetitionShowSignatures),
    /// `SMSG_PETITION_SIGN_RESULTS` (`0x01C1`), owned by SPEC-048.
    SmsgPetitionSignResults(SmsgPetitionSignResults),
    /// S→C `MSG_PETITION_DECLINE` (`0x01C2`), owned by SPEC-048.
    SmsgPetitionDecline(MsgPetitionDecline),
    /// `SMSG_TURN_IN_PETITION_RESULTS` (`0x01C5`), owned by SPEC-048.
    SmsgTurnInPetitionResults(SmsgTurnInPetitionResults),
    /// `SMSG_PETITION_QUERY_RESPONSE` (`0x01C7`), owned by SPEC-048.
    SmsgPetitionQueryResponse(SmsgPetitionQueryResponse),
    /// S→C `MSG_TABARDVENDOR_ACTIVATE` (`0x01F2`), owned by SPEC-048.
    SmsgTabardVendorActivate(MsgTabardVendorActivate),
    /// S→C `MSG_PETITION_RENAME` (`0x02C1`), owned by SPEC-048.
    SmsgPetitionRename(MsgPetitionRename),
    /// `SMSG_OFFER_PETITION_ERROR` (`0x038F`), owned by SPEC-048.
    SmsgOfferPetitionError(SmsgOfferPetitionError),
    /// `SMSG_PETGODMODE` (`0x001D`), owned by SPEC-049.
    SmsgPetGodMode(SmsgPetGodMode),
    /// `SMSG_PET_NAME_QUERY_RESPONSE` (`0x0053`), owned by SPEC-049.
    SmsgPetNameQueryResponse(SmsgPetNameQueryResponse),
    /// `SMSG_PET_TAME_FAILURE` (`0x0173`), owned by SPEC-049.
    SmsgPetTameFailure(SmsgPetTameFailure),
    /// `SMSG_PET_NAME_INVALID` (`0x0178`), owned by SPEC-049.
    SmsgPetNameInvalid(SmsgPetNameInvalid),
    /// `SMSG_PET_SPELLS` (`0x0179`), owned by SPEC-049.
    SmsgPetSpells(SmsgPetSpells),
    /// `SMSG_PET_MODE` (`0x017A`), owned by SPEC-049.
    SmsgPetMode(SmsgPetMode),
    /// S→C `MSG_LIST_STABLED_PETS` (`0x026F`), owned by SPEC-049.
    SmsgListStabledPets(SmsgListStabledPets),
    /// `SMSG_STABLE_RESULT` (`0x0273`), owned by SPEC-049.
    SmsgStableResult(SmsgStableResult),
    /// `SMSG_PET_BROKEN` (`0x02AF`), owned by SPEC-049.
    SmsgPetBroken(SmsgPetBroken),
    /// `SMSG_PET_ACTION_FEEDBACK` (`0x02C6`), owned by SPEC-049.
    SmsgPetActionFeedback(SmsgPetActionFeedback),
    /// `SMSG_PET_ACTION_SOUND` (`0x0324`), owned by SPEC-049.
    SmsgPetActionSound(SmsgPetActionSound),
    /// `SMSG_PET_DISMISS_SOUND` (`0x0325`), owned by SPEC-049.
    SmsgPetDismissSound(SmsgPetDismissSound),
    /// `SMSG_PET_RENAMEABLE` (`0x0475`), owned by SPEC-049.
    SmsgPetRenameable(SmsgPetRenameable),
    /// `SMSG_PET_UPDATE_COMBO_POINTS` (`0x0492`), owned by SPEC-049.
    SmsgPetUpdateComboPoints(SmsgPetUpdateComboPoints),
    /// `SMSG_PET_LEARNED_SPELL` (`0x0499`), owned by SPEC-049.
    SmsgPetLearnedSpell(SmsgPetLearnedSpell),
    /// `SMSG_PET_UNLEARNED_SPELL` (`0x049A`), owned by SPEC-049.
    SmsgPetUnlearnedSpell(SmsgPetUnlearnedSpell),
    /// `SMSG_PET_GUIDS` (`0x04AA`), owned by SPEC-049.
    SmsgPetGuids(SmsgPetGuids),
    /// `SMSG_BATTLEFIELD_PORT_DENIED` (`0x014B`), owned by SPEC-051.
    SmsgBattlefieldPortDenied(SmsgBattlefieldPortDenied),
    /// `SMSG_REMOVED_FROM_PVP_QUEUE` (`0x0170`), owned by SPEC-051.
    SmsgRemovedFromPvpQueue(SmsgRemovedFromPvpQueue),
    /// `SMSG_BATTLEFIELD_LIST` (`0x023D`), owned by SPEC-051.
    SmsgBattlefieldList(SmsgBattlefieldList),
    /// `SMSG_PVP_CREDIT` (`0x028C`), owned by SPEC-051.
    SmsgPvpCredit(SmsgPvpCredit),
    /// `SMSG_BATTLEFIELD_STATUS` (`0x02D4`), owned by SPEC-051.
    SmsgBattlefieldStatus(SmsgBattlefieldStatus),
    /// S→C `MSG_INSPECT_HONOR_STATS` (`0x02D6`), owned by SPEC-051.
    SmsgInspectHonorStats(SmsgInspectHonorStats),
    /// S→C `MSG_PVP_LOG_DATA` (`0x02E0`), owned by SPEC-051.
    SmsgPvpLogData(SmsgPvpLogData),
    /// `SMSG_AREA_SPIRIT_HEALER_TIME` (`0x02E4`), owned by SPEC-051.
    SmsgAreaSpiritHealerTime(SmsgAreaSpiritHealerTime),
    /// S→C `MSG_BATTLEGROUND_PLAYER_POSITIONS` (`0x02E9`), owned by SPEC-051.
    SmsgBattlegroundPlayerPositions(SmsgBattlegroundPlayerPositions),
    /// `SMSG_BATTLEGROUND_PLAYER_JOINED` (`0x02EC`), owned by SPEC-051.
    SmsgBattlegroundPlayerJoined(SmsgBattlegroundPlayerJoined),
    /// `SMSG_BATTLEGROUND_PLAYER_LEFT` (`0x02ED`), owned by SPEC-051.
    SmsgBattlegroundPlayerLeft(SmsgBattlegroundPlayerLeft),
    /// `SMSG_REPORT_PVP_AFK_RESULT` (`0x03E5`), owned by SPEC-051.
    SmsgReportPvpAfkResult(SmsgReportPvpAfkResult),
    /// `SMSG_BATTLEGROUND_INFO_THROTTLED` (`0x04A6`), owned by SPEC-051.
    SmsgBattlegroundInfoThrottled(SmsgBattlegroundInfoThrottled),
    /// `SMSG_BATTLEFIELD_MGR_ENTRY_INVITE` (`0x04DE`), owned by SPEC-051.
    SmsgBattlefieldMgrEntryInvite(SmsgBattlefieldMgrEntryInvite),
    /// `SMSG_BATTLEFIELD_MGR_ENTERED` (`0x04E0`), owned by SPEC-051.
    SmsgBattlefieldMgrEntered(SmsgBattlefieldMgrEntered),
    /// `SMSG_BATTLEFIELD_MGR_QUEUE_INVITE` (`0x04E1`), owned by SPEC-051.
    SmsgBattlefieldMgrQueueInvite(SmsgBattlefieldMgrQueueInvite),
    /// `SMSG_BATTLEFIELD_MGR_QUEUE_REQUEST_RESPONSE` (`0x04E4`), owned by SPEC-051.
    SmsgBattlefieldMgrQueueRequestResponse(SmsgBattlefieldMgrQueueRequestResponse),
    /// `SMSG_BATTLEFIELD_MGR_EJECT_PENDING` (`0x04E5`), owned by SPEC-051.
    SmsgBattlefieldMgrEjectPending(SmsgBattlefieldMgrEjectPending),
    /// `SMSG_BATTLEFIELD_MGR_EJECTED` (`0x04E6`), owned by SPEC-051.
    SmsgBattlefieldMgrEjected(SmsgBattlefieldMgrEjected),
    /// `SMSG_BATTLEFIELD_MGR_STATE_CHANGE` (`0x04E8`), owned by SPEC-051.
    SmsgBattlefieldMgrStateChange(SmsgBattlefieldMgrStateChange),
    /// `SMSG_ARENA_TEAM_COMMAND_RESULT` (`0x0349`), owned by SPEC-052.
    SmsgArenaTeamCommandResult(SmsgArenaTeamCommandResult),
    /// `SMSG_ARENA_TEAM_QUERY_RESPONSE` (`0x034C`), owned by SPEC-052.
    SmsgArenaTeamQueryResponse(SmsgArenaTeamQueryResponse),
    /// `SMSG_ARENA_TEAM_ROSTER` (`0x034E`), owned by SPEC-052.
    SmsgArenaTeamRoster(SmsgArenaTeamRoster),
    /// `SMSG_ARENA_TEAM_INVITE` (`0x0350`), owned by SPEC-052.
    SmsgArenaTeamInvite(SmsgArenaTeamInvite),
    /// `SMSG_ARENA_TEAM_EVENT` (`0x0357`), owned by SPEC-052.
    SmsgArenaTeamEvent(SmsgArenaTeamEvent),
    /// `SMSG_ARENA_TEAM_STATS` (`0x035B`), owned by SPEC-052.
    SmsgArenaTeamStats(SmsgArenaTeamStats),
    /// `SMSG_ARENA_ERROR` (`0x0376`), owned by SPEC-052.
    SmsgArenaError(SmsgArenaError),
    /// S→C `MSG_INSPECT_ARENA_TEAMS` (`0x0377`), owned by SPEC-052.
    SmsgInspectArenaTeamsServer(SmsgInspectArenaTeamsServer),
    /// `SMSG_COMMENTATOR_STATE_CHANGED` (`0x03B6`), owned by SPEC-052.
    SmsgCommentatorStateChanged(SmsgCommentatorStateChanged),
    /// `SMSG_COMMENTATOR_MAP_INFO` (`0x03B8`), owned by SPEC-052.
    SmsgCommentatorMapInfo(SmsgCommentatorMapInfo),
    /// `SMSG_COMMENTATOR_PLAYER_INFO` (`0x03BB`), owned by SPEC-052.
    SmsgCommentatorPlayerInfo(SmsgCommentatorPlayerInfo),
    /// `SMSG_ARENA_UNIT_DESTROYED` (`0x04C7`), owned by SPEC-052.
    SmsgArenaUnitDestroyed(SmsgArenaUnitDestroyed),
    /// `SMSG_ARENA_TEAM_CHANGE_FAILED_QUEUED` (`0x04C8`), owned by SPEC-052.
    SmsgArenaTeamChangeFailedQueued(SmsgArenaTeamChangeFailedQueued),
    /// `SMSG_COMMENTATOR_SKIRMISH_QUEUE_RESULT1` (`0x051C`), owned by SPEC-052.
    SmsgCommentatorSkirmishQueueResult1(SmsgCommentatorSkirmishQueueResult1),
    /// `SMSG_COMMENTATOR_SKIRMISH_QUEUE_RESULT2` (`0x051D`), owned by SPEC-052.
    SmsgCommentatorSkirmishQueueResult2(SmsgCommentatorSkirmishQueueResult2),
    /// `SMSG_INITIALIZE_FACTIONS` (`0x0122`), owned by SPEC-050.
    SmsgInitializeFactions(SmsgInitializeFactions),
    /// `SMSG_SET_FACTION_VISIBLE` (`0x0123`), owned by SPEC-050.
    SmsgSetFactionVisible(SmsgSetFactionVisible),
    /// `SMSG_SET_FACTION_STANDING` (`0x0124`), owned by SPEC-050.
    SmsgSetFactionStanding(SmsgSetFactionStanding),
    /// `SMSG_LOG_XPGAIN` (`0x01D0`), owned by SPEC-050.
    SmsgLogXpGain(SmsgLogXpGain),
    /// `SMSG_LEVELUP_INFO` (`0x01D4`), owned by SPEC-050.
    SmsgLevelUpInfo(SmsgLevelUpInfo),
    /// `SMSG_EXPLORATION_EXPERIENCE` (`0x01F8`), owned by SPEC-050.
    SmsgExplorationExperience(SmsgExplorationExperience),
    /// `SMSG_SET_FORCED_REACTIONS` (`0x02A5`), owned by SPEC-050.
    SmsgSetForcedReactions(SmsgSetForcedReactions),
    /// `SMSG_SET_FACTION_ATWAR` (`0x0313`), owned by SPEC-050.
    SmsgSetFactionAtwar(SmsgSetFactionAtwar),
    /// `SMSG_TOGGLE_XP_GAIN` (`0x04ED`), owned by SPEC-050.
    SmsgToggleXpGain(SmsgToggleXpGain),
    /// `SMSG_TUTORIAL_FLAGS` (`0x00FD`), remainder owned by SPEC-056.
    SmsgTutorialFlags(SmsgTutorialFlags),
    /// `SMSG_GAMETIME_UPDATE` (`0x0043`), owned by SPEC-057.
    SmsgGameTimeUpdate(SmsgGameTimeUpdate),
    /// `SMSG_GAMETIME_SET` (`0x0045`), owned by SPEC-057.
    SmsgGameTimeSet(SmsgGameTimeSet),
    /// `SMSG_GAMESPEED_SET` (`0x0047`), owned by SPEC-057.
    SmsgGameSpeedSet(SmsgGameSpeedSet),
    /// `SMSG_SERVERTIME` (`0x0049`), owned by SPEC-057.
    SmsgServerTime(SmsgServerTime),
    /// `SMSG_TRIGGER_CINEMATIC` (`0x00FA`), owned by SPEC-057.
    SmsgTriggerCinematic(SmsgTriggerCinematic),
    /// `SMSG_CHANGEPLAYER_DIFFICULTY_RESULT` (`0x020E`), owned by SPEC-057.
    SmsgChangePlayerDifficultyResult(SmsgChangePlayerDifficultyResult),
    /// `SMSG_PLAY_MUSIC` (`0x0277`), owned by SPEC-057.
    SmsgPlayMusic(SmsgPlayMusic),
    /// `SMSG_INIT_WORLD_STATES` (`0x02C2`), owned by SPEC-057.
    SmsgInitWorldStates(SmsgInitWorldStates),
    /// `SMSG_UPDATE_WORLD_STATE` (`0x02C3`), owned by SPEC-057.
    SmsgUpdateWorldState(SmsgUpdateWorldState),
    /// `SMSG_PLAY_SOUND` (`0x02D2`), owned by SPEC-057.
    SmsgPlaySound(SmsgPlaySound),
    /// `SMSG_WEATHER` (`0x02F4`), owned by SPEC-057.
    SmsgWeather(SmsgWeather),
    /// `SMSG_PLAY_TIME_WARNING` (`0x02F5`), owned by SPEC-057.
    SmsgPlayTimeWarning(SmsgPlayTimeWarning),
    /// `MSG_SET_DUNGEON_DIFFICULTY` S→C (`0x0329`), owned by SPEC-057.
    SmsgSetDungeonDifficulty(SmsgSetDungeonDifficulty),
    /// `SMSG_FORCE_DISPLAY_UPDATE` (`0x0403`), owned by SPEC-057.
    SmsgForceDisplayUpdate(SmsgForceDisplayUpdate),
    /// `SMSG_OVERRIDE_LIGHT` (`0x0412`), owned by SPEC-057.
    SmsgOverrideLight(SmsgOverrideLight),
    /// `SMSG_SUMMON_CANCEL` (`0x0424`), owned by SPEC-057.
    SmsgSummonCancel(SmsgSummonCancel),
    /// `SMSG_CAMERA_SHAKE` (`0x050A`), owned by SPEC-057.
    SmsgCameraShake(SmsgCameraShake),
    /// `SMSG_DISPEL_FAILED` (`0x0262`), remainder-owned records from SPEC-032.
    SmsgDispelFailed(SmsgDispelFailed),
    /// `SMSG_CONTACT_LIST` (`0x0067`), optional-key body from SPEC-043.
    SmsgContactList(SmsgContactList),
    /// `SMSG_SET_PLAYER_DECLINED_NAMES_RESULT` (`0x041A`), owned by SPEC-043.
    SmsgSetPlayerDeclinedNamesResult(SmsgSetPlayerDeclinedNamesResult),
    /// `SMSG_WHO` (`0x0063`), owned by SPEC-043.
    SmsgWho(SmsgWho),
    /// `SMSG_WHOIS` (`0x0065`), owned by SPEC-043.
    SmsgWhois(SmsgWhois),
    /// `SMSG_FRIEND_STATUS` (`0x0068`), owned by SPEC-043.
    SmsgFriendStatus(SmsgFriendStatus),
    /// `SMSG_PLAYED_TIME` (`0x01CD`), owned by SPEC-043.
    SmsgPlayedTime(SmsgPlayedTime),
    /// `SMSG_RWHOIS` (`0x01FE`), owned by SPEC-043.
    SmsgRWhois(SmsgRWhois),
    /// `SMSG_STANDSTATE_UPDATE` (`0x029D`), owned by SPEC-043.
    SmsgStandStateUpdate(SmsgStandStateUpdate),
    /// `SMSG_INVALIDATE_PLAYER` (`0x031C`), owned by SPEC-043.
    SmsgInvalidatePlayer(SmsgInvalidatePlayer),
    /// `SMSG_TITLE_EARNED` (`0x0373`), owned by SPEC-043.
    SmsgTitleEarned(SmsgTitleEarned),
    /// `SMSG_CROSSED_INEBRIATION_THRESHOLD` (`0x03C1`), owned by SPEC-043.
    SmsgCrossedInebriationThreshold(SmsgCrossedInebriationThreshold),
    /// `SMSG_FEATURE_SYSTEM_STATUS` (`0x03C9`), owned by SPEC-043.
    SmsgFeatureSystemStatus(SmsgFeatureSystemStatus),
    /// `SMSG_MESSAGECHAT` (`0x0096`), owned by SPEC-044.
    SmsgMessageChat(SmsgMessageChat),
    /// `SMSG_EMOTE` (`0x0103`), owned by SPEC-044.
    SmsgEmote(SmsgEmote),
    /// `SMSG_TEXT_EMOTE` (`0x0105`), owned by SPEC-044.
    SmsgTextEmote(SmsgTextEmote),
    /// `SMSG_NOTIFICATION` (`0x01CB`), owned by SPEC-044.
    SmsgNotification(SmsgNotification),
    /// `SMSG_CHAT_WRONG_FACTION` (`0x0219`), owned by SPEC-044.
    SmsgChatWrongFaction(SmsgChatWrongFaction),
    /// `SMSG_CHAT_SERVER_MESSAGE` (`0x0291`), owned by SPEC-044.
    SmsgServerMessage(SmsgServerMessage),
    /// `SMSG_CHAT_NOT_IN_PARTY` (`0x0299`), owned by SPEC-044.
    SmsgChatNotInParty(SmsgChatNotInParty),
    /// `SMSG_CHAT_PLAYER_NOT_FOUND` (`0x02A9`), owned by SPEC-044.
    SmsgChatPlayerNotFound(SmsgChatPlayerNotFound),
    /// `SMSG_CHAT_RESTRICTED` (`0x02FD`), owned by SPEC-044.
    SmsgChatRestricted(SmsgChatRestricted),
    /// `SMSG_EXPECTED_SPAM_RECORDS` (`0x0332`), owned by SPEC-044.
    SmsgExpectedSpamRecords(SmsgExpectedSpamRecords),
    /// `SMSG_DEFENSE_MESSAGE` (`0x033A`), owned by SPEC-044.
    SmsgDefenseMessage(SmsgDefenseMessage),
    /// `SMSG_MOTD` (`0x033D`), owned by SPEC-044.
    SmsgMotd(SmsgMotd),
    /// `SMSG_GM_MESSAGECHAT` (`0x03B3`), owned by SPEC-044.
    SmsgGmMessageChat(SmsgGmMessageChat),
    /// `SMSG_USERLIST_ADD` (`0x03F0`), owned by SPEC-044.
    SmsgUserlistAdd(SmsgUserlistAdd),
    /// `SMSG_USERLIST_REMOVE` (`0x03F1`), owned by SPEC-044.
    SmsgUserlistRemove(SmsgUserlistRemove),
    /// `SMSG_USERLIST_UPDATE` (`0x03F2`), owned by SPEC-044.
    SmsgUserlistUpdate(SmsgUserlistUpdate),
    /// `SMSG_LOGOUT_RESPONSE` (`0x004C`), owned by SPEC-016.
    SmsgLogoutResponse(SmsgLogoutResponse),
    /// `SMSG_LOGOUT_COMPLETE` (`0x004D`), owned by SPEC-016.
    SmsgLogoutComplete(SmsgLogoutComplete),
    /// `SMSG_LOGOUT_CANCEL_ACK` (`0x004F`), owned by SPEC-016.
    SmsgLogoutCancelAck(SmsgLogoutCancelAck),
    /// `SMSG_TRIGGER_MOVIE` (`0x0464`), owned by SPEC-016.
    SmsgTriggerMovie(SmsgTriggerMovie),
    /// `SMSG_PONG` (`0x01DD`), owned by SPEC-016.
    SmsgPong(SmsgPong),
    /// `SMSG_TIME_SYNC_REQ` (`0x0390`), owned by SPEC-016.
    SmsgTimeSyncRequest(SmsgTimeSyncRequest),
    /// `SMSG_LOGIN_SETTIMESPEED` (`0x0042`), owned by SPEC-016.
    SmsgLoginSettimespeed(SmsgLoginSettimespeed),
    /// `SMSG_WARDEN_DATA` (`0x02E6`), opaque remainder owned by SPEC-058.
    SmsgWardenData(SmsgWardenData),
    /// `SMSG_GMTICKET_CREATE` (`0x0206`), owned by SPEC-059.
    SmsgGmTicketCreate(SmsgGmTicketCreate),
    /// `SMSG_GMTICKET_UPDATETEXT` (`0x0208`), owned by SPEC-059.
    SmsgGmTicketUpdateText(SmsgGmTicketUpdateText),
    /// `SMSG_GMTICKET_GETTICKET` (`0x0212`), owned by SPEC-059.
    SmsgGmTicketGetTicket(SmsgGmTicketGetTicket),
    /// `SMSG_GMTICKET_DELETETICKET` (`0x0218`), owned by SPEC-059.
    SmsgGmTicketDeleteTicket(SmsgGmTicketDeleteTicket),
    /// `SMSG_GMTICKET_SYSTEMSTATUS` (`0x021B`), owned by SPEC-059.
    SmsgGmTicketSystemStatus(SmsgGmTicketSystemStatus),
    /// `SMSG_GM_TICKET_STATUS_UPDATE` (`0x0328`), owned by SPEC-059.
    SmsgGmTicketStatusUpdate(SmsgGmTicketStatusUpdate),
    /// `SMSG_COMPLAIN_RESULT` (`0x03C8`), owned by SPEC-059.
    SmsgComplainResult(SmsgComplainResult),
    /// `SMSG_GMRESPONSE_DB_ERROR` (`0x04EE`), owned by SPEC-059.
    SmsgGmResponseDbError(SmsgGmResponseDbError),
    /// `SMSG_GMRESPONSE_RECEIVED` (`0x04EF`), owned by SPEC-059.
    SmsgGmResponseReceived(SmsgGmResponseReceived),
    /// `SMSG_GMRESPONSE_STATUS_UPDATE` (`0x04F1`), owned by SPEC-059.
    SmsgGmResponseStatusUpdate(SmsgGmResponseStatusUpdate),
    /// `SMSG_REFER_A_FRIEND_EXPIRED` (`0x001E`), owned by SPEC-060.
    SmsgReferAFriendExpired(SmsgReferAFriendExpired),
    /// `SMSG_PROPOSE_LEVEL_GRANT` (`0x041F`), owned by SPEC-060.
    SmsgProposeLevelGrant(SmsgProposeLevelGrant),
    /// `SMSG_REFER_A_FRIEND_FAILURE` (`0x0421`), owned by SPEC-060.
    SmsgReferAFriendFailure(SmsgReferAFriendFailure),
    /// `SMSG_MINIGAME_SETUP` (`0x02F6`), owned by SPEC-061.
    SmsgMinigameSetup(SmsgMinigameSetup),
    /// `SMSG_MINIGAME_STATE` (`0x02F7`), owned by SPEC-061.
    SmsgMinigameState(SmsgMinigameState),
    /// `SMSG_NOTIFY_DANCE` (`0x044A`), owned by SPEC-061.
    SmsgNotifyDance(SmsgNotifyDance),
    /// `SMSG_PLAY_DANCE` (`0x044C`), owned by SPEC-061.
    SmsgPlayDance(SmsgPlayDance),
    /// `SMSG_STOP_DANCE` (`0x044F`), owned by SPEC-061.
    SmsgStopDance(SmsgStopDance),
    /// `SMSG_DANCE_QUERY_RESPONSE` (`0x0452`), owned by SPEC-061.
    SmsgDanceQueryResponse(SmsgDanceQueryResponse),
    /// `SMSG_INVALIDATE_DANCE` (`0x0453`), owned by SPEC-061.
    SmsgInvalidateDance(SmsgInvalidateDance),
    /// `SMSG_LEARNED_DANCE_MOVES` (`0x0455`), owned by SPEC-061.
    SmsgLearnedDanceMoves(SmsgLearnedDanceMoves),
    /// `SMSG_REDIRECT_CLIENT` (`0x050D`), owned by SPEC-066.
    SmsgRedirectClient(SmsgRedirectClient),
    /// `SMSG_SUSPEND_COMMS` (`0x050F`), owned by SPEC-066.
    SmsgSuspendComms(SmsgSuspendComms),
    /// `SMSG_FORCE_SEND_QUEUED_PACKETS` (`0x0511`), owned by SPEC-066.
    SmsgForceSendQueuedPackets(SmsgForceSendQueuedPackets),
    /// `SMSG_NEW_WORLD` (`0x003E`), owned by SPEC-022.
    SmsgNewWorld(SmsgNewWorld),
    /// `SMSG_TRANSFER_ABORTED` (`0x0040`), owned by SPEC-022.
    SmsgTransferAborted(SmsgTransferAborted),
    /// `MSG_MOVE_TELEPORT` S→C (`0x00C5`), owned by SPEC-022.
    SmsgMoveTeleport(SmsgMoveTeleport),
    /// S→C `MSG_MOVE_TELEPORT_ACK` (`0x00C7`), owned by SPEC-022.
    SmsgMoveTeleportAck(SmsgMoveTeleportAck),
    /// `SMSG_BINDPOINTUPDATE` (`0x0155`), owned by SPEC-022.
    SmsgBindpointupdate(SmsgBindpointupdate),
    /// `SMSG_BINDZONEREPLY` (`0x0157`), owned by SPEC-022.
    SmsgBindzonereply(SmsgBindzonereply),
    /// `SMSG_PLAYERBOUND` (`0x0158`), owned by SPEC-022.
    SmsgPlayerbound(SmsgPlayerbound),
    /// `SMSG_LFG_TELEPORT_DENIED` (`0x0200`), owned by SPEC-022.
    SmsgLfgTeleportDenied(SmsgLfgTeleportDenied),
    /// `SMSG_BINDER_CONFIRM` (`0x02EB`), owned by SPEC-022.
    SmsgBinderConfirm(SmsgBinderConfirm),
    /// `SMSG_TRANSFER_PENDING` (`0x003F`), owned by SPEC-022.
    SmsgTransferPending(SmsgTransferPending),
    /// `MSG_MOVE_START_FORWARD` S→C (`0x00B5`), owned by SPEC-019.
    SmsgMoveStartForward(MsgMoveStartForward),
    /// `MSG_MOVE_STOP` S→C (`0x00B7`), owned by SPEC-019.
    SmsgMoveStop(MsgMoveStop),
    /// `MSG_MOVE_START_STRAFE_LEFT` S→C (`0x00B8`), owned by SPEC-019.
    SmsgMoveStartStrafeLeft(MsgMoveStartStrafeLeft),
    /// `MSG_MOVE_START_STRAFE_RIGHT` S→C (`0x00B9`), owned by SPEC-019.
    SmsgMoveStartStrafeRight(MsgMoveStartStrafeRight),
    /// `MSG_MOVE_STOP_STRAFE` S→C (`0x00BA`), owned by SPEC-019.
    SmsgMoveStopStrafe(MsgMoveStopStrafe),
    /// `MSG_MOVE_JUMP` S→C (`0x00BB`), owned by SPEC-019.
    SmsgMoveJump(MsgMoveJump),
    /// `MSG_MOVE_START_TURN_LEFT` S→C (`0x00BC`), owned by SPEC-019.
    SmsgMoveStartTurnLeft(MsgMoveStartTurnLeft),
    /// `MSG_MOVE_START_TURN_RIGHT` S→C (`0x00BD`), owned by SPEC-019.
    SmsgMoveStartTurnRight(MsgMoveStartTurnRight),
    /// `MSG_MOVE_STOP_TURN` S→C (`0x00BE`), owned by SPEC-019.
    SmsgMoveStopTurn(MsgMoveStopTurn),
    /// `MSG_MOVE_START_PITCH_UP` S→C (`0x00BF`), owned by SPEC-019.
    SmsgMoveStartPitchUp(MsgMoveStartPitchUp),
    /// `MSG_MOVE_START_PITCH_DOWN` S→C (`0x00C0`), owned by SPEC-019.
    SmsgMoveStartPitchDown(MsgMoveStartPitchDown),
    /// `MSG_MOVE_STOP_PITCH` S→C (`0x00C1`), owned by SPEC-019.
    SmsgMoveStopPitch(MsgMoveStopPitch),
    /// `MSG_MOVE_SET_RUN_MODE` S→C (`0x00C2`), owned by SPEC-019.
    SmsgMoveSetRunMode(MsgMoveSetRunMode),
    /// `MSG_MOVE_SET_WALK_MODE` S→C (`0x00C3`), owned by SPEC-019.
    SmsgMoveSetWalkMode(MsgMoveSetWalkMode),
    /// `MSG_MOVE_FALL_LAND` S→C (`0x00C9`), owned by SPEC-019.
    SmsgMoveFallLand(MsgMoveFallLand),
    /// `MSG_MOVE_START_SWIM` S→C (`0x00CA`), owned by SPEC-019.
    SmsgMoveStartSwim(MsgMoveStartSwim),
    /// `MSG_MOVE_STOP_SWIM` S→C (`0x00CB`), owned by SPEC-019.
    SmsgMoveStopSwim(MsgMoveStopSwim),
    /// `MSG_MOVE_SET_FACING` S→C (`0x00DA`), owned by SPEC-019.
    SmsgMoveSetFacing(MsgMoveSetFacing),
    /// `MSG_MOVE_SET_PITCH` S→C (`0x00DB`), owned by SPEC-019.
    SmsgMoveSetPitch(MsgMoveSetPitch),
    /// `MSG_MOVE_HEARTBEAT` S→C (`0x00EE`), owned by SPEC-019.
    SmsgMoveHeartbeat(MsgMoveHeartbeat),
    /// `MSG_MOVE_START_ASCEND` S→C (`0x0359`), owned by SPEC-019.
    SmsgMoveStartAscend(MsgMoveStartAscend),
    /// `MSG_MOVE_STOP_ASCEND` S→C (`0x035A`), owned by SPEC-019.
    SmsgMoveStopAscend(MsgMoveStopAscend),
    /// `MSG_MOVE_START_DESCEND` S→C (`0x03A7`), owned by SPEC-019.
    SmsgMoveStartDescend(MsgMoveStartDescend),
    /// `MSG_MOVE_UPDATE_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY` S→C (`0x034A`), owned by SPEC-019.
    SmsgMoveUpdateCanTransitionBetweenSwimAndFly(SmsgMoveUpdateCanTransitionBetweenSwimAndFly),
    /// S→C `MSG_RAID_READY_CHECK_CONFIRM` (`0x03AE`), owned by SPEC-042.
    SmsgRaidReadyCheckConfirm(SmsgRaidReadyCheckConfirm),
    /// `SMSG_GROUP_DESTROYED` (`0x007C`), owned by SPEC-042.
    SmsgGroupDestroyed(SmsgGroupDestroyed),
    /// `SMSG_GROUP_UNINVITE` (`0x0077`), owned by SPEC-042.
    SmsgGroupUninvite(SmsgGroupUninvite),
    /// S→C `MSG_RAID_READY_CHECK_FINISHED` (`0x03C6`), owned by SPEC-042.
    SmsgRaidReadyCheckFinished(SmsgRaidReadyCheckFinished),
    /// `SMSG_RAID_READY_CHECK_ERROR` (`0x0408`), owned by SPEC-042.
    SmsgRaidReadyCheckError(SmsgRaidReadyCheckError),
    /// `SMSG_GROUPACTION_THROTTLED` (`0x0411`), owned by SPEC-042.
    SmsgGroupActionThrottled(SmsgGroupActionThrottled),
    /// `SMSG_RESET_FAILED_NOTIFY` (`0x0396`), owned by SPEC-042.
    SmsgResetFailedNotify(SmsgResetFailedNotify),
    /// `SMSG_RAID_GROUP_ONLY` (`0x0286`), owned by SPEC-042.
    SmsgRaidGroupOnly(SmsgRaidGroupOnly),
    /// `SMSG_INSTANCE_SAVE_CREATED` (`0x02CB`), owned by SPEC-042.
    SmsgInstanceSaveCreated(SmsgInstanceSaveCreated),
    /// `SMSG_INSTANCE_RESET` (`0x031E`), owned by SPEC-042.
    SmsgInstanceReset(SmsgInstanceReset),
    /// `SMSG_INSTANCE_RESET_FAILED` (`0x031F`), owned by SPEC-042.
    SmsgInstanceResetFailed(SmsgInstanceResetFailed),
    /// `SMSG_UPDATE_LAST_INSTANCE` (`0x0320`), owned by SPEC-042.
    SmsgUpdateLastInstance(SmsgUpdateLastInstance),
    /// `SMSG_UPDATE_INSTANCE_OWNERSHIP` (`0x032B`), owned by SPEC-042.
    SmsgUpdateInstanceOwnership(SmsgUpdateInstanceOwnership),
    /// `SMSG_INSTANCE_DIFFICULTY` (`0x033B`), owned by SPEC-042.
    SmsgInstanceDifficulty(SmsgInstanceDifficulty),
    /// `SMSG_SET_PHASE_SHIFT` (`0x047C`), owned by SPEC-042.
    SmsgSetPhaseShift(SmsgSetPhaseShift),
    /// `MSG_NOTIFY_PARTY_SQUELCH` S→C (`0x03DF`), owned by SPEC-042.
    SmsgNotifyPartySquelch(SmsgNotifyPartySquelch),
    /// `SMSG_ECHO_PARTY_SQUELCH` (`0x03F6`), owned by SPEC-042.
    SmsgEchoPartySquelch(SmsgEchoPartySquelch),
    /// `SMSG_GROUP_CANCEL` (`0x0071`), owned by SPEC-042.
    SmsgGroupCancel(SmsgGroupCancel),
    /// `SMSG_GROUP_DECLINE` (`0x0074`), owned by SPEC-042.
    SmsgGroupDecline(SmsgGroupDecline),
    /// `SMSG_GROUP_SET_LEADER` (`0x0079`), owned by SPEC-042.
    SmsgGroupSetLeader(SmsgGroupSetLeader),
    /// S→C `MSG_MINIMAP_PING` (`0x01D5`), owned by SPEC-042.
    SmsgMinimapPing(SmsgMinimapPing),
    /// `SMSG_REAL_GROUP_UPDATE` (`0x0397`), owned by SPEC-042.
    SmsgRealGroupUpdate(SmsgRealGroupUpdate),
    /// S→C `MSG_RAID_READY_CHECK` (`0x0322`), owned by SPEC-042.
    SmsgRaidReadyCheck(SmsgRaidReadyCheck),
    /// S→C `MSG_SET_RAID_DIFFICULTY` (`0x04EB`), owned by SPEC-042.
    SmsgSetRaidDifficulty(SmsgSetRaidDifficulty),
    /// `SMSG_PARTY_COMMAND_RESULT` (`0x007F`), owned by SPEC-042.
    SmsgPartyCommandResult(SmsgPartyCommandResult),
    /// `SMSG_GROUP_JOINED_BATTLEGROUND` (`0x02E8`), owned by SPEC-042.
    SmsgGroupJoinedBattleground(SmsgGroupJoinedBattleground),
    /// `SMSG_RAID_INSTANCE_INFO` (`0x02CC`), owned by SPEC-042.
    SmsgRaidInstanceInfo(SmsgRaidInstanceInfo),
    /// `SMSG_RAID_INSTANCE_MESSAGE` (`0x02FA`), owned by SPEC-042.
    SmsgRaidInstanceMessage(SmsgRaidInstanceMessage),
    /// `SMSG_GROUP_INVITE` (`0x006F`), owned by SPEC-042.
    SmsgGroupInvite(SmsgGroupInvite),
    /// `SMSG_GROUP_LIST` (`0x007D`), owned by SPEC-042.
    SmsgGroupList(SmsgGroupList),
    /// `SMSG_PARTY_MEMBER_STATS` (`0x007E`), owned by SPEC-042.
    SmsgPartyMemberStats(SmsgPartyMemberStats),
    /// `SMSG_PARTY_MEMBER_STATS_FULL` (`0x02F2`), owned by SPEC-042.
    SmsgPartyMemberStatsFull(SmsgPartyMemberStatsFull),
    /// `SMSG_UPDATE_INSTANCE_ENCOUNTER_UNIT` (`0x0214`), owned by SPEC-042.
    SmsgUpdateInstanceEncounterUnit(SmsgUpdateInstanceEncounterUnit),
    /// `SMSG_SEND_MAIL_RESULT` (`0x0239`), owned by SPEC-039.
    SmsgSendMailResult(SmsgSendMailResult),
    /// `SMSG_MAIL_LIST_RESULT` (`0x023B`), owned by SPEC-039.
    SmsgMailListResult(SmsgMailListResult),
    /// S→C `MSG_QUERY_NEXT_MAIL_TIME` (`0x0284`), owned by SPEC-039.
    SmsgQueryNextMailTime(SmsgQueryNextMailTime),
    /// `SMSG_RECEIVED_MAIL` (`0x0285`), owned by SPEC-039.
    SmsgReceivedMail(SmsgReceivedMail),
    /// `SMSG_SHOW_MAILBOX` (`0x0297`), owned by SPEC-039.
    SmsgShowMailbox(SmsgShowMailbox),
    /// `SMSG_CHAR_CREATE` (`0x003A`), owned by SPEC-015.
    SmsgCharCreate(SmsgCharCreate),
    /// `SMSG_CHAR_ENUM` (`0x003B`), owned by SPEC-015.
    SmsgCharEnum(SmsgCharEnum),
    /// `SMSG_CHAR_DELETE` (`0x003C`), owned by SPEC-015.
    SmsgCharDelete(SmsgCharDelete),
    /// `SMSG_CHARACTER_LOGIN_FAILED` (`0x0041`), owned by SPEC-015.
    SmsgCharacterLoginFailed(SmsgCharacterLoginFailed),
    /// `SMSG_LOGIN_VERIFY_WORLD` (`0x0236`), owned by SPEC-015.
    SmsgLoginVerifyWorld(SmsgLoginVerifyWorld),
    /// `SMSG_INVALID_PROMOTION_CODE` (`0x01E7`), owned by SPEC-015.
    SmsgInvalidPromotionCode(SmsgInvalidPromotionCode),
    /// `SMSG_ENABLE_BARBER_SHOP` (`0x0427`), owned by SPEC-015.
    SmsgEnableBarberShop(SmsgEnableBarberShop),
    /// `SMSG_BARBER_SHOP_RESULT` (`0x0428`), owned by SPEC-015.
    SmsgBarberShopResult(SmsgBarberShopResult),
    /// `SMSG_REALM_SPLIT` (`0x038B`), owned by SPEC-015.
    SmsgRealmSplit(SmsgRealmSplit),
    /// `SMSG_CHAR_RENAME` (`0x02C8`), owned by SPEC-015.
    SmsgCharRename(SmsgCharRename),
    /// `SMSG_CHAR_CUSTOMIZE` (`0x0474`), owned by SPEC-015.
    SmsgCharCustomize(SmsgCharCustomize),
    /// `SMSG_CHAR_FACTION_CHANGE` (`0x04DA`), owned by SPEC-015.
    SmsgCharFactionChange(SmsgCharFactionChange),
    /// `SMSG_INSTANCE_LOCK_WARNING_QUERY` (`0x0147`), owned by SPEC-017.
    SmsgInstanceLockWarningQuery(SmsgInstanceLockWarningQuery),
    /// `SMSG_QUERY_TIME_RESPONSE` (`0x01CF`), owned by SPEC-017.
    SmsgQueryTimeResponse(SmsgQueryTimeResponse),
    /// S→C `MSG_CORPSE_QUERY` (`0x0216`), owned by SPEC-017.
    SmsgCorpseQuery(SmsgCorpseQuery),
    /// `SMSG_CORPSE_MAP_POSITION_QUERY_RESPONSE` (`0x04B7`), owned by SPEC-017.
    SmsgCorpseMapPositionQueryResponse(SmsgCorpseMapPositionQueryResponse),
    /// `SMSG_WORLD_STATE_UI_TIMER_UPDATE` (`0x04F7`), owned by SPEC-017.
    SmsgWorldStateUiTimerUpdate(SmsgWorldStateUiTimerUpdate),
    /// `SMSG_PAGE_TEXT_QUERY_RESPONSE` (`0x005B`), owned by SPEC-017.
    SmsgPageTextQueryResponse(SmsgPageTextQueryResponse),
    /// `SMSG_NAME_QUERY_RESPONSE` (`0x0051`), owned by SPEC-017.
    SmsgNameQueryResponse(SmsgNameQueryResponse),
    /// `SMSG_ITEM_NAME_QUERY_RESPONSE` (`0x02C5`), owned by SPEC-017.
    SmsgItemNameQueryResponse(SmsgItemNameQueryResponse),
    /// `SMSG_ITEM_TEXT_QUERY_RESPONSE` (`0x0244`), owned by SPEC-017.
    SmsgItemTextQueryResponse(SmsgItemTextQueryResponse),
    /// `SMSG_GAMEOBJECT_QUERY_RESPONSE` (`0x005F`), owned by SPEC-017.
    SmsgGameobjectQueryResponse(SmsgGameobjectQueryResponse),
    /// `SMSG_CREATURE_QUERY_RESPONSE` (`0x0061`), owned by SPEC-017.
    SmsgCreatureQueryResponse(SmsgCreatureQueryResponse),
    /// `SMSG_ITEM_QUERY_SINGLE_RESPONSE` (`0x0058`), owned by SPEC-017.
    SmsgItemQuerySingleResponse(SmsgItemQuerySingleResponse),
    /// `SMSG_INSPECT_RESULTS_UPDATE` (`0x0115`), owned by SPEC-017.
    SmsgInspectResultsUpdate(SmsgInspectResultsUpdate),
    /// `SMSG_ITEM_QUERY_MULTIPLE_RESPONSE` (`0x0059`), owned by SPEC-034.
    SmsgItemQueryMultipleResponse(SmsgItemQueryMultipleResponse),
    /// `SMSG_UPDATE_OBJECT` (`0x00A9`), owned by SPEC-026.
    SmsgUpdateObject(SmsgUpdateObject),
    /// `SMSG_DESTROY_OBJECT` (`0x00AA`), owned by SPEC-026.
    SmsgDestroyObject(SmsgDestroyObject),
    /// `SMSG_COMPRESSED_UPDATE_OBJECT` (`0x01F6`), with typed SPEC-026 body.
    SmsgCompressedUpdateObject(SmsgUpdateObject),
    /// `SMSG_MULTIPLE_MOVES` (`0x051E`), with bounded SPEC-013 mini records.
    SmsgMultipleMoves(MultipleMoves),
    /// `SMSG_COMPRESSED_MOVES` (`0x02FB`), with bounded SPEC-013 mini records.
    SmsgCompressedMoves(CompressedMoves),
    /// `SMSG_CORPSE_RECLAIM_DELAY` (`0x0269`), owned by SPEC-029.
    SmsgCorpseReclaimDelay(SmsgCorpseReclaimDelay),
    /// `SMSG_FORCED_DEATH_UPDATE` (`0x037A`), owned by SPEC-029.
    SmsgForcedDeathUpdate(SmsgForcedDeathUpdate),
    /// `SMSG_PRE_RESURRECT` (`0x0494`), owned by SPEC-029.
    SmsgPreResurrect(SmsgPreResurrect),
    /// `SMSG_DEATH_RELEASE_LOC` (`0x0378`), owned by SPEC-029.
    SmsgDeathReleaseLoc(SmsgDeathReleaseLoc),
    /// `SMSG_RESURRECT_FAILED` (`0x0252`), owned by SPEC-029.
    SmsgResurrectFailed(SmsgResurrectFailed),
    /// `SMSG_RESURRECT_REQUEST` (`0x015B`), owned by SPEC-029.
    SmsgResurrectRequest(SmsgResurrectRequest),
    /// `SMSG_SPIRIT_HEALER_CONFIRM` (`0x0222`), owned by SPEC-029.
    SmsgSpiritHealerConfirm(SmsgSpiritHealerConfirm),
    /// `SMSG_PLAYERBINDERROR` (`0x01B6`), owned by SPEC-041.
    SmsgPlayerBindError(SmsgPlayerBindError),
    /// `SMSG_CORPSE_NOT_IN_INSTANCE` (`0x0506`), owned by SPEC-042.
    SmsgCorpseNotInInstance(SmsgCorpseNotInInstance),
    /// `SMSG_SPELL_START` (`0x0131`), owned by SPEC-030.
    SmsgSpellStart(SmsgSpellStart),
    /// `SMSG_SPELL_GO` (`0x0132`), owned by SPEC-030.
    SmsgSpellGo(SmsgSpellGo),
    /// `SMSG_SPELL_FAILURE` (`0x0133`), owned by SPEC-030.
    SmsgSpellFailure(SmsgSpellFailure),
    /// `MSG_CHANNEL_START` (`0x0139`), server-to-client SPEC-030 form.
    SmsgChannelStart(SmsgChannelStart),
    /// `MSG_CHANNEL_UPDATE` (`0x013A`), server-to-client SPEC-030 form.
    SmsgChannelUpdate(SmsgChannelUpdate),
    /// `SMSG_RESUME_CAST_BAR` (`0x014D`), owned by SPEC-030.
    SmsgResumeCastBar(SmsgResumeCastBar),
    /// `SMSG_SPELL_DELAYED` (`0x01E2`), owned by SPEC-030.
    SmsgSpellDelayed(SmsgSpellDelayed),
    /// `SMSG_SPELL_FAILED_OTHER` (`0x02A6`), owned by SPEC-030.
    SmsgSpellFailedOther(SmsgSpellFailedOther),
    /// `SMSG_SPELL_UPDATE_CHAIN_TARGETS` (`0x0330`), owned by SPEC-030.
    SmsgSpellUpdateChainTargets(SmsgSpellUpdateChainTargets),
    /// `SMSG_NOTIFY_DEST_LOC_SPELL_CAST` (`0x048E`), owned by SPEC-030.
    SmsgNotifyDestLocSpellCast(SmsgNotifyDestLocSpellCast),
    /// `SMSG_SET_PROJECTILE_POSITION` (`0x04BF`), owned by SPEC-030.
    SmsgSetProjectilePosition(SmsgSetProjectilePosition),
    /// `SMSG_COOLDOWN_EVENT` (`0x0135`), owned by SPEC-031.
    SmsgCooldownEvent(SmsgCooldownEvent),
    /// `SMSG_BREAK_TARGET` (`0x0152`), owned by SPEC-031.
    SmsgBreakTarget(SmsgBreakTarget),
    /// `SMSG_FISH_NOT_HOOKED` (`0x01C8`), owned by SPEC-031.
    SmsgFishNotHooked(SmsgFishNotHooked),
    /// `SMSG_FISH_ESCAPED` (`0x01C9`), owned by SPEC-031.
    SmsgFishEscaped(SmsgFishEscaped),
    /// `SMSG_PAUSE_MIRROR_TIMER` (`0x01DA`), owned by SPEC-031.
    SmsgPauseMirrorTimer(SmsgPauseMirrorTimer),
    /// `SMSG_STOP_MIRROR_TIMER` (`0x01DB`), owned by SPEC-031.
    SmsgStopMirrorTimer(SmsgStopMirrorTimer),
    /// `SMSG_CLEAR_FAR_SIGHT_IMMEDIATE` (`0x020D`), owned by SPEC-031.
    SmsgClearFarSightImmediate(SmsgClearFarSightImmediate),
    /// `SMSG_PLAY_SPELL_VISUAL` (`0x01F3`), owned by SPEC-031.
    SmsgPlaySpellVisual(SmsgPlaySpellVisual),
    /// `SMSG_PLAY_SPELL_IMPACT` (`0x01F7`), owned by SPEC-031.
    SmsgPlaySpellImpact(SmsgPlaySpellImpact),
    /// `SMSG_SET_FLAT_SPELL_MODIFIER` (`0x0266`), owned by SPEC-031.
    SmsgSetFlatSpellModifier(SmsgSetFlatSpellModifier),
    /// `SMSG_SET_PCT_SPELL_MODIFIER` (`0x0267`), owned by SPEC-031.
    SmsgSetPctSpellModifier(SmsgSetPctSpellModifier),
    /// `SMSG_SPELLBREAKLOG` (`0x014F`), owned by SPEC-031.
    SmsgSpellBreakLog(SmsgSpellBreakLog),
    /// `SMSG_START_MIRROR_TIMER` (`0x01D9`), owned by SPEC-031.
    SmsgStartMirrorTimer(SmsgStartMirrorTimer),
    /// `SMSG_CLEAR_COOLDOWN` (`0x01DE`), owned by SPEC-031.
    SmsgClearCooldown(SmsgClearCooldown),
    /// `SMSG_CANCEL_AUTO_REPEAT` (`0x029C`), owned by SPEC-031.
    SmsgCancelAutoRepeat(SmsgCancelAutoRepeat),
    /// `SMSG_SUMMON_REQUEST` (`0x02AB`), owned by SPEC-031.
    SmsgSummonRequest(SmsgSummonRequest),
    /// `SMSG_FEIGN_DEATH_RESISTED` (`0x02B4`), owned by SPEC-031.
    SmsgFeignDeathResisted(SmsgFeignDeathResisted),
    /// `SMSG_PLAYER_SKINNED` (`0x02BC`), owned by SPEC-031.
    SmsgPlayerSkinned(SmsgPlayerSkinned),
    /// `SMSG_UPDATE_COMBO_POINTS` (`0x039D`), owned by SPEC-031.
    SmsgUpdateComboPoints(SmsgUpdateComboPoints),
    /// `SMSG_CLEAR_TARGET` (`0x03BF`), owned by SPEC-031.
    SmsgClearTarget(SmsgClearTarget),
    /// `SMSG_MIRRORIMAGE_DATA` (`0x0402`), owned by SPEC-031.
    SmsgMirrorimageData(SmsgMirrorimageData),
    /// `SMSG_TOTEM_CREATED` (`0x0413`), owned by SPEC-031.
    SmsgTotemCreated(SmsgTotemCreated),
    /// `SMSG_HEALTH_UPDATE` (`0x047F`), owned by SPEC-031.
    SmsgHealthUpdate(SmsgHealthUpdate),
    /// `SMSG_POWER_UPDATE` (`0x0480`), owned by SPEC-031.
    SmsgPowerUpdate(SmsgPowerUpdate),
    /// `SMSG_CONVERT_RUNE` (`0x0486`), owned by SPEC-031.
    SmsgConvertRune(SmsgConvertRune),
    /// `SMSG_RESYNC_RUNES` (`0x0487`), owned by SPEC-031.
    SmsgResyncRunes(SmsgResyncRunes),
    /// `SMSG_ADD_RUNE_POWER` (`0x0488`), owned by SPEC-031.
    SmsgAddRunePower(SmsgAddRunePower),
    /// `SMSG_MODIFY_COOLDOWN` (`0x0491`), owned by SPEC-031.
    SmsgModifyCooldown(SmsgModifyCooldown),
    /// `SMSG_AURA_UPDATE` (`0x0496`), owned by SPEC-031.
    SmsgAuraUpdate(SmsgAuraUpdate),
    /// `SMSG_SPELLHEALLOG` (`0x0150`), owned by SPEC-032.
    SmsgSpellHealLog(SmsgSpellHealLog),
    /// `SMSG_SPELLENERGIZELOG` (`0x0151`), owned by SPEC-032.
    SmsgSpellEnergizeLog(SmsgSpellEnergizeLog),
    /// `SMSG_ENCHANTMENTLOG` (`0x01D7`), owned by SPEC-032.
    SmsgEnchantmentLog(SmsgEnchantmentLog),
    /// `SMSG_PARTYKILLLOG` (`0x01F5`), owned by SPEC-032.
    SmsgPartyKillLog(SmsgPartyKillLog),
    /// `SMSG_SPELLDAMAGESHIELD` (`0x024F`), owned by SPEC-032.
    SmsgSpellDamageShield(SmsgSpellDamageShield),
    /// `SMSG_SPELLINSTAKILLLOG` (`0x032F`), owned by SPEC-032.
    SmsgSpellInstakillLog(SmsgSpellInstakillLog),
    /// `SMSG_SPELLORDAMAGE_IMMUNE` (`0x0263`), owned by SPEC-032.
    SmsgSpellOrDamageImmune(SmsgSpellOrDamageImmune),
    /// `SMSG_COMBAT_EVENT_FAILED` (`0x0261`), owned by SPEC-032.
    SmsgCombatEventFailed(SmsgCombatEventFailed),
    /// `SMSG_SPELLDISPELLOG` (`0x027B`), owned by SPEC-032.
    SmsgSpellDispelLog(SmsgSpellDispelLog),
    /// `SMSG_SPELLSTEALLOG` (`0x0333`), owned by SPEC-032.
    SmsgSpellStealLog(SmsgSpellStealLog),
    /// `SMSG_HIGHEST_THREAT_UPDATE` (`0x0482`), owned by SPEC-032.
    SmsgHighestThreatUpdate(SmsgHighestThreatUpdate),
    /// `SMSG_THREAT_UPDATE` (`0x0483`), owned by SPEC-032.
    SmsgThreatUpdate(SmsgThreatUpdate),
    /// `SMSG_THREAT_REMOVE` (`0x0484`), owned by SPEC-032.
    SmsgThreatRemove(SmsgThreatRemove),
    /// `SMSG_THREAT_CLEAR` (`0x0485`), owned by SPEC-032.
    SmsgThreatClear(SmsgThreatClear),
    /// `SMSG_SPELLLOGMISS` (`0x024B`), owned by SPEC-032.
    SmsgSpellLogMiss(SmsgSpellLogMiss),
    /// `SMSG_SPELLLOGEXECUTE` (`0x024C`), owned by SPEC-032.
    SmsgSpellLogExecute(SmsgSpellLogExecute),
    /// `SMSG_PERIODICAURALOG` (`0x024E`), owned by SPEC-032.
    SmsgPeriodicAuraLog(SmsgPeriodicAuraLog),
    /// `SMSG_SPELLNONMELEEDAMAGELOG` (`0x0250`), owned by SPEC-032.
    SmsgSpellNonMeleeDamageLog(SmsgSpellNonMeleeDamageLog),
    /// `SMSG_DAMAGE_CALC_LOG` (`0x027C`), owned by SPEC-032.
    SmsgDamageCalcLog(SmsgDamageCalcLog),
    /// `SMSG_SEND_ALL_COMBAT_LOG` (`0x0514`), owned by SPEC-032.
    SmsgCombatLogMultiple(SmsgCombatLogMultiple),
    /// `SMSG_READ_ITEM_OK` (`0x00AE`), owned by SPEC-034.
    SmsgReadItemOk(SmsgReadItemOk),
    /// `SMSG_READ_ITEM_FAILED` (`0x00AF`), owned by SPEC-034.
    SmsgReadItemFailed(SmsgReadItemFailed),
    /// `SMSG_ITEM_COOLDOWN` (`0x00B0`), owned by SPEC-034.
    SmsgItemCooldown(SmsgItemCooldown),
    /// `SMSG_INVENTORY_CHANGE_FAILURE` (`0x0112`), owned by SPEC-034.
    SmsgInventoryChangeFailure(SmsgInventoryChangeFailure),
    /// `SMSG_OPEN_CONTAINER` (`0x0113`), owned by SPEC-034.
    SmsgOpenContainer(SmsgOpenContainer),
    /// `SMSG_EQUIPMENT_SET_SAVED` (`0x0137`), owned by SPEC-034.
    SmsgEquipmentSetSaved(SmsgEquipmentSetSaved),
    /// `SMSG_ITEM_PUSH_RESULT` (`0x0166`), owned by SPEC-034.
    SmsgItemPushResult(SmsgItemPushResult),
    /// `SMSG_BUY_FAILED` (`0x01A5`), owned by SPEC-034.
    SmsgBuyFailed(SmsgBuyFailed),
    /// `SMSG_ITEM_TIME_UPDATE` (`0x01EA`), owned by SPEC-034.
    SmsgItemTimeUpdate(SmsgItemTimeUpdate),
    /// `SMSG_ITEM_ENCHANT_TIME_UPDATE` (`0x01EB`), owned by SPEC-034.
    SmsgItemEnchantTimeUpdate(SmsgItemEnchantTimeUpdate),
    /// `SMSG_ITEM_REFUND_INFO_RESPONSE` (`0x04B2`), owned by SPEC-034.
    SmsgItemRefundInfoResponse(SmsgItemRefundInfoResponse),
    /// `SMSG_ITEM_REFUND_RESULT` (`0x04B5`), owned by SPEC-034.
    SmsgItemRefundResult(SmsgItemRefundResult),
    /// `SMSG_EQUIPMENT_SET_LIST` (`0x04BC`), owned by SPEC-034.
    SmsgEquipmentSetList(SmsgEquipmentSetList),
    /// `SMSG_EQUIPMENT_SET_USE_RESULT` (`0x04D6`), owned by SPEC-034.
    SmsgEquipmentSetUseResult(SmsgEquipmentSetUseResult),
    /// `SMSG_SOCKET_GEMS_RESULT` (`0x050B`), owned by SPEC-034.
    SmsgSocketGemsResult(SmsgSocketGemsResult),
    /// `MSG_AUCTION_HELLO` (`0x0255`), S→C, owned by SPEC-038.
    SmsgAuctionHello(SmsgAuctionHello),
    /// `SMSG_AUCTION_COMMAND_RESULT` (`0x025B`), owned by SPEC-038.
    SmsgAuctionCommandResult(SmsgAuctionCommandResult),
    /// `SMSG_AUCTION_LIST_RESULT` (`0x025C`), owned by SPEC-038.
    SmsgAuctionListResult(SmsgAuctionListResult),
    /// `SMSG_AUCTION_OWNER_LIST_RESULT` (`0x025D`), owned by SPEC-038.
    SmsgAuctionOwnerListResult(SmsgAuctionOwnerListResult),
    /// `SMSG_AUCTION_BIDDER_NOTIFICATION` (`0x025E`), owned by SPEC-038.
    SmsgAuctionBidderNotification(SmsgAuctionBidderNotification),
    /// `SMSG_AUCTION_OWNER_NOTIFICATION` (`0x025F`), owned by SPEC-038.
    SmsgAuctionOwnerNotification(SmsgAuctionOwnerNotification),
    /// `SMSG_AUCTION_BIDDER_LIST_RESULT` (`0x0265`), owned by SPEC-038.
    SmsgAuctionBidderListResult(SmsgAuctionBidderListResult),
    /// `SMSG_AUCTION_REMOVED_NOTIFICATION` (`0x028D`), owned by SPEC-038.
    SmsgAuctionRemovedNotification(SmsgAuctionRemovedNotification),
    /// `SMSG_AUCTION_LIST_PENDING_SALES` (`0x0490`), owned by SPEC-038.
    SmsgAuctionListPendingSales(SmsgAuctionListPendingSales),
    /// `SMSG_QUESTGIVER_STATUS` (`0x0183`), owned by SPEC-040.
    SmsgQuestgiverStatus(SmsgQuestgiverStatus),
    /// `SMSG_QUESTGIVER_QUEST_INVALID` (`0x018F`), owned by SPEC-040.
    SmsgQuestgiverQuestInvalid(SmsgQuestgiverQuestInvalid),
    /// `SMSG_QUESTGIVER_QUEST_COMPLETE` (`0x0191`), native body owned by SPEC-040.
    SmsgQuestgiverQuestComplete(SmsgQuestgiverQuestComplete),
    /// `SMSG_QUESTGIVER_QUEST_FAILED` (`0x0192`), owned by SPEC-040.
    SmsgQuestgiverQuestFailed(SmsgQuestgiverQuestFailed),
    /// `SMSG_QUESTLOG_FULL` (`0x0195`), owned by SPEC-040.
    SmsgQuestLogFull(SmsgQuestLogFull),
    /// `SMSG_QUESTUPDATE_FAILED` (`0x0196`), owned by SPEC-040.
    SmsgQuestUpdateFailed(SmsgQuestUpdateFailed),
    /// `SMSG_QUESTUPDATE_FAILEDTIMER` (`0x0197`), owned by SPEC-040.
    SmsgQuestUpdateFailedTimer(SmsgQuestUpdateFailedTimer),
    /// `SMSG_QUESTUPDATE_COMPLETE` (`0x0198`), owned by SPEC-040.
    SmsgQuestUpdateComplete(SmsgQuestUpdateComplete),
    /// `SMSG_QUESTUPDATE_ADD_KILL` (`0x0199`), owned by SPEC-040.
    SmsgQuestUpdateAddKill(SmsgQuestUpdateAddKill),
    /// `SMSG_QUESTUPDATE_ADD_PVP_KILL` (`0x046F`), three-u32 body from SPEC-051.
    SmsgQuestUpdateAddPvpKill(SmsgQuestUpdateAddPvpKill),
    /// S→C `MSG_QUEST_PUSH_RESULT` (`0x0276`), owned by SPEC-040.
    SmsgQuestPushResult(SmsgQuestPushResult),
    /// `SMSG_QUEST_FORCE_REMOVE` (`0x021E`), owned by SPEC-040.
    SmsgQuestForceRemove(SmsgQuestForceRemove),
    /// `SMSG_QUESTGIVER_STATUS_MULTIPLE` (`0x0418`), owned by SPEC-040.
    SmsgQuestgiverStatusMultiple(SmsgQuestgiverStatusMultiple),
    /// `SMSG_QUEST_CONFIRM_ACCEPT` (`0x019C`), owned by SPEC-040.
    SmsgQuestConfirmAccept(SmsgQuestConfirmAccept),
    /// `SMSG_QUERY_QUESTS_COMPLETED_RESPONSE` (`0x0501`), owned by SPEC-040.
    SmsgQueryQuestsCompletedResponse(SmsgQueryQuestsCompletedResponse),
    /// `SMSG_QUEST_POI_QUERY_RESPONSE` (`0x01E4`), owned by SPEC-040.
    SmsgQuestPoiQueryResponse(SmsgQuestPoiQueryResponse),
    /// `SMSG_GOSSIP_MESSAGE` (`0x017D`), owned by SPEC-041.
    SmsgGossipMessage(SmsgGossipMessage),
    /// `SMSG_GOSSIP_COMPLETE` (`0x017E`), owned by SPEC-041.
    SmsgGossipComplete(SmsgGossipComplete),
    /// `SMSG_NPC_TEXT_UPDATE` (`0x0180`), owned by SPEC-041.
    SmsgNpcTextUpdate(SmsgNpcTextUpdate),
    /// `SMSG_GOSSIP_POI` (`0x0224`), owned by SPEC-041.
    SmsgGossipPoi(SmsgGossipPoi),
    /// `SMSG_QUEST_QUERY_RESPONSE` (`0x005D`), owned by SPEC-040.
    SmsgQuestQueryResponse(SmsgQuestQueryResponse),
    /// `SMSG_QUESTGIVER_QUEST_LIST` (`0x0185`), owned by SPEC-040.
    SmsgQuestgiverQuestList(SmsgQuestgiverQuestList),
    /// `SMSG_QUESTGIVER_QUEST_DETAILS` (`0x0188`), owned by SPEC-040.
    SmsgQuestgiverQuestDetails(SmsgQuestgiverQuestDetails),
    /// `SMSG_QUESTGIVER_REQUEST_ITEMS` (`0x018B`), owned by SPEC-040.
    SmsgQuestgiverRequestItems(SmsgQuestgiverRequestItems),
    /// `SMSG_QUESTGIVER_OFFER_REWARD` (`0x018D`), owned by SPEC-040.
    SmsgQuestgiverOfferReward(SmsgQuestgiverOfferReward),
    /// `SMSG_LIST_INVENTORY` (`0x019F`), owned by SPEC-035.
    SmsgListInventory(SmsgListInventory),
    /// `SMSG_SELL_ITEM` (`0x01A1`), owned by SPEC-035.
    SmsgSellItem(SmsgSellItem),
    /// `SMSG_BUY_ITEM` (`0x01A4`), owned by SPEC-035.
    SmsgBuyItem(SmsgBuyItem),
    /// `SMSG_TRAINER_LIST` (`0x01B1`), owned by SPEC-035.
    SmsgTrainerList(SmsgTrainerList),
    /// `SMSG_TRAINER_BUY_SUCCEEDED` (`0x01B3`), owned by SPEC-035.
    SmsgTrainerBuySucceeded(SmsgTrainerBuySucceeded),
    /// `SMSG_TRAINER_BUY_FAILED` (`0x01B4`), owned by SPEC-035.
    SmsgTrainerBuyFailed(SmsgTrainerBuyFailed),
    /// `SMSG_SHOW_BANK` (`0x01B8`), owned by SPEC-035.
    SmsgShowBank(SmsgShowBank),
    /// `SMSG_BUY_BANK_SLOT_RESULT` (`0x01BA`), owned by SPEC-035.
    SmsgBuyBankSlotResult(SmsgBuyBankSlotResult),
    /// `SMSG_LOOT_RESPONSE` (`0x0160`), owned by SPEC-036.
    SmsgLootResponse(SmsgLootResponse),
    /// `SMSG_LOOT_RELEASE_RESPONSE` (`0x0161`), owned by SPEC-036.
    SmsgLootReleaseResponse(SmsgLootReleaseResponse),
    /// `SMSG_LOOT_REMOVED` (`0x0162`), owned by SPEC-036.
    SmsgLootRemoved(SmsgLootRemoved),
    /// `SMSG_LOOT_MONEY_NOTIFY` (`0x0163`), owned by SPEC-036.
    SmsgLootMoneyNotify(SmsgLootMoneyNotify),
    /// `SMSG_LOOT_ITEM_NOTIFY` (`0x0164`), owned by SPEC-036.
    SmsgLootItemNotify(SmsgLootItemNotify),
    /// `SMSG_LOOT_CLEAR_MONEY` (`0x0165`), owned by SPEC-036.
    SmsgLootClearMoney(SmsgLootClearMoney),
    /// S→C `MSG_RANDOM_ROLL` (`0x01FB`), owned by SPEC-036.
    RandomRollServer(MsgRandomRollServer),
    /// `SMSG_LOOT_ALL_PASSED` (`0x029E`), owned by SPEC-036.
    SmsgLootAllPassed(SmsgLootAllPassed),
    /// `SMSG_LOOT_ROLL_WON` (`0x029F`), owned by SPEC-036.
    SmsgLootRollWon(SmsgLootRollWon),
    /// `SMSG_LOOT_START_ROLL` (`0x02A1`), owned by SPEC-036.
    SmsgLootStartRoll(SmsgLootStartRoll),
    /// `SMSG_LOOT_ROLL` (`0x02A2`), owned by SPEC-036.
    SmsgLootRoll(SmsgLootRoll),
    /// `SMSG_LOOT_MASTER_LIST` (`0x02A4`), owned by SPEC-036.
    SmsgLootMasterList(SmsgLootMasterList),
    /// `SMSG_LOOT_LIST` (`0x03F9`), owned by SPEC-036.
    SmsgLootList(SmsgLootList),
    /// `SMSG_LOOT_SLOT_CHANGED` (`0x04FD`), owned by SPEC-036.
    SmsgLootSlotChanged(SmsgLootSlotChanged),
    /// `SMSG_INITIAL_SPELLS` (`0x012A`), owned by SPEC-033.
    SmsgInitialSpells(SmsgInitialSpells),
    /// `SMSG_SET_PROFICIENCY` (`0x0127`), owned by SPEC-033.
    SmsgSetProficiency(SmsgSetProficiency),
    /// `SMSG_LEARNED_SPELL` (`0x012B`), owned by SPEC-033.
    SmsgLearnedSpell(SmsgLearnedSpell),
    /// `SMSG_SUPERCEDED_SPELL` (`0x012C`), owned by SPEC-033.
    SmsgSupercededSpell(SmsgSupercededSpell),
    /// `SMSG_REMOVED_SPELL` (`0x0203`), owned by SPEC-033.
    SmsgRemovedSpell(SmsgRemovedSpell),
    /// S→C `MSG_TALENT_WIPE_CONFIRM` (`0x02AA`), owned by SPEC-033.
    SmsgTalentWipeConfirm(SmsgTalentWipeConfirmServer),
    /// `SMSG_INSPECT_TALENT` (`0x03F4`), owned by SPEC-033.
    SmsgInspectTalent(SmsgInspectTalent),
    /// `SMSG_SEND_UNLEARN_SPELLS` (`0x041E`), owned by SPEC-033.
    SmsgSendUnlearnSpells(SmsgSendUnlearnSpells),
    /// `SMSG_TALENTS_INFO` (`0x04C0`), owned by SPEC-033.
    SmsgTalentsInfo(SmsgTalentsInfo),
    /// `SMSG_LFG_PLAYER_REWARD` (`0x01FF`), owned by SPEC-053.
    SmsgLfgPlayerReward(SmsgLfgPlayerReward),
    /// `SMSG_LFG_OFFER_CONTINUE` (`0x0293`), owned by SPEC-053.
    SmsgLfgOfferContinue(SmsgLfgOfferContinue),
    /// `SMSG_LFG_ROLE_CHOSEN` (`0x02BB`), owned by SPEC-053.
    SmsgLfgRoleChosen(SmsgLfgRoleChosen),
    /// `SMSG_UPDATE_LFG_LIST` (`0x0360`), owned by SPEC-053.
    SmsgUpdateLfgList(SmsgUpdateLfgList),
    /// `SMSG_LFG_PROPOSAL_UPDATE` (`0x0361`), owned by SPEC-053.
    SmsgLfgProposalUpdate(SmsgLfgProposalUpdate),
    /// `SMSG_LFG_ROLE_CHECK_UPDATE` (`0x0363`), owned by SPEC-053.
    SmsgLfgRoleCheckUpdate(SmsgLfgRoleCheckUpdate),
    /// `SMSG_LFG_JOIN_RESULT` (`0x0364`), owned by SPEC-053.
    SmsgLfgJoinResult(SmsgLfgJoinResult),
    /// `SMSG_LFG_QUEUE_STATUS` (`0x0365`), owned by SPEC-053.
    SmsgLfgQueueStatus(SmsgLfgQueueStatus),
    /// `SMSG_LFG_UPDATE_PLAYER` (`0x0367`), owned by SPEC-053.
    SmsgLfgUpdatePlayer(SmsgLfgUpdatePlayer),
    /// `SMSG_LFG_UPDATE_PARTY` (`0x0368`), owned by SPEC-053.
    SmsgLfgUpdateParty(SmsgLfgUpdateParty),
    /// `SMSG_LFG_UPDATE_SEARCH` (`0x0369`), owned by SPEC-053.
    SmsgLfgUpdateSearch(SmsgLfgUpdateSearch),
    /// `SMSG_LFG_BOOT_PROPOSAL_UPDATE` (`0x036D`), owned by SPEC-053.
    SmsgLfgBootProposalUpdate(SmsgLfgBootProposalUpdate),
    /// `SMSG_LFG_PLAYER_INFO` (`0x036F`), owned by SPEC-053.
    SmsgLfgPlayerInfo(SmsgLfgPlayerInfo),
    /// `SMSG_LFG_PARTY_INFO` (`0x0372`), owned by SPEC-053.
    SmsgLfgPartyInfo(SmsgLfgPartyInfo),
    /// `SMSG_LFG_DISABLED` (`0x0398`), owned by SPEC-053.
    SmsgLfgDisabled(SmsgLfgDisabled),
    /// `SMSG_OPEN_LFG_DUNGEON_FINDER` (`0x0515`), owned by SPEC-053.
    SmsgOpenLfgDungeonFinder(SmsgOpenLfgDungeonFinder),
}

impl ServerWorldPayload {
    /// Returns the exact server opcode represented by this payload.
    #[expect(
        clippy::too_many_lines,
        reason = "exhaustive mapping keeps each canonical owner opcode explicit"
    )]
    pub const fn opcode(&self) -> ServerOpcode {
        match self {
            Self::SmsgCheckForBots(_) => ServerOpcode::new(SmsgCheckForBots::OPCODE),
            Self::SmsgCooldownCheat(_) => ServerOpcode::new(SmsgCooldownCheat::OPCODE),
            Self::SmsgTestDropRateResult(_) => ServerOpcode::new(SmsgTestDropRateResult::OPCODE),
            Self::SmsgCheatDumpItemsDebugOnlyResponse(_) => ServerOpcode::new(0x039B),
            Self::SmsgForceActionShow(_) => ServerOpcode::new(SmsgForceActionShow::OPCODE),
            Self::SmsgGodmode(_) => ServerOpcode::new(SmsgGodmode::OPCODE),
            Self::SmsgMovementUpdate(message) => ServerOpcode::new(message.kind().opcode()),
            Self::SmsgCounterCommand(message) => ServerOpcode::new(message.kind().opcode()),
            Self::SmsgRateCommand(message) => ServerOpcode::new(message.kind().opcode()),
            Self::SmsgMoveKnockBack(_) => ServerOpcode::new(SmsgMoveKnockBack::OPCODE),
            Self::SmsgMoveKnockBackBroadcast(_) => {
                ServerOpcode::new(SmsgMoveKnockBackBroadcast::OPCODE)
            }
            Self::SmsgMonsterMove(_) => ServerOpcode::new(SmsgMonsterMove::OPCODE),
            Self::SmsgMonsterMoveTransport(_) => {
                ServerOpcode::new(SmsgMonsterMoveTransport::OPCODE)
            }
            Self::SplineRate(message) => ServerOpcode::new(message.kind().opcode()),
            Self::SplineState(message) => ServerOpcode::new(message.kind().opcode()),
            Self::SmsgFlightSplineSync(_) => ServerOpcode::new(SmsgFlightSplineSync::OPCODE),
            Self::SmsgMountResult(_) => ServerOpcode::new(SmsgMountresult::OPCODE),
            Self::SmsgDismountResult(_) => ServerOpcode::new(SmsgDismountresult::OPCODE),
            Self::SmsgMountSpecialAnimation(_) => ServerOpcode::new(SmsgMountspecialAnim::OPCODE),
            Self::SmsgShowTaxiNodes(_) => ServerOpcode::new(SmsgShowtaxinodes::OPCODE),
            Self::SmsgTaxiNodeStatus(_) => ServerOpcode::new(SmsgTaxinodeStatus::OPCODE),
            Self::SmsgActivateTaxiReply(_) => ServerOpcode::new(SmsgActivatetaxireply::OPCODE),
            Self::SmsgNewTaxiPath(_) => ServerOpcode::new(SmsgNewTaxiPath::OPCODE),
            Self::SmsgDismount(_) => ServerOpcode::new(SmsgDismount::OPCODE),
            Self::SmsgOnCancelExpectedRideVehicleAura(_) => {
                ServerOpcode::new(SmsgOnCancelExpectedRideVehicleAura::OPCODE)
            }
            Self::SmsgPlayerVehicleData(_) => ServerOpcode::new(SmsgPlayerVehicleData::OPCODE),
            Self::SmsgAiReaction(_) => ServerOpcode::new(SmsgAiReaction::OPCODE),
            Self::SmsgAttackStart(_) => ServerOpcode::new(SmsgAttackStart::OPCODE),
            Self::SmsgAttackStop(_) => ServerOpcode::new(SmsgAttackStop::OPCODE),
            Self::SmsgAttackSwingNotInRange(_) => {
                ServerOpcode::new(SmsgAttackSwingNotInRange::OPCODE)
            }
            Self::SmsgAttackSwingBadFacing(_) => {
                ServerOpcode::new(SmsgAttackSwingBadFacing::OPCODE)
            }
            Self::SmsgAttackSwingDeadTarget(_) => {
                ServerOpcode::new(SmsgAttackSwingDeadTarget::OPCODE)
            }
            Self::SmsgAttackSwingCantAttack(_) => {
                ServerOpcode::new(SmsgAttackSwingCantAttack::OPCODE)
            }
            Self::SmsgAttackerStateUpdate(_) => ServerOpcode::new(SmsgAttackerStateUpdate::OPCODE),
            Self::SmsgCancelCombat(_) => ServerOpcode::new(SmsgCancelCombat::OPCODE),
            Self::SmsgDuelRequested(_) => ServerOpcode::new(SmsgDuelRequested::OPCODE),
            Self::SmsgDuelOutOfBounds(_) => ServerOpcode::new(SmsgDuelOutOfBounds::OPCODE),
            Self::SmsgDuelInBounds(_) => ServerOpcode::new(SmsgDuelInBounds::OPCODE),
            Self::SmsgDuelComplete(_) => ServerOpcode::new(SmsgDuelComplete::OPCODE),
            Self::SmsgDuelWinner(_) => ServerOpcode::new(SmsgDuelWinner::OPCODE),
            Self::SmsgEnvironmentalDamageLog(_) => {
                ServerOpcode::new(SmsgEnvironmentalDamageLog::OPCODE)
            }
            Self::SmsgZoneUnderAttack(_) => ServerOpcode::new(SmsgZoneUnderAttack::OPCODE),
            Self::SmsgProcResist(_) => ServerOpcode::new(SmsgProcResist::OPCODE),
            Self::SmsgResetRangedCombatTimer(_) => {
                ServerOpcode::new(SmsgResetRangedCombatTimer::OPCODE)
            }
            Self::SmsgDuelCountdown(_) => ServerOpcode::new(SmsgDuelCountdown::OPCODE),
            Self::SmsgDurabilityDamageDeath(_) => {
                ServerOpcode::new(SmsgDurabilityDamageDeath::OPCODE)
            }
            Self::SmsgClientControlUpdate(_) => ServerOpcode::new(SmsgClientControlUpdate::OPCODE),
            Self::SmsgMoveTimeSkipped(_) => ServerOpcode::new(SmsgMoveTimeSkipped::OPCODE),
            Self::SmsgMoveSetCanTransitionBetweenSwimAndFly(_) => {
                ServerOpcode::new(SmsgMoveSetCanTransitionBetweenSwimAndFly::OPCODE)
            }
            Self::SmsgMoveUnsetCanTransitionBetweenSwimAndFly(_) => {
                ServerOpcode::new(SmsgMoveUnsetCanTransitionBetweenSwimAndFly::OPCODE)
            }
            Self::SmsgMoveSetCollisionHgt(_) => ServerOpcode::new(SmsgMoveSetCollisionHgt::OPCODE),
            Self::SmsgForceRunSpeedChange(_) => ServerOpcode::new(SmsgForceRunSpeedChange::OPCODE),
            Self::SmsgRateUpdate(message) => ServerOpcode::new(message.kind().opcode()),
            Self::SmsgDestructibleBuildingDamage(_) => {
                ServerOpcode::new(SmsgDestructibleBuildingDamage::OPCODE)
            }
            Self::SmsgGameObjectCustomAnimation(_) => {
                ServerOpcode::new(SmsgGameObjectCustomAnimation::OPCODE)
            }
            Self::SmsgGameObjectPageText(_) => ServerOpcode::new(SmsgGameObjectPageText::OPCODE),
            Self::SmsgGameObjectDespawnAnimation(_) => {
                ServerOpcode::new(SmsgGameObjectDespawnAnimation::OPCODE)
            }
            Self::SmsgPlayObjectSound(_) => ServerOpcode::new(SmsgPlayObjectSound::OPCODE),
            Self::SmsgGameObjectResetState(_) => {
                ServerOpcode::new(SmsgGameObjectResetState::OPCODE)
            }
            Self::SmsgAreaTriggerMessage(_) => ServerOpcode::new(SmsgAreaTriggerMessage::OPCODE),
            Self::SmsgCalendarSendCalendar(_) => {
                ServerOpcode::new(SmsgCalendarSendCalendar::OPCODE)
            }
            Self::SmsgCalendarSendEvent(_) => ServerOpcode::new(SmsgCalendarSendEvent::OPCODE),
            Self::SmsgCalendarFilterGuild(_) => ServerOpcode::new(SmsgCalendarFilterGuild::OPCODE),
            Self::SmsgCalendarArenaTeam(_) => ServerOpcode::new(SmsgCalendarArenaTeam::OPCODE),
            Self::SmsgCalendarEventInvite(_) => ServerOpcode::new(SmsgCalendarEventInvite::OPCODE),
            Self::SmsgCalendarEventInviteRemoved(_) => {
                ServerOpcode::new(SmsgCalendarEventInviteRemoved::OPCODE)
            }
            Self::SmsgCalendarEventStatus(_) => ServerOpcode::new(SmsgCalendarEventStatus::OPCODE),
            Self::SmsgCalendarCommandResult(_) => {
                ServerOpcode::new(SmsgCalendarCommandResult::OPCODE)
            }
            Self::SmsgCalendarRaidLockoutAdded(_) => {
                ServerOpcode::new(SmsgCalendarRaidLockoutAdded::OPCODE)
            }
            Self::SmsgCalendarRaidLockoutRemoved(_) => {
                ServerOpcode::new(SmsgCalendarRaidLockoutRemoved::OPCODE)
            }
            Self::SmsgCalendarEventInviteAlert(_) => {
                ServerOpcode::new(SmsgCalendarEventInviteAlert::OPCODE)
            }
            Self::SmsgCalendarEventInviteRemovedAlert(_) => {
                ServerOpcode::new(SmsgCalendarEventInviteRemovedAlert::OPCODE)
            }
            Self::SmsgCalendarEventInviteStatusAlert(_) => {
                ServerOpcode::new(SmsgCalendarEventInviteStatusAlert::OPCODE)
            }
            Self::SmsgCalendarEventRemovedAlert(_) => {
                ServerOpcode::new(SmsgCalendarEventRemovedAlert::OPCODE)
            }
            Self::SmsgCalendarEventUpdatedAlert(_) => {
                ServerOpcode::new(SmsgCalendarEventUpdatedAlert::OPCODE)
            }
            Self::SmsgCalendarEventModeratorStatusAlert(_) => {
                ServerOpcode::new(SmsgCalendarEventModeratorStatusAlert::OPCODE)
            }
            Self::SmsgCalendarSendNumPending(_) => {
                ServerOpcode::new(SmsgCalendarSendNumPending::OPCODE)
            }
            Self::SmsgCalendarEventInviteNotes(_) => {
                ServerOpcode::new(SmsgCalendarEventInviteNotes::OPCODE)
            }
            Self::SmsgCalendarEventInviteNotesAlert(_) => {
                ServerOpcode::new(SmsgCalendarEventInviteNotesAlert::OPCODE)
            }
            Self::SmsgCalendarRaidLockoutUpdated(_) => {
                ServerOpcode::new(SmsgCalendarRaidLockoutUpdated::OPCODE)
            }
            Self::SmsgCalendarClearPendingAction(_) => {
                ServerOpcode::new(SmsgCalendarClearPendingAction::OPCODE)
            }
            Self::SmsgAccountDataTimes(_) => ServerOpcode::new(SmsgAccountDataTimes::OPCODE),
            Self::SmsgActionButtons(_) => ServerOpcode::new(SmsgActionButtons::OPCODE),
            Self::SmsgUpdateAccountData(_) => ServerOpcode::new(SmsgUpdateAccountData::OPCODE),
            Self::SmsgUpdateAccountDataComplete(_) => {
                ServerOpcode::new(SmsgUpdateAccountDataComplete::OPCODE)
            }
            Self::SmsgClientcacheVersion(_) => ServerOpcode::new(SmsgClientcacheVersion::OPCODE),
            Self::SmsgAchievementEarned(_) => ServerOpcode::new(SmsgAchievementEarned::OPCODE),
            Self::SmsgCriteriaUpdate(_) => ServerOpcode::new(SmsgCriteriaUpdate::OPCODE),
            Self::SmsgRespondInspectAchievements(_) => {
                ServerOpcode::new(SmsgRespondInspectAchievements::OPCODE)
            }
            Self::SmsgAllAchievementData(_) => ServerOpcode::new(SmsgAllAchievementData::OPCODE),
            Self::SmsgServerFirstAchievement(_) => {
                ServerOpcode::new(SmsgServerFirstAchievement::OPCODE)
            }
            Self::SmsgCriteriaDeleted(_) => ServerOpcode::new(SmsgCriteriaDeleted::OPCODE),
            Self::SmsgAchievementDeleted(_) => ServerOpcode::new(SmsgAchievementDeleted::OPCODE),
            Self::SmsgAddonInfo(_) => ServerOpcode::new(SmsgAddonInfo::OPCODE),
            Self::SmsgKickReason(_) => ServerOpcode::new(SmsgKickReason::OPCODE),
            Self::SmsgCastFailed(_) => ServerOpcode::new(SmsgCastFailed::OPCODE),
            Self::SmsgPetCastFailed(_) => ServerOpcode::new(SmsgPetCastFailed::OPCODE),
            Self::SmsgSpellCooldown(_) => ServerOpcode::new(SmsgSpellCooldown::OPCODE),
            Self::SmsgAuraUpdateAll(_) => ServerOpcode::new(SmsgAuraUpdateAll::OPCODE),
            Self::SmsgTradeStatus(_) => ServerOpcode::new(SmsgTradeStatus::OPCODE),
            Self::SmsgTradeStatusExtended(_) => ServerOpcode::new(SmsgTradeStatusExtended::OPCODE),
            Self::SmsgRaidTargetUpdate(_) => ServerOpcode::new(SmsgRaidTargetUpdate::OPCODE),
            Self::SmsgAuthChallenge(_) => ServerOpcode::new(SmsgAuthChallenge::OPCODE),
            Self::SmsgAuthResponse(_) => ServerOpcode::new(SmsgAuthResponse::OPCODE),
            Self::SmsgChannelNotify(_) => ServerOpcode::new(SmsgChannelNotify::OPCODE),
            Self::SmsgChannelList(_) => ServerOpcode::new(SmsgChannelList::OPCODE),
            Self::SmsgVoiceSessionRosterUpdate(_) => {
                ServerOpcode::new(SmsgVoiceSessionRosterUpdate::OPCODE)
            }
            Self::SmsgVoiceSessionLeave(_) => ServerOpcode::new(SmsgVoiceSessionLeave::OPCODE),
            Self::SmsgVoiceSetTalkerMuted(_) => ServerOpcode::new(SmsgVoiceSetTalkerMuted::OPCODE),
            Self::SmsgVoiceParentalControls(_) => {
                ServerOpcode::new(SmsgVoiceParentalControls::OPCODE)
            }
            Self::SmsgChannelMemberCount(_) => ServerOpcode::new(SmsgChannelMemberCount::OPCODE),
            Self::SmsgAvailableVoiceChannel(_) => {
                ServerOpcode::new(SmsgAvailableVoiceChannel::OPCODE)
            }
            Self::SmsgComsatReconnectTry(_) => ServerOpcode::new(SmsgComsatReconnectTry::OPCODE),
            Self::SmsgComsatDisconnect(_) => ServerOpcode::new(SmsgComsatDisconnect::OPCODE),
            Self::SmsgComsatConnectFail(_) => ServerOpcode::new(SmsgComsatConnectFail::OPCODE),
            Self::SmsgVoiceChatStatus(_) => ServerOpcode::new(SmsgVoiceChatStatus::OPCODE),
            Self::SmsgVoicesessionFull(_) => ServerOpcode::new(SmsgVoicesessionFull::OPCODE),
            Self::SmsgGuildQueryResponse(_) => ServerOpcode::new(SmsgGuildQueryResponse::OPCODE),
            Self::SmsgGuildInvite(_) => ServerOpcode::new(SmsgGuildInvite::OPCODE),
            Self::SmsgGuildDecline(_) => ServerOpcode::new(SmsgGuildDecline::OPCODE),
            Self::SmsgGuildInfo(_) => ServerOpcode::new(SmsgGuildInfo::OPCODE),
            Self::SmsgGuildRoster(_) => ServerOpcode::new(SmsgGuildRoster::OPCODE),
            Self::SmsgGuildEvent(_) => ServerOpcode::new(SmsgGuildEvent::OPCODE),
            Self::SmsgGuildCommandResult(_) => ServerOpcode::new(SmsgGuildCommandResult::OPCODE),
            Self::SmsgSaveGuildEmblem(_) => ServerOpcode::new(SmsgSaveGuildEmblem::OPCODE),
            Self::SmsgGuildPermissions(_) => ServerOpcode::new(SmsgGuildPermissions::OPCODE),
            Self::SmsgGuildEventLogQuery(_) => ServerOpcode::new(SmsgGuildEventLogQuery::OPCODE),
            Self::SmsgGuildBankList(_) => ServerOpcode::new(SmsgGuildBankList::OPCODE),
            Self::SmsgGuildBankLogQuery(_) => ServerOpcode::new(SmsgGuildBankLogQuery::OPCODE),
            Self::SmsgGuildBankMoneyWithdrawn(_) => {
                ServerOpcode::new(SmsgGuildBankMoneyWithdrawn::OPCODE)
            }
            Self::SmsgGuildBankTextQuery(_) => ServerOpcode::new(SmsgGuildBankTextQuery::OPCODE),
            Self::SmsgPetitionShowlist(_) => ServerOpcode::new(SmsgPetitionShowlist::OPCODE),
            Self::SmsgPetitionShowSignatures(_) => {
                ServerOpcode::new(SmsgPetitionShowSignatures::OPCODE)
            }
            Self::SmsgPetitionSignResults(_) => ServerOpcode::new(SmsgPetitionSignResults::OPCODE),
            Self::SmsgPetitionDecline(_) => ServerOpcode::new(MsgPetitionDecline::SERVER_OPCODE),
            Self::SmsgTurnInPetitionResults(_) => {
                ServerOpcode::new(SmsgTurnInPetitionResults::OPCODE)
            }
            Self::SmsgPetitionQueryResponse(_) => {
                ServerOpcode::new(SmsgPetitionQueryResponse::OPCODE)
            }
            Self::SmsgTabardVendorActivate(_) => {
                ServerOpcode::new(MsgTabardVendorActivate::SERVER_OPCODE)
            }
            Self::SmsgPetitionRename(_) => ServerOpcode::new(MsgPetitionRename::SERVER_OPCODE),
            Self::SmsgOfferPetitionError(_) => ServerOpcode::new(SmsgOfferPetitionError::OPCODE),
            Self::SmsgPetGodMode(_) => ServerOpcode::new(SmsgPetGodMode::OPCODE),
            Self::SmsgPetNameQueryResponse(_) => {
                ServerOpcode::new(SmsgPetNameQueryResponse::OPCODE)
            }
            Self::SmsgPetTameFailure(_) => ServerOpcode::new(SmsgPetTameFailure::OPCODE),
            Self::SmsgPetNameInvalid(_) => ServerOpcode::new(SmsgPetNameInvalid::OPCODE),
            Self::SmsgPetSpells(_) => ServerOpcode::new(SmsgPetSpells::OPCODE),
            Self::SmsgPetMode(_) => ServerOpcode::new(SmsgPetMode::OPCODE),
            Self::SmsgListStabledPets(_) => ServerOpcode::new(SmsgListStabledPets::OPCODE),
            Self::SmsgStableResult(_) => ServerOpcode::new(SmsgStableResult::OPCODE),
            Self::SmsgPetBroken(_) => ServerOpcode::new(SmsgPetBroken::OPCODE),
            Self::SmsgPetActionFeedback(_) => ServerOpcode::new(SmsgPetActionFeedback::OPCODE),
            Self::SmsgPetActionSound(_) => ServerOpcode::new(SmsgPetActionSound::OPCODE),
            Self::SmsgPetDismissSound(_) => ServerOpcode::new(SmsgPetDismissSound::OPCODE),
            Self::SmsgPetRenameable(_) => ServerOpcode::new(SmsgPetRenameable::OPCODE),
            Self::SmsgPetUpdateComboPoints(_) => {
                ServerOpcode::new(SmsgPetUpdateComboPoints::OPCODE)
            }
            Self::SmsgPetLearnedSpell(_) => ServerOpcode::new(SmsgPetLearnedSpell::OPCODE),
            Self::SmsgPetUnlearnedSpell(_) => ServerOpcode::new(SmsgPetUnlearnedSpell::OPCODE),
            Self::SmsgPetGuids(_) => ServerOpcode::new(SmsgPetGuids::OPCODE),
            Self::SmsgBattlefieldPortDenied(_) => {
                ServerOpcode::new(SmsgBattlefieldPortDenied::OPCODE)
            }
            Self::SmsgRemovedFromPvpQueue(_) => ServerOpcode::new(SmsgRemovedFromPvpQueue::OPCODE),
            Self::SmsgBattlefieldList(_) => ServerOpcode::new(SmsgBattlefieldList::OPCODE),
            Self::SmsgPvpCredit(_) => ServerOpcode::new(SmsgPvpCredit::OPCODE),
            Self::SmsgBattlefieldStatus(_) => ServerOpcode::new(SmsgBattlefieldStatus::OPCODE),
            Self::SmsgInspectHonorStats(_) => ServerOpcode::new(SmsgInspectHonorStats::OPCODE),
            Self::SmsgPvpLogData(_) => ServerOpcode::new(SmsgPvpLogData::OPCODE),
            Self::SmsgAreaSpiritHealerTime(_) => {
                ServerOpcode::new(SmsgAreaSpiritHealerTime::OPCODE)
            }
            Self::SmsgBattlegroundPlayerPositions(_) => {
                ServerOpcode::new(SmsgBattlegroundPlayerPositions::OPCODE)
            }
            Self::SmsgBattlegroundPlayerJoined(_) => {
                ServerOpcode::new(SmsgBattlegroundPlayerJoined::OPCODE)
            }
            Self::SmsgBattlegroundPlayerLeft(_) => {
                ServerOpcode::new(SmsgBattlegroundPlayerLeft::OPCODE)
            }
            Self::SmsgReportPvpAfkResult(_) => ServerOpcode::new(SmsgReportPvpAfkResult::OPCODE),
            Self::SmsgBattlegroundInfoThrottled(_) => {
                ServerOpcode::new(SmsgBattlegroundInfoThrottled::OPCODE)
            }
            Self::SmsgBattlefieldMgrEntryInvite(_) => {
                ServerOpcode::new(SmsgBattlefieldMgrEntryInvite::OPCODE)
            }
            Self::SmsgBattlefieldMgrEntered(_) => {
                ServerOpcode::new(SmsgBattlefieldMgrEntered::OPCODE)
            }
            Self::SmsgBattlefieldMgrQueueInvite(_) => {
                ServerOpcode::new(SmsgBattlefieldMgrQueueInvite::OPCODE)
            }
            Self::SmsgBattlefieldMgrQueueRequestResponse(_) => {
                ServerOpcode::new(SmsgBattlefieldMgrQueueRequestResponse::OPCODE)
            }
            Self::SmsgBattlefieldMgrEjectPending(_) => {
                ServerOpcode::new(SmsgBattlefieldMgrEjectPending::OPCODE)
            }
            Self::SmsgBattlefieldMgrEjected(_) => {
                ServerOpcode::new(SmsgBattlefieldMgrEjected::OPCODE)
            }
            Self::SmsgBattlefieldMgrStateChange(_) => {
                ServerOpcode::new(SmsgBattlefieldMgrStateChange::OPCODE)
            }
            Self::SmsgArenaTeamCommandResult(_) => {
                ServerOpcode::new(SmsgArenaTeamCommandResult::OPCODE)
            }
            Self::SmsgArenaTeamQueryResponse(_) => {
                ServerOpcode::new(SmsgArenaTeamQueryResponse::OPCODE)
            }
            Self::SmsgArenaTeamRoster(_) => ServerOpcode::new(SmsgArenaTeamRoster::OPCODE),
            Self::SmsgArenaTeamInvite(_) => ServerOpcode::new(SmsgArenaTeamInvite::OPCODE),
            Self::SmsgArenaTeamEvent(_) => ServerOpcode::new(SmsgArenaTeamEvent::OPCODE),
            Self::SmsgArenaTeamStats(_) => ServerOpcode::new(SmsgArenaTeamStats::OPCODE),
            Self::SmsgArenaError(_) => ServerOpcode::new(SmsgArenaError::OPCODE),
            Self::SmsgInspectArenaTeamsServer(_) => {
                ServerOpcode::new(SmsgInspectArenaTeamsServer::OPCODE)
            }
            Self::SmsgCommentatorStateChanged(_) => {
                ServerOpcode::new(SmsgCommentatorStateChanged::OPCODE)
            }
            Self::SmsgCommentatorMapInfo(_) => ServerOpcode::new(SmsgCommentatorMapInfo::OPCODE),
            Self::SmsgCommentatorPlayerInfo(_) => {
                ServerOpcode::new(SmsgCommentatorPlayerInfo::OPCODE)
            }
            Self::SmsgArenaUnitDestroyed(_) => ServerOpcode::new(SmsgArenaUnitDestroyed::OPCODE),
            Self::SmsgArenaTeamChangeFailedQueued(_) => {
                ServerOpcode::new(SmsgArenaTeamChangeFailedQueued::OPCODE)
            }
            Self::SmsgCommentatorSkirmishQueueResult1(_) => {
                ServerOpcode::new(SmsgCommentatorSkirmishQueueResult1::OPCODE)
            }
            Self::SmsgCommentatorSkirmishQueueResult2(_) => {
                ServerOpcode::new(SmsgCommentatorSkirmishQueueResult2::OPCODE)
            }
            Self::SmsgInitializeFactions(_) => ServerOpcode::new(SmsgInitializeFactions::OPCODE),
            Self::SmsgSetFactionVisible(_) => ServerOpcode::new(SmsgSetFactionVisible::OPCODE),
            Self::SmsgSetFactionStanding(_) => ServerOpcode::new(SmsgSetFactionStanding::OPCODE),
            Self::SmsgLogXpGain(_) => ServerOpcode::new(SmsgLogXpGain::OPCODE),
            Self::SmsgLevelUpInfo(_) => ServerOpcode::new(SmsgLevelUpInfo::OPCODE),
            Self::SmsgExplorationExperience(_) => {
                ServerOpcode::new(SmsgExplorationExperience::OPCODE)
            }
            Self::SmsgSetForcedReactions(_) => ServerOpcode::new(SmsgSetForcedReactions::OPCODE),
            Self::SmsgSetFactionAtwar(_) => ServerOpcode::new(SmsgSetFactionAtwar::OPCODE),
            Self::SmsgToggleXpGain(_) => ServerOpcode::new(SmsgToggleXpGain::OPCODE),
            Self::SmsgTutorialFlags(_) => ServerOpcode::new(SmsgTutorialFlags::OPCODE),
            Self::SmsgGameTimeUpdate(_) => ServerOpcode::new(SmsgGameTimeUpdate::OPCODE),
            Self::SmsgGameTimeSet(_) => ServerOpcode::new(SmsgGameTimeSet::OPCODE),
            Self::SmsgGameSpeedSet(_) => ServerOpcode::new(SmsgGameSpeedSet::OPCODE),
            Self::SmsgServerTime(_) => ServerOpcode::new(SmsgServerTime::OPCODE),
            Self::SmsgTriggerCinematic(_) => ServerOpcode::new(SmsgTriggerCinematic::OPCODE),
            Self::SmsgChangePlayerDifficultyResult(_) => {
                ServerOpcode::new(SmsgChangePlayerDifficultyResult::OPCODE)
            }
            Self::SmsgPlayMusic(_) => ServerOpcode::new(SmsgPlayMusic::OPCODE),
            Self::SmsgInitWorldStates(_) => ServerOpcode::new(SmsgInitWorldStates::OPCODE),
            Self::SmsgUpdateWorldState(_) => ServerOpcode::new(SmsgUpdateWorldState::OPCODE),
            Self::SmsgPlaySound(_) => ServerOpcode::new(SmsgPlaySound::OPCODE),
            Self::SmsgWeather(_) => ServerOpcode::new(SmsgWeather::OPCODE),
            Self::SmsgPlayTimeWarning(_) => ServerOpcode::new(SmsgPlayTimeWarning::OPCODE),
            Self::SmsgSetDungeonDifficulty(_) => {
                ServerOpcode::new(SmsgSetDungeonDifficulty::OPCODE)
            }
            Self::SmsgForceDisplayUpdate(_) => ServerOpcode::new(SmsgForceDisplayUpdate::OPCODE),
            Self::SmsgOverrideLight(_) => ServerOpcode::new(SmsgOverrideLight::OPCODE),
            Self::SmsgSummonCancel(_) => ServerOpcode::new(SmsgSummonCancel::OPCODE),
            Self::SmsgCameraShake(_) => ServerOpcode::new(SmsgCameraShake::OPCODE),
            Self::SmsgDispelFailed(_) => ServerOpcode::new(SmsgDispelFailed::OPCODE),
            Self::SmsgContactList(_) => ServerOpcode::new(SmsgContactList::OPCODE),
            Self::SmsgSetPlayerDeclinedNamesResult(_) => {
                ServerOpcode::new(SmsgSetPlayerDeclinedNamesResult::OPCODE)
            }
            Self::SmsgWho(_) => ServerOpcode::new(SmsgWho::OPCODE),
            Self::SmsgWhois(_) => ServerOpcode::new(SmsgWhois::OPCODE),
            Self::SmsgFriendStatus(_) => ServerOpcode::new(SmsgFriendStatus::OPCODE),
            Self::SmsgPlayedTime(_) => ServerOpcode::new(SmsgPlayedTime::OPCODE),
            Self::SmsgRWhois(_) => ServerOpcode::new(SmsgRWhois::OPCODE),
            Self::SmsgStandStateUpdate(_) => ServerOpcode::new(SmsgStandStateUpdate::OPCODE),
            Self::SmsgInvalidatePlayer(_) => ServerOpcode::new(SmsgInvalidatePlayer::OPCODE),
            Self::SmsgTitleEarned(_) => ServerOpcode::new(SmsgTitleEarned::OPCODE),
            Self::SmsgCrossedInebriationThreshold(_) => {
                ServerOpcode::new(SmsgCrossedInebriationThreshold::OPCODE)
            }
            Self::SmsgFeatureSystemStatus(_) => ServerOpcode::new(SmsgFeatureSystemStatus::OPCODE),
            Self::SmsgMessageChat(_) => ServerOpcode::new(SmsgMessageChat::OPCODE),
            Self::SmsgEmote(_) => ServerOpcode::new(SmsgEmote::OPCODE),
            Self::SmsgTextEmote(_) => ServerOpcode::new(SmsgTextEmote::OPCODE),
            Self::SmsgNotification(_) => ServerOpcode::new(SmsgNotification::OPCODE),
            Self::SmsgChatWrongFaction(_) => ServerOpcode::new(SmsgChatWrongFaction::OPCODE),
            Self::SmsgServerMessage(_) => ServerOpcode::new(SmsgServerMessage::OPCODE),
            Self::SmsgChatNotInParty(_) => ServerOpcode::new(SmsgChatNotInParty::OPCODE),
            Self::SmsgChatPlayerNotFound(_) => ServerOpcode::new(SmsgChatPlayerNotFound::OPCODE),
            Self::SmsgChatRestricted(_) => ServerOpcode::new(SmsgChatRestricted::OPCODE),
            Self::SmsgExpectedSpamRecords(_) => ServerOpcode::new(SmsgExpectedSpamRecords::OPCODE),
            Self::SmsgDefenseMessage(_) => ServerOpcode::new(SmsgDefenseMessage::OPCODE),
            Self::SmsgMotd(_) => ServerOpcode::new(SmsgMotd::OPCODE),
            Self::SmsgGmMessageChat(_) => ServerOpcode::new(SmsgGmMessageChat::OPCODE),
            Self::SmsgUserlistAdd(_) => ServerOpcode::new(SmsgUserlistAdd::OPCODE),
            Self::SmsgUserlistRemove(_) => ServerOpcode::new(SmsgUserlistRemove::OPCODE),
            Self::SmsgUserlistUpdate(_) => ServerOpcode::new(SmsgUserlistUpdate::OPCODE),
            Self::SmsgLogoutResponse(_) => ServerOpcode::new(SmsgLogoutResponse::OPCODE),
            Self::SmsgLogoutComplete(_) => ServerOpcode::new(SmsgLogoutComplete::OPCODE),
            Self::SmsgLogoutCancelAck(_) => ServerOpcode::new(SmsgLogoutCancelAck::OPCODE),
            Self::SmsgTriggerMovie(_) => ServerOpcode::new(SmsgTriggerMovie::OPCODE),
            Self::SmsgPong(_) => ServerOpcode::new(SmsgPong::OPCODE),
            Self::SmsgTimeSyncRequest(_) => ServerOpcode::new(SmsgTimeSyncRequest::OPCODE),
            Self::SmsgLoginSettimespeed(_) => ServerOpcode::new(SmsgLoginSettimespeed::OPCODE),
            Self::SmsgWardenData(_) => ServerOpcode::new(SmsgWardenData::OPCODE),
            Self::SmsgGmTicketCreate(_) => ServerOpcode::new(SmsgGmTicketCreate::OPCODE),
            Self::SmsgGmTicketUpdateText(_) => ServerOpcode::new(SmsgGmTicketUpdateText::OPCODE),
            Self::SmsgGmTicketGetTicket(_) => ServerOpcode::new(SmsgGmTicketGetTicket::OPCODE),
            Self::SmsgGmTicketDeleteTicket(_) => {
                ServerOpcode::new(SmsgGmTicketDeleteTicket::OPCODE)
            }
            Self::SmsgGmTicketSystemStatus(_) => {
                ServerOpcode::new(SmsgGmTicketSystemStatus::OPCODE)
            }
            Self::SmsgGmTicketStatusUpdate(_) => {
                ServerOpcode::new(SmsgGmTicketStatusUpdate::OPCODE)
            }
            Self::SmsgComplainResult(_) => ServerOpcode::new(SmsgComplainResult::OPCODE),
            Self::SmsgGmResponseDbError(_) => ServerOpcode::new(SmsgGmResponseDbError::OPCODE),
            Self::SmsgGmResponseReceived(_) => ServerOpcode::new(SmsgGmResponseReceived::OPCODE),
            Self::SmsgGmResponseStatusUpdate(_) => {
                ServerOpcode::new(SmsgGmResponseStatusUpdate::OPCODE)
            }
            Self::SmsgReferAFriendExpired(_) => ServerOpcode::new(SmsgReferAFriendExpired::OPCODE),
            Self::SmsgProposeLevelGrant(_) => ServerOpcode::new(SmsgProposeLevelGrant::OPCODE),
            Self::SmsgReferAFriendFailure(_) => ServerOpcode::new(SmsgReferAFriendFailure::OPCODE),
            Self::SmsgMinigameSetup(_) => ServerOpcode::new(SmsgMinigameSetup::OPCODE),
            Self::SmsgMinigameState(_) => ServerOpcode::new(SmsgMinigameState::OPCODE),
            Self::SmsgNotifyDance(_) => ServerOpcode::new(SmsgNotifyDance::OPCODE),
            Self::SmsgPlayDance(_) => ServerOpcode::new(SmsgPlayDance::OPCODE),
            Self::SmsgStopDance(_) => ServerOpcode::new(SmsgStopDance::OPCODE),
            Self::SmsgDanceQueryResponse(_) => ServerOpcode::new(SmsgDanceQueryResponse::OPCODE),
            Self::SmsgInvalidateDance(_) => ServerOpcode::new(SmsgInvalidateDance::OPCODE),
            Self::SmsgLearnedDanceMoves(_) => ServerOpcode::new(SmsgLearnedDanceMoves::OPCODE),
            Self::SmsgRedirectClient(_) => ServerOpcode::new(SmsgRedirectClient::OPCODE),
            Self::SmsgSuspendComms(_) => ServerOpcode::new(SmsgSuspendComms::OPCODE),
            Self::SmsgForceSendQueuedPackets(_) => {
                ServerOpcode::new(SmsgForceSendQueuedPackets::OPCODE)
            }
            Self::SmsgNewWorld(_) => ServerOpcode::new(SmsgNewWorld::OPCODE),
            Self::SmsgTransferAborted(_) => ServerOpcode::new(SmsgTransferAborted::OPCODE),
            Self::SmsgMoveTeleport(_) => ServerOpcode::new(SmsgMoveTeleport::OPCODE),
            Self::SmsgMoveTeleportAck(_) => ServerOpcode::new(SmsgMoveTeleportAck::OPCODE),
            Self::SmsgBindpointupdate(_) => ServerOpcode::new(SmsgBindpointupdate::OPCODE),
            Self::SmsgBindzonereply(_) => ServerOpcode::new(SmsgBindzonereply::OPCODE),
            Self::SmsgPlayerbound(_) => ServerOpcode::new(SmsgPlayerbound::OPCODE),
            Self::SmsgLfgTeleportDenied(_) => ServerOpcode::new(SmsgLfgTeleportDenied::OPCODE),
            Self::SmsgBinderConfirm(_) => ServerOpcode::new(SmsgBinderConfirm::OPCODE),
            Self::SmsgTransferPending(_) => ServerOpcode::new(SmsgTransferPending::OPCODE),
            Self::SmsgMoveStartForward(_) => ServerOpcode::new(MsgMoveStartForward::SERVER_OPCODE),
            Self::SmsgMoveStop(_) => ServerOpcode::new(MsgMoveStop::SERVER_OPCODE),
            Self::SmsgMoveStartStrafeLeft(_) => {
                ServerOpcode::new(MsgMoveStartStrafeLeft::SERVER_OPCODE)
            }
            Self::SmsgMoveStartStrafeRight(_) => {
                ServerOpcode::new(MsgMoveStartStrafeRight::SERVER_OPCODE)
            }
            Self::SmsgMoveStopStrafe(_) => ServerOpcode::new(MsgMoveStopStrafe::SERVER_OPCODE),
            Self::SmsgMoveJump(_) => ServerOpcode::new(MsgMoveJump::SERVER_OPCODE),
            Self::SmsgMoveStartTurnLeft(_) => {
                ServerOpcode::new(MsgMoveStartTurnLeft::SERVER_OPCODE)
            }
            Self::SmsgMoveStartTurnRight(_) => {
                ServerOpcode::new(MsgMoveStartTurnRight::SERVER_OPCODE)
            }
            Self::SmsgMoveStopTurn(_) => ServerOpcode::new(MsgMoveStopTurn::SERVER_OPCODE),
            Self::SmsgMoveStartPitchUp(_) => ServerOpcode::new(MsgMoveStartPitchUp::SERVER_OPCODE),
            Self::SmsgMoveStartPitchDown(_) => {
                ServerOpcode::new(MsgMoveStartPitchDown::SERVER_OPCODE)
            }
            Self::SmsgMoveStopPitch(_) => ServerOpcode::new(MsgMoveStopPitch::SERVER_OPCODE),
            Self::SmsgMoveSetRunMode(_) => ServerOpcode::new(MsgMoveSetRunMode::SERVER_OPCODE),
            Self::SmsgMoveSetWalkMode(_) => ServerOpcode::new(MsgMoveSetWalkMode::SERVER_OPCODE),
            Self::SmsgMoveFallLand(_) => ServerOpcode::new(MsgMoveFallLand::SERVER_OPCODE),
            Self::SmsgMoveStartSwim(_) => ServerOpcode::new(MsgMoveStartSwim::SERVER_OPCODE),
            Self::SmsgMoveStopSwim(_) => ServerOpcode::new(MsgMoveStopSwim::SERVER_OPCODE),
            Self::SmsgMoveSetFacing(_) => ServerOpcode::new(MsgMoveSetFacing::SERVER_OPCODE),
            Self::SmsgMoveSetPitch(_) => ServerOpcode::new(MsgMoveSetPitch::SERVER_OPCODE),
            Self::SmsgMoveHeartbeat(_) => ServerOpcode::new(MsgMoveHeartbeat::SERVER_OPCODE),
            Self::SmsgMoveStartAscend(_) => ServerOpcode::new(MsgMoveStartAscend::SERVER_OPCODE),
            Self::SmsgMoveStopAscend(_) => ServerOpcode::new(MsgMoveStopAscend::SERVER_OPCODE),
            Self::SmsgMoveStartDescend(_) => ServerOpcode::new(MsgMoveStartDescend::SERVER_OPCODE),
            Self::SmsgMoveUpdateCanTransitionBetweenSwimAndFly(_) => {
                ServerOpcode::new(SmsgMoveUpdateCanTransitionBetweenSwimAndFly::OPCODE)
            }
            Self::SmsgRaidReadyCheckConfirm(_) => {
                ServerOpcode::new(SmsgRaidReadyCheckConfirm::OPCODE)
            }
            Self::SmsgGroupDestroyed(_) => ServerOpcode::new(SmsgGroupDestroyed::OPCODE),
            Self::SmsgGroupUninvite(_) => ServerOpcode::new(SmsgGroupUninvite::OPCODE),
            Self::SmsgRaidReadyCheckFinished(_) => {
                ServerOpcode::new(SmsgRaidReadyCheckFinished::OPCODE)
            }
            Self::SmsgRaidReadyCheckError(_) => ServerOpcode::new(SmsgRaidReadyCheckError::OPCODE),
            Self::SmsgGroupActionThrottled(_) => {
                ServerOpcode::new(SmsgGroupActionThrottled::OPCODE)
            }
            Self::SmsgResetFailedNotify(_) => ServerOpcode::new(SmsgResetFailedNotify::OPCODE),
            Self::SmsgRaidGroupOnly(_) => ServerOpcode::new(SmsgRaidGroupOnly::OPCODE),
            Self::SmsgInstanceSaveCreated(_) => ServerOpcode::new(SmsgInstanceSaveCreated::OPCODE),
            Self::SmsgInstanceReset(_) => ServerOpcode::new(SmsgInstanceReset::OPCODE),
            Self::SmsgInstanceResetFailed(_) => ServerOpcode::new(SmsgInstanceResetFailed::OPCODE),
            Self::SmsgUpdateLastInstance(_) => ServerOpcode::new(SmsgUpdateLastInstance::OPCODE),
            Self::SmsgUpdateInstanceOwnership(_) => {
                ServerOpcode::new(SmsgUpdateInstanceOwnership::OPCODE)
            }
            Self::SmsgInstanceDifficulty(_) => ServerOpcode::new(SmsgInstanceDifficulty::OPCODE),
            Self::SmsgSetPhaseShift(_) => ServerOpcode::new(SmsgSetPhaseShift::OPCODE),
            Self::SmsgNotifyPartySquelch(_) => ServerOpcode::new(SmsgNotifyPartySquelch::OPCODE),
            Self::SmsgEchoPartySquelch(_) => ServerOpcode::new(SmsgEchoPartySquelch::OPCODE),
            Self::SmsgGroupCancel(_) => ServerOpcode::new(SmsgGroupCancel::OPCODE),
            Self::SmsgGroupDecline(_) => ServerOpcode::new(SmsgGroupDecline::OPCODE),
            Self::SmsgGroupSetLeader(_) => ServerOpcode::new(SmsgGroupSetLeader::OPCODE),
            Self::SmsgMinimapPing(_) => ServerOpcode::new(SmsgMinimapPing::OPCODE),
            Self::SmsgRealGroupUpdate(_) => ServerOpcode::new(SmsgRealGroupUpdate::OPCODE),
            Self::SmsgRaidReadyCheck(_) => ServerOpcode::new(SmsgRaidReadyCheck::OPCODE),
            Self::SmsgSetRaidDifficulty(_) => ServerOpcode::new(SmsgSetRaidDifficulty::OPCODE),
            Self::SmsgPartyCommandResult(_) => ServerOpcode::new(SmsgPartyCommandResult::OPCODE),
            Self::SmsgGroupJoinedBattleground(_) => {
                ServerOpcode::new(SmsgGroupJoinedBattleground::OPCODE)
            }
            Self::SmsgRaidInstanceInfo(_) => ServerOpcode::new(SmsgRaidInstanceInfo::OPCODE),
            Self::SmsgRaidInstanceMessage(_) => ServerOpcode::new(SmsgRaidInstanceMessage::OPCODE),
            Self::SmsgGroupInvite(_) => ServerOpcode::new(SmsgGroupInvite::OPCODE),
            Self::SmsgGroupList(_) => ServerOpcode::new(SmsgGroupList::OPCODE),
            Self::SmsgPartyMemberStats(_) => ServerOpcode::new(SmsgPartyMemberStats::OPCODE),
            Self::SmsgPartyMemberStatsFull(_) => {
                ServerOpcode::new(SmsgPartyMemberStatsFull::OPCODE)
            }
            Self::SmsgUpdateInstanceEncounterUnit(_) => {
                ServerOpcode::new(SmsgUpdateInstanceEncounterUnit::OPCODE)
            }
            Self::SmsgSendMailResult(_) => ServerOpcode::new(SmsgSendMailResult::OPCODE),
            Self::SmsgMailListResult(_) => ServerOpcode::new(SmsgMailListResult::OPCODE),
            Self::SmsgQueryNextMailTime(_) => ServerOpcode::new(SmsgQueryNextMailTime::OPCODE),
            Self::SmsgReceivedMail(_) => ServerOpcode::new(SmsgReceivedMail::OPCODE),
            Self::SmsgShowMailbox(_) => ServerOpcode::new(SmsgShowMailbox::OPCODE),
            Self::SmsgCharCreate(_) => ServerOpcode::new(SmsgCharCreate::OPCODE),
            Self::SmsgCharEnum(_) => ServerOpcode::new(SmsgCharEnum::OPCODE),
            Self::SmsgCharDelete(_) => ServerOpcode::new(SmsgCharDelete::OPCODE),
            Self::SmsgCharacterLoginFailed(_) => {
                ServerOpcode::new(SmsgCharacterLoginFailed::OPCODE)
            }
            Self::SmsgLoginVerifyWorld(_) => ServerOpcode::new(SmsgLoginVerifyWorld::OPCODE),
            Self::SmsgInvalidPromotionCode(_) => {
                ServerOpcode::new(SmsgInvalidPromotionCode::OPCODE)
            }
            Self::SmsgEnableBarberShop(_) => ServerOpcode::new(SmsgEnableBarberShop::OPCODE),
            Self::SmsgBarberShopResult(_) => ServerOpcode::new(SmsgBarberShopResult::OPCODE),
            Self::SmsgRealmSplit(_) => ServerOpcode::new(SmsgRealmSplit::OPCODE),
            Self::SmsgCharRename(_) => ServerOpcode::new(SmsgCharRename::OPCODE),
            Self::SmsgCharCustomize(_) => ServerOpcode::new(SmsgCharCustomize::OPCODE),
            Self::SmsgCharFactionChange(_) => ServerOpcode::new(SmsgCharFactionChange::OPCODE),
            Self::SmsgInstanceLockWarningQuery(_) => {
                ServerOpcode::new(SmsgInstanceLockWarningQuery::OPCODE)
            }
            Self::SmsgQueryTimeResponse(_) => ServerOpcode::new(SmsgQueryTimeResponse::OPCODE),
            Self::SmsgCorpseQuery(_) => ServerOpcode::new(SmsgCorpseQuery::OPCODE),
            Self::SmsgCorpseMapPositionQueryResponse(_) => {
                ServerOpcode::new(SmsgCorpseMapPositionQueryResponse::OPCODE)
            }
            Self::SmsgWorldStateUiTimerUpdate(_) => {
                ServerOpcode::new(SmsgWorldStateUiTimerUpdate::OPCODE)
            }
            Self::SmsgPageTextQueryResponse(_) => {
                ServerOpcode::new(SmsgPageTextQueryResponse::OPCODE)
            }
            Self::SmsgNameQueryResponse(_) => ServerOpcode::new(SmsgNameQueryResponse::OPCODE),
            Self::SmsgItemNameQueryResponse(_) => {
                ServerOpcode::new(SmsgItemNameQueryResponse::OPCODE)
            }
            Self::SmsgItemTextQueryResponse(_) => {
                ServerOpcode::new(SmsgItemTextQueryResponse::OPCODE)
            }
            Self::SmsgGameobjectQueryResponse(_) => {
                ServerOpcode::new(SmsgGameobjectQueryResponse::OPCODE)
            }
            Self::SmsgCreatureQueryResponse(_) => {
                ServerOpcode::new(SmsgCreatureQueryResponse::OPCODE)
            }
            Self::SmsgItemQuerySingleResponse(_) => {
                ServerOpcode::new(SmsgItemQuerySingleResponse::OPCODE)
            }
            Self::SmsgInspectResultsUpdate(_) => {
                ServerOpcode::new(SmsgInspectResultsUpdate::OPCODE)
            }
            Self::SmsgItemQueryMultipleResponse(_) => {
                ServerOpcode::new(SmsgItemQueryMultipleResponse::OPCODE)
            }
            Self::SmsgUpdateObject(_) => ServerOpcode::new(SmsgUpdateObject::OPCODE),
            Self::SmsgDestroyObject(_) => ServerOpcode::new(SmsgDestroyObject::OPCODE),
            Self::SmsgCompressedUpdateObject(_) => ServerOpcode::new(0x01F6),
            Self::SmsgMultipleMoves(_) => ServerOpcode::new(0x051E),
            Self::SmsgCompressedMoves(_) => ServerOpcode::new(0x02FB),
            Self::SmsgCorpseReclaimDelay(_) => ServerOpcode::new(SmsgCorpseReclaimDelay::OPCODE),
            Self::SmsgForcedDeathUpdate(_) => ServerOpcode::new(SmsgForcedDeathUpdate::OPCODE),
            Self::SmsgPreResurrect(_) => ServerOpcode::new(SmsgPreResurrect::OPCODE),
            Self::SmsgDeathReleaseLoc(_) => ServerOpcode::new(SmsgDeathReleaseLoc::OPCODE),
            Self::SmsgResurrectFailed(_) => ServerOpcode::new(SmsgResurrectFailed::OPCODE),
            Self::SmsgResurrectRequest(_) => ServerOpcode::new(SmsgResurrectRequest::OPCODE),
            Self::SmsgSpiritHealerConfirm(_) => ServerOpcode::new(SmsgSpiritHealerConfirm::OPCODE),
            Self::SmsgPlayerBindError(_) => ServerOpcode::new(SmsgPlayerBindError::OPCODE),
            Self::SmsgCorpseNotInInstance(_) => ServerOpcode::new(SmsgCorpseNotInInstance::OPCODE),
            Self::SmsgSpellStart(_) => ServerOpcode::new(SmsgSpellStart::OPCODE),
            Self::SmsgSpellGo(_) => ServerOpcode::new(SmsgSpellGo::OPCODE),
            Self::SmsgSpellFailure(_) => ServerOpcode::new(SmsgSpellFailure::OPCODE),
            Self::SmsgChannelStart(_) => ServerOpcode::new(SmsgChannelStart::OPCODE),
            Self::SmsgChannelUpdate(_) => ServerOpcode::new(SmsgChannelUpdate::OPCODE),
            Self::SmsgResumeCastBar(_) => ServerOpcode::new(SmsgResumeCastBar::OPCODE),
            Self::SmsgSpellDelayed(_) => ServerOpcode::new(SmsgSpellDelayed::OPCODE),
            Self::SmsgSpellFailedOther(_) => ServerOpcode::new(SmsgSpellFailedOther::OPCODE),
            Self::SmsgSpellUpdateChainTargets(_) => {
                ServerOpcode::new(SmsgSpellUpdateChainTargets::OPCODE)
            }
            Self::SmsgNotifyDestLocSpellCast(_) => {
                ServerOpcode::new(SmsgNotifyDestLocSpellCast::OPCODE)
            }
            Self::SmsgSetProjectilePosition(_) => {
                ServerOpcode::new(SmsgSetProjectilePosition::OPCODE)
            }
            Self::SmsgCooldownEvent(_) => ServerOpcode::new(SmsgCooldownEvent::OPCODE),
            Self::SmsgBreakTarget(_) => ServerOpcode::new(SmsgBreakTarget::OPCODE),
            Self::SmsgFishNotHooked(_) => ServerOpcode::new(SmsgFishNotHooked::OPCODE),
            Self::SmsgFishEscaped(_) => ServerOpcode::new(SmsgFishEscaped::OPCODE),
            Self::SmsgPauseMirrorTimer(_) => ServerOpcode::new(SmsgPauseMirrorTimer::OPCODE),
            Self::SmsgStopMirrorTimer(_) => ServerOpcode::new(SmsgStopMirrorTimer::OPCODE),
            Self::SmsgClearFarSightImmediate(_) => {
                ServerOpcode::new(SmsgClearFarSightImmediate::OPCODE)
            }
            Self::SmsgPlaySpellVisual(_) => ServerOpcode::new(SmsgPlaySpellVisual::OPCODE),
            Self::SmsgPlaySpellImpact(_) => ServerOpcode::new(SmsgPlaySpellImpact::OPCODE),
            Self::SmsgSetFlatSpellModifier(_) => {
                ServerOpcode::new(SmsgSetFlatSpellModifier::OPCODE)
            }
            Self::SmsgSetPctSpellModifier(_) => ServerOpcode::new(SmsgSetPctSpellModifier::OPCODE),
            Self::SmsgSpellBreakLog(_) => ServerOpcode::new(SmsgSpellBreakLog::OPCODE),
            Self::SmsgStartMirrorTimer(_) => ServerOpcode::new(SmsgStartMirrorTimer::OPCODE),
            Self::SmsgClearCooldown(_) => ServerOpcode::new(SmsgClearCooldown::OPCODE),
            Self::SmsgCancelAutoRepeat(_) => ServerOpcode::new(SmsgCancelAutoRepeat::OPCODE),
            Self::SmsgSummonRequest(_) => ServerOpcode::new(SmsgSummonRequest::OPCODE),
            Self::SmsgFeignDeathResisted(_) => ServerOpcode::new(SmsgFeignDeathResisted::OPCODE),
            Self::SmsgPlayerSkinned(_) => ServerOpcode::new(SmsgPlayerSkinned::OPCODE),
            Self::SmsgUpdateComboPoints(_) => ServerOpcode::new(SmsgUpdateComboPoints::OPCODE),
            Self::SmsgClearTarget(_) => ServerOpcode::new(SmsgClearTarget::OPCODE),
            Self::SmsgMirrorimageData(_) => ServerOpcode::new(SmsgMirrorimageData::OPCODE),
            Self::SmsgTotemCreated(_) => ServerOpcode::new(SmsgTotemCreated::OPCODE),
            Self::SmsgHealthUpdate(_) => ServerOpcode::new(SmsgHealthUpdate::OPCODE),
            Self::SmsgPowerUpdate(_) => ServerOpcode::new(SmsgPowerUpdate::OPCODE),
            Self::SmsgConvertRune(_) => ServerOpcode::new(SmsgConvertRune::OPCODE),
            Self::SmsgResyncRunes(_) => ServerOpcode::new(SmsgResyncRunes::OPCODE),
            Self::SmsgAddRunePower(_) => ServerOpcode::new(SmsgAddRunePower::OPCODE),
            Self::SmsgModifyCooldown(_) => ServerOpcode::new(SmsgModifyCooldown::OPCODE),
            Self::SmsgAuraUpdate(_) => ServerOpcode::new(SmsgAuraUpdate::OPCODE),
            Self::SmsgSpellHealLog(_) => ServerOpcode::new(SmsgSpellHealLog::OPCODE),
            Self::SmsgSpellEnergizeLog(_) => ServerOpcode::new(SmsgSpellEnergizeLog::OPCODE),
            Self::SmsgEnchantmentLog(_) => ServerOpcode::new(SmsgEnchantmentLog::OPCODE),
            Self::SmsgPartyKillLog(_) => ServerOpcode::new(SmsgPartyKillLog::OPCODE),
            Self::SmsgSpellDamageShield(_) => ServerOpcode::new(SmsgSpellDamageShield::OPCODE),
            Self::SmsgSpellInstakillLog(_) => ServerOpcode::new(SmsgSpellInstakillLog::OPCODE),
            Self::SmsgSpellOrDamageImmune(_) => ServerOpcode::new(SmsgSpellOrDamageImmune::OPCODE),
            Self::SmsgCombatEventFailed(_) => ServerOpcode::new(SmsgCombatEventFailed::OPCODE),
            Self::SmsgSpellDispelLog(_) => ServerOpcode::new(SmsgSpellDispelLog::OPCODE),
            Self::SmsgSpellStealLog(_) => ServerOpcode::new(SmsgSpellStealLog::OPCODE),
            Self::SmsgHighestThreatUpdate(_) => ServerOpcode::new(SmsgHighestThreatUpdate::OPCODE),
            Self::SmsgThreatUpdate(_) => ServerOpcode::new(SmsgThreatUpdate::OPCODE),
            Self::SmsgThreatRemove(_) => ServerOpcode::new(SmsgThreatRemove::OPCODE),
            Self::SmsgThreatClear(_) => ServerOpcode::new(SmsgThreatClear::OPCODE),
            Self::SmsgSpellLogMiss(_) => ServerOpcode::new(SmsgSpellLogMiss::OPCODE),
            Self::SmsgSpellLogExecute(_) => ServerOpcode::new(SmsgSpellLogExecute::OPCODE),
            Self::SmsgPeriodicAuraLog(_) => ServerOpcode::new(SmsgPeriodicAuraLog::OPCODE),
            Self::SmsgSpellNonMeleeDamageLog(_) => {
                ServerOpcode::new(SmsgSpellNonMeleeDamageLog::OPCODE)
            }
            Self::SmsgDamageCalcLog(_) => ServerOpcode::new(SmsgDamageCalcLog::OPCODE),
            Self::SmsgCombatLogMultiple(_) => ServerOpcode::new(SmsgCombatLogMultiple::OPCODE),
            Self::SmsgReadItemOk(_) => ServerOpcode::new(SmsgReadItemOk::OPCODE),
            Self::SmsgReadItemFailed(_) => ServerOpcode::new(SmsgReadItemFailed::OPCODE),
            Self::SmsgItemCooldown(_) => ServerOpcode::new(SmsgItemCooldown::OPCODE),
            Self::SmsgInventoryChangeFailure(_) => {
                ServerOpcode::new(SmsgInventoryChangeFailure::OPCODE)
            }
            Self::SmsgOpenContainer(_) => ServerOpcode::new(SmsgOpenContainer::OPCODE),
            Self::SmsgEquipmentSetSaved(_) => ServerOpcode::new(SmsgEquipmentSetSaved::OPCODE),
            Self::SmsgItemPushResult(_) => ServerOpcode::new(SmsgItemPushResult::OPCODE),
            Self::SmsgBuyFailed(_) => ServerOpcode::new(SmsgBuyFailed::OPCODE),
            Self::SmsgItemTimeUpdate(_) => ServerOpcode::new(SmsgItemTimeUpdate::OPCODE),
            Self::SmsgItemEnchantTimeUpdate(_) => {
                ServerOpcode::new(SmsgItemEnchantTimeUpdate::OPCODE)
            }
            Self::SmsgItemRefundInfoResponse(_) => {
                ServerOpcode::new(SmsgItemRefundInfoResponse::OPCODE)
            }
            Self::SmsgItemRefundResult(_) => ServerOpcode::new(SmsgItemRefundResult::OPCODE),
            Self::SmsgEquipmentSetList(_) => ServerOpcode::new(SmsgEquipmentSetList::OPCODE),
            Self::SmsgEquipmentSetUseResult(_) => {
                ServerOpcode::new(SmsgEquipmentSetUseResult::OPCODE)
            }
            Self::SmsgSocketGemsResult(_) => ServerOpcode::new(SmsgSocketGemsResult::OPCODE),
            Self::SmsgListInventory(_) => ServerOpcode::new(SmsgListInventory::OPCODE),
            Self::SmsgSellItem(_) => ServerOpcode::new(SmsgSellItem::OPCODE),
            Self::SmsgBuyItem(_) => ServerOpcode::new(SmsgBuyItem::OPCODE),
            Self::SmsgTrainerList(_) => ServerOpcode::new(SmsgTrainerList::OPCODE),
            Self::SmsgTrainerBuySucceeded(_) => ServerOpcode::new(SmsgTrainerBuySucceeded::OPCODE),
            Self::SmsgTrainerBuyFailed(_) => ServerOpcode::new(SmsgTrainerBuyFailed::OPCODE),
            Self::SmsgShowBank(_) => ServerOpcode::new(SmsgShowBank::OPCODE),
            Self::SmsgBuyBankSlotResult(_) => ServerOpcode::new(SmsgBuyBankSlotResult::OPCODE),
            Self::SmsgAuctionHello(_) => ServerOpcode::new(SmsgAuctionHello::OPCODE),
            Self::SmsgAuctionCommandResult(_) => {
                ServerOpcode::new(SmsgAuctionCommandResult::OPCODE)
            }
            Self::SmsgAuctionListResult(_) => ServerOpcode::new(SmsgAuctionListResult::OPCODE),
            Self::SmsgAuctionOwnerListResult(_) => {
                ServerOpcode::new(SmsgAuctionOwnerListResult::OPCODE)
            }
            Self::SmsgAuctionBidderNotification(_) => {
                ServerOpcode::new(SmsgAuctionBidderNotification::OPCODE)
            }
            Self::SmsgAuctionOwnerNotification(_) => {
                ServerOpcode::new(SmsgAuctionOwnerNotification::OPCODE)
            }
            Self::SmsgAuctionBidderListResult(_) => {
                ServerOpcode::new(SmsgAuctionBidderListResult::OPCODE)
            }
            Self::SmsgAuctionRemovedNotification(_) => {
                ServerOpcode::new(SmsgAuctionRemovedNotification::OPCODE)
            }
            Self::SmsgAuctionListPendingSales(_) => {
                ServerOpcode::new(SmsgAuctionListPendingSales::OPCODE)
            }
            Self::SmsgQuestgiverStatus(_) => ServerOpcode::new(SmsgQuestgiverStatus::OPCODE),
            Self::SmsgQuestgiverQuestInvalid(_) => {
                ServerOpcode::new(SmsgQuestgiverQuestInvalid::OPCODE)
            }
            Self::SmsgQuestgiverQuestComplete(_) => {
                ServerOpcode::new(SmsgQuestgiverQuestComplete::OPCODE)
            }
            Self::SmsgQuestgiverQuestFailed(_) => {
                ServerOpcode::new(SmsgQuestgiverQuestFailed::OPCODE)
            }
            Self::SmsgQuestLogFull(_) => ServerOpcode::new(SmsgQuestLogFull::OPCODE),
            Self::SmsgQuestUpdateFailed(_) => ServerOpcode::new(SmsgQuestUpdateFailed::OPCODE),
            Self::SmsgQuestUpdateFailedTimer(_) => {
                ServerOpcode::new(SmsgQuestUpdateFailedTimer::OPCODE)
            }
            Self::SmsgQuestUpdateComplete(_) => ServerOpcode::new(SmsgQuestUpdateComplete::OPCODE),
            Self::SmsgQuestUpdateAddKill(_) => ServerOpcode::new(SmsgQuestUpdateAddKill::OPCODE),
            Self::SmsgQuestUpdateAddPvpKill(_) => {
                ServerOpcode::new(SmsgQuestUpdateAddPvpKill::OPCODE)
            }
            Self::SmsgQuestPushResult(_) => ServerOpcode::new(SmsgQuestPushResult::OPCODE),
            Self::SmsgQuestForceRemove(_) => ServerOpcode::new(SmsgQuestForceRemove::OPCODE),
            Self::SmsgQuestgiverStatusMultiple(_) => {
                ServerOpcode::new(SmsgQuestgiverStatusMultiple::OPCODE)
            }
            Self::SmsgQuestConfirmAccept(_) => ServerOpcode::new(SmsgQuestConfirmAccept::OPCODE),
            Self::SmsgQueryQuestsCompletedResponse(_) => {
                ServerOpcode::new(SmsgQueryQuestsCompletedResponse::OPCODE)
            }
            Self::SmsgQuestPoiQueryResponse(_) => {
                ServerOpcode::new(SmsgQuestPoiQueryResponse::OPCODE)
            }
            Self::SmsgGossipMessage(_) => ServerOpcode::new(SmsgGossipMessage::OPCODE),
            Self::SmsgGossipComplete(_) => ServerOpcode::new(SmsgGossipComplete::OPCODE),
            Self::SmsgNpcTextUpdate(_) => ServerOpcode::new(SmsgNpcTextUpdate::OPCODE),
            Self::SmsgGossipPoi(_) => ServerOpcode::new(SmsgGossipPoi::OPCODE),
            Self::SmsgQuestQueryResponse(_) => ServerOpcode::new(SmsgQuestQueryResponse::OPCODE),
            Self::SmsgQuestgiverQuestList(_) => ServerOpcode::new(SmsgQuestgiverQuestList::OPCODE),
            Self::SmsgQuestgiverQuestDetails(_) => {
                ServerOpcode::new(SmsgQuestgiverQuestDetails::OPCODE)
            }
            Self::SmsgQuestgiverRequestItems(_) => {
                ServerOpcode::new(SmsgQuestgiverRequestItems::OPCODE)
            }
            Self::SmsgQuestgiverOfferReward(_) => {
                ServerOpcode::new(SmsgQuestgiverOfferReward::OPCODE)
            }
            Self::SmsgLootResponse(_) => ServerOpcode::new(SmsgLootResponse::OPCODE),
            Self::SmsgLootReleaseResponse(_) => ServerOpcode::new(SmsgLootReleaseResponse::OPCODE),
            Self::SmsgLootRemoved(_) => ServerOpcode::new(SmsgLootRemoved::OPCODE),
            Self::SmsgLootMoneyNotify(_) => ServerOpcode::new(SmsgLootMoneyNotify::OPCODE),
            Self::SmsgLootItemNotify(_) => ServerOpcode::new(SmsgLootItemNotify::OPCODE),
            Self::SmsgLootClearMoney(_) => ServerOpcode::new(SmsgLootClearMoney::OPCODE),
            Self::RandomRollServer(_) => ServerOpcode::new(MsgRandomRollServer::OPCODE),
            Self::SmsgLootAllPassed(_) => ServerOpcode::new(SmsgLootAllPassed::OPCODE),
            Self::SmsgLootRollWon(_) => ServerOpcode::new(SmsgLootRollWon::OPCODE),
            Self::SmsgLootStartRoll(_) => ServerOpcode::new(SmsgLootStartRoll::OPCODE),
            Self::SmsgLootRoll(_) => ServerOpcode::new(SmsgLootRoll::OPCODE),
            Self::SmsgLootMasterList(_) => ServerOpcode::new(SmsgLootMasterList::OPCODE),
            Self::SmsgLootList(_) => ServerOpcode::new(SmsgLootList::OPCODE),
            Self::SmsgLootSlotChanged(_) => ServerOpcode::new(SmsgLootSlotChanged::OPCODE),
            Self::SmsgInitialSpells(_) => ServerOpcode::new(SmsgInitialSpells::OPCODE),
            Self::SmsgSetProficiency(_) => ServerOpcode::new(SmsgSetProficiency::OPCODE),
            Self::SmsgLearnedSpell(_) => ServerOpcode::new(SmsgLearnedSpell::OPCODE),
            Self::SmsgSupercededSpell(_) => ServerOpcode::new(SmsgSupercededSpell::OPCODE),
            Self::SmsgRemovedSpell(_) => ServerOpcode::new(SmsgRemovedSpell::OPCODE),
            Self::SmsgTalentWipeConfirm(_) => {
                ServerOpcode::new(SmsgTalentWipeConfirmServer::OPCODE)
            }
            Self::SmsgInspectTalent(_) => ServerOpcode::new(SmsgInspectTalent::OPCODE),
            Self::SmsgSendUnlearnSpells(_) => ServerOpcode::new(SmsgSendUnlearnSpells::OPCODE),
            Self::SmsgTalentsInfo(_) => ServerOpcode::new(SmsgTalentsInfo::OPCODE),
            Self::SmsgLfgPlayerReward(_) => ServerOpcode::new(SmsgLfgPlayerReward::OPCODE),
            Self::SmsgLfgOfferContinue(_) => ServerOpcode::new(SmsgLfgOfferContinue::OPCODE),
            Self::SmsgLfgRoleChosen(_) => ServerOpcode::new(SmsgLfgRoleChosen::OPCODE),
            Self::SmsgUpdateLfgList(_) => ServerOpcode::new(SmsgUpdateLfgList::OPCODE),
            Self::SmsgLfgProposalUpdate(_) => ServerOpcode::new(SmsgLfgProposalUpdate::OPCODE),
            Self::SmsgLfgRoleCheckUpdate(_) => ServerOpcode::new(SmsgLfgRoleCheckUpdate::OPCODE),
            Self::SmsgLfgJoinResult(_) => ServerOpcode::new(SmsgLfgJoinResult::OPCODE),
            Self::SmsgLfgQueueStatus(_) => ServerOpcode::new(SmsgLfgQueueStatus::OPCODE),
            Self::SmsgLfgUpdatePlayer(_) => ServerOpcode::new(SmsgLfgUpdatePlayer::OPCODE),
            Self::SmsgLfgUpdateParty(_) => ServerOpcode::new(SmsgLfgUpdateParty::OPCODE),
            Self::SmsgLfgUpdateSearch(_) => ServerOpcode::new(SmsgLfgUpdateSearch::OPCODE),
            Self::SmsgLfgBootProposalUpdate(_) => {
                ServerOpcode::new(SmsgLfgBootProposalUpdate::OPCODE)
            }
            Self::SmsgLfgPlayerInfo(_) => ServerOpcode::new(SmsgLfgPlayerInfo::OPCODE),
            Self::SmsgLfgPartyInfo(_) => ServerOpcode::new(SmsgLfgPartyInfo::OPCODE),
            Self::SmsgLfgDisabled(_) => ServerOpcode::new(SmsgLfgDisabled::OPCODE),
            Self::SmsgOpenLfgDungeonFinder(_) => {
                ServerOpcode::new(SmsgOpenLfgDungeonFinder::OPCODE)
            }
        }
    }

    /// Decodes one typed child from the shared compound-message cursor.
    #[expect(
        clippy::too_many_lines,
        reason = "one static opcode match keeps canonical payload routing explicit and auditable"
    )]
    pub(crate) fn decode_from_reader(
        opcode: ServerOpcode,
        reader: &mut Reader<'_>,
    ) -> Result<Self, ServerPayloadError> {
        let info = resolve_server_opcode(opcode)?;
        if let Some(payload) = decode_presentation_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_gameobject_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_calendar_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_object_update_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_movement_control_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_monster_movement_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_taxi_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_vehicle_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_combat_control_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        match opcode.value() {
            SmsgCheckForBots::OPCODE => Ok(Self::SmsgCheckForBots(
                SmsgCheckForBots::decode_from_reader(reader)?,
            )),
            SmsgCooldownCheat::OPCODE => Ok(Self::SmsgCooldownCheat(
                SmsgCooldownCheat::decode_from_reader(reader)?,
            )),
            SmsgTestDropRateResult::OPCODE => Ok(Self::SmsgTestDropRateResult(
                SmsgTestDropRateResult::decode_from_reader(reader)?,
            )),
            0x039B => Ok(Self::SmsgCheatDumpItemsDebugOnlyResponse(
                SmsgItemQuerySingleResponse::decode_from_reader(reader)?,
            )),
            SmsgForceActionShow::OPCODE => Ok(Self::SmsgForceActionShow(
                SmsgForceActionShow::decode_from_reader(reader)?,
            )),
            SmsgGodmode::OPCODE => Ok(Self::SmsgGodmode(SmsgGodmode::decode_from_reader(reader)?)),
            SmsgGmTicketCreate::OPCODE => Ok(Self::SmsgGmTicketCreate(
                SmsgGmTicketCreate::decode_from_reader(reader)?,
            )),
            SmsgGmTicketUpdateText::OPCODE => Ok(Self::SmsgGmTicketUpdateText(
                SmsgGmTicketUpdateText::decode_from_reader(reader)?,
            )),
            SmsgGmTicketGetTicket::OPCODE => Ok(Self::SmsgGmTicketGetTicket(
                SmsgGmTicketGetTicket::decode_from_reader(reader)?,
            )),
            SmsgGmTicketDeleteTicket::OPCODE => Ok(Self::SmsgGmTicketDeleteTicket(
                SmsgGmTicketDeleteTicket::decode_from_reader(reader)?,
            )),
            SmsgGmTicketSystemStatus::OPCODE => Ok(Self::SmsgGmTicketSystemStatus(
                SmsgGmTicketSystemStatus::decode_from_reader(reader)?,
            )),
            SmsgGmTicketStatusUpdate::OPCODE => Ok(Self::SmsgGmTicketStatusUpdate(
                SmsgGmTicketStatusUpdate::decode_from_reader(reader)?,
            )),
            SmsgComplainResult::OPCODE => Ok(Self::SmsgComplainResult(
                SmsgComplainResult::decode_from_reader(reader)?,
            )),
            SmsgGmResponseDbError::OPCODE => Ok(Self::SmsgGmResponseDbError(
                SmsgGmResponseDbError::decode_from_reader(reader),
            )),
            SmsgGmResponseReceived::OPCODE => Ok(Self::SmsgGmResponseReceived(
                SmsgGmResponseReceived::decode_from_reader(reader)?,
            )),
            SmsgGmResponseStatusUpdate::OPCODE => Ok(Self::SmsgGmResponseStatusUpdate(
                SmsgGmResponseStatusUpdate::decode_from_reader(reader)?,
            )),
            SmsgReferAFriendExpired::OPCODE => Ok(Self::SmsgReferAFriendExpired(
                SmsgReferAFriendExpired::decode_from_reader(reader)?,
            )),
            SmsgProposeLevelGrant::OPCODE => Ok(Self::SmsgProposeLevelGrant(
                SmsgProposeLevelGrant::decode_from_reader(reader)?,
            )),
            SmsgReferAFriendFailure::OPCODE => Ok(Self::SmsgReferAFriendFailure(
                SmsgReferAFriendFailure::decode_from_reader(reader)?,
            )),
            SmsgMinigameSetup::OPCODE => Ok(Self::SmsgMinigameSetup(
                SmsgMinigameSetup::decode_from_reader(reader)?,
            )),
            SmsgMinigameState::OPCODE => Ok(Self::SmsgMinigameState(
                SmsgMinigameState::decode_from_reader(reader)?,
            )),
            SmsgNotifyDance::OPCODE => Ok(Self::SmsgNotifyDance(
                SmsgNotifyDance::decode_from_reader(reader)?,
            )),
            SmsgPlayDance::OPCODE => Ok(Self::SmsgPlayDance(SmsgPlayDance::decode_from_reader(
                reader,
            )?)),
            SmsgStopDance::OPCODE => Ok(Self::SmsgStopDance(SmsgStopDance::decode_from_reader(
                reader,
            )?)),
            SmsgDanceQueryResponse::OPCODE => Ok(Self::SmsgDanceQueryResponse(
                SmsgDanceQueryResponse::decode_from_reader(reader)?,
            )),
            SmsgInvalidateDance::OPCODE => Ok(Self::SmsgInvalidateDance(
                SmsgInvalidateDance::decode_from_reader(reader)?,
            )),
            SmsgLearnedDanceMoves::OPCODE => Ok(Self::SmsgLearnedDanceMoves(
                SmsgLearnedDanceMoves::decode_from_reader(reader)?,
            )),
            SmsgRedirectClient::OPCODE => Ok(Self::SmsgRedirectClient(
                SmsgRedirectClient::decode_from_reader(reader)?,
            )),
            SmsgSuspendComms::OPCODE => Ok(Self::SmsgSuspendComms(
                SmsgSuspendComms::decode_from_reader(reader)?,
            )),
            SmsgForceSendQueuedPackets::OPCODE => Ok(Self::SmsgForceSendQueuedPackets(
                SmsgForceSendQueuedPackets::decode_from_reader(reader),
            )),
            SmsgAchievementEarned::OPCODE => Ok(Self::SmsgAchievementEarned(
                SmsgAchievementEarned::decode_from_reader(reader)?,
            )),
            SmsgCriteriaUpdate::OPCODE => Ok(Self::SmsgCriteriaUpdate(
                SmsgCriteriaUpdate::decode_from_reader(reader)?,
            )),
            SmsgRespondInspectAchievements::OPCODE => Ok(Self::SmsgRespondInspectAchievements(
                SmsgRespondInspectAchievements::decode_from_reader(reader)?,
            )),
            SmsgAllAchievementData::OPCODE => Ok(Self::SmsgAllAchievementData(
                SmsgAllAchievementData::decode_from_reader(reader)?,
            )),
            SmsgServerFirstAchievement::OPCODE => Ok(Self::SmsgServerFirstAchievement(
                SmsgServerFirstAchievement::decode_from_reader(reader)?,
            )),
            SmsgCriteriaDeleted::OPCODE => Ok(Self::SmsgCriteriaDeleted(
                SmsgCriteriaDeleted::decode_from_reader(reader)?,
            )),
            SmsgAchievementDeleted::OPCODE => Ok(Self::SmsgAchievementDeleted(
                SmsgAchievementDeleted::decode_from_reader(reader)?,
            )),
            SmsgAccountDataTimes::OPCODE => Ok(Self::SmsgAccountDataTimes(
                SmsgAccountDataTimes::decode_from_reader(reader)?,
            )),
            SmsgActionButtons::OPCODE => Ok(Self::SmsgActionButtons(
                SmsgActionButtons::decode_from_reader(reader)?,
            )),
            SmsgUpdateAccountData::OPCODE => {
                Err(ServerPayloadError::MissingWorldDecodeLimits { opcode })
            }
            SmsgUpdateAccountDataComplete::OPCODE => Ok(Self::SmsgUpdateAccountDataComplete(
                SmsgUpdateAccountDataComplete::decode_from_reader(reader)?,
            )),
            SmsgClientcacheVersion::OPCODE => Ok(Self::SmsgClientcacheVersion(
                SmsgClientcacheVersion::decode_from_reader(reader)?,
            )),
            SmsgAddonInfo::OPCODE => {
                Err(ServerPayloadError::MissingAddonCountContext { message_index: 0 })
            }
            SmsgKickReason::OPCODE => {
                Err(ServerPayloadError::MissingKickReasonContext { message_index: 0 })
            }
            SmsgLfgPlayerReward::OPCODE => Ok(Self::SmsgLfgPlayerReward(
                SmsgLfgPlayerReward::decode_from_reader(reader)?,
            )),
            SmsgLfgOfferContinue::OPCODE => Ok(Self::SmsgLfgOfferContinue(
                SmsgLfgOfferContinue::decode_from_reader(reader)?,
            )),
            SmsgLfgRoleChosen::OPCODE => Ok(Self::SmsgLfgRoleChosen(
                SmsgLfgRoleChosen::decode_from_reader(reader)?,
            )),
            SmsgUpdateLfgList::OPCODE => Ok(Self::SmsgUpdateLfgList(
                SmsgUpdateLfgList::decode_from_reader(reader)?,
            )),
            SmsgLfgProposalUpdate::OPCODE => Ok(Self::SmsgLfgProposalUpdate(
                SmsgLfgProposalUpdate::decode_from_reader(reader)?,
            )),
            SmsgLfgRoleCheckUpdate::OPCODE => Ok(Self::SmsgLfgRoleCheckUpdate(
                SmsgLfgRoleCheckUpdate::decode_from_reader(reader)?,
            )),
            SmsgLfgJoinResult::OPCODE => Ok(Self::SmsgLfgJoinResult(
                SmsgLfgJoinResult::decode_from_reader(reader)?,
            )),
            SmsgLfgQueueStatus::OPCODE => Ok(Self::SmsgLfgQueueStatus(
                SmsgLfgQueueStatus::decode_from_reader(reader)?,
            )),
            SmsgLfgUpdatePlayer::OPCODE => Ok(Self::SmsgLfgUpdatePlayer(
                SmsgLfgUpdatePlayer::decode_from_reader(reader)?,
            )),
            SmsgLfgUpdateParty::OPCODE => Ok(Self::SmsgLfgUpdateParty(
                SmsgLfgUpdateParty::decode_from_reader(reader)?,
            )),
            SmsgLfgUpdateSearch::OPCODE => Ok(Self::SmsgLfgUpdateSearch(
                SmsgLfgUpdateSearch::decode_from_reader(reader)?,
            )),
            SmsgLfgBootProposalUpdate::OPCODE => Ok(Self::SmsgLfgBootProposalUpdate(
                SmsgLfgBootProposalUpdate::decode_from_reader(reader)?,
            )),
            SmsgLfgPlayerInfo::OPCODE => Ok(Self::SmsgLfgPlayerInfo(
                SmsgLfgPlayerInfo::decode_from_reader(reader)?,
            )),
            SmsgLfgPartyInfo::OPCODE => Ok(Self::SmsgLfgPartyInfo(
                SmsgLfgPartyInfo::decode_from_reader(reader)?,
            )),
            SmsgLfgDisabled::OPCODE => Ok(Self::SmsgLfgDisabled(
                SmsgLfgDisabled::decode_from_reader(reader),
            )),
            SmsgOpenLfgDungeonFinder::OPCODE => Ok(Self::SmsgOpenLfgDungeonFinder(
                SmsgOpenLfgDungeonFinder::decode_from_reader(reader)?,
            )),
            SmsgCastFailed::OPCODE => Ok(Self::SmsgCastFailed(decode_cast_failed(reader)?)),
            SmsgPetCastFailed::OPCODE => {
                Ok(Self::SmsgPetCastFailed(decode_pet_cast_failed(reader)?))
            }
            SmsgSpellCooldown::OPCODE => {
                Ok(Self::SmsgSpellCooldown(decode_spell_cooldown(reader)?))
            }
            SmsgAuraUpdateAll::OPCODE => {
                Ok(Self::SmsgAuraUpdateAll(decode_aura_update_all(reader)?))
            }
            SmsgTradeStatus::OPCODE => Ok(Self::SmsgTradeStatus(
                SmsgTradeStatus::decode_from_reader(reader)?,
            )),
            SmsgTradeStatusExtended::OPCODE => Ok(Self::SmsgTradeStatusExtended(
                decode_trade_status_extended(reader)?,
            )),
            SmsgRaidTargetUpdate::OPCODE => Ok(Self::SmsgRaidTargetUpdate(
                decode_raid_target_update(reader)?,
            )),
            SmsgTutorialFlags::OPCODE => Ok(Self::SmsgTutorialFlags(
                SmsgTutorialFlags::decode_from_reader(reader)?,
            )),
            SmsgDispelFailed::OPCODE => Ok(Self::SmsgDispelFailed(
                SmsgDispelFailed::decode_from_reader(reader)?,
            )),
            SmsgSetPlayerDeclinedNamesResult::OPCODE => Ok(Self::SmsgSetPlayerDeclinedNamesResult(
                decode_declined_names_result(reader)?,
            )),
            SmsgContactList::OPCODE => Ok(Self::SmsgContactList(decode_contact_list(reader)?)),
            SmsgWho::OPCODE => Ok(Self::SmsgWho(SmsgWho::decode_from_reader(reader)?)),
            SmsgWhois::OPCODE => Ok(Self::SmsgWhois(SmsgWhois::decode_from_reader(reader)?)),
            SmsgFriendStatus::OPCODE => Ok(Self::SmsgFriendStatus(
                SmsgFriendStatus::decode_from_reader(reader)?,
            )),
            SmsgPlayedTime::OPCODE => Ok(Self::SmsgPlayedTime(SmsgPlayedTime::decode_from_reader(
                reader,
            )?)),
            SmsgRWhois::OPCODE => Ok(Self::SmsgRWhois(SmsgRWhois::decode_from_reader(reader)?)),
            SmsgStandStateUpdate::OPCODE => Ok(Self::SmsgStandStateUpdate(
                SmsgStandStateUpdate::decode_from_reader(reader)?,
            )),
            SmsgInvalidatePlayer::OPCODE => Ok(Self::SmsgInvalidatePlayer(
                SmsgInvalidatePlayer::decode_from_reader(reader)?,
            )),
            SmsgTitleEarned::OPCODE => Ok(Self::SmsgTitleEarned(
                SmsgTitleEarned::decode_from_reader(reader)?,
            )),
            SmsgCrossedInebriationThreshold::OPCODE => Ok(Self::SmsgCrossedInebriationThreshold(
                SmsgCrossedInebriationThreshold::decode_from_reader(reader)?,
            )),
            SmsgFeatureSystemStatus::OPCODE => Ok(Self::SmsgFeatureSystemStatus(
                SmsgFeatureSystemStatus::decode_from_reader(reader)?,
            )),
            SmsgMessageChat::OPCODE => Ok(Self::SmsgMessageChat(
                SmsgMessageChat::decode_from_reader(reader)?,
            )),
            SmsgEmote::OPCODE => Ok(Self::SmsgEmote(SmsgEmote::decode_from_reader(reader)?)),
            SmsgTextEmote::OPCODE => Ok(Self::SmsgTextEmote(SmsgTextEmote::decode_from_reader(
                reader,
            )?)),
            SmsgNotification::OPCODE => Ok(Self::SmsgNotification(
                SmsgNotification::decode_from_reader(reader)?,
            )),
            SmsgChatWrongFaction::OPCODE => Ok(Self::SmsgChatWrongFaction(
                SmsgChatWrongFaction::decode_from_reader(reader),
            )),
            SmsgServerMessage::OPCODE => Ok(Self::SmsgServerMessage(
                SmsgServerMessage::decode_from_reader(reader)?,
            )),
            SmsgChatNotInParty::OPCODE => Ok(Self::SmsgChatNotInParty(
                SmsgChatNotInParty::decode_from_reader(reader)?,
            )),
            SmsgChatPlayerNotFound::OPCODE => Ok(Self::SmsgChatPlayerNotFound(
                SmsgChatPlayerNotFound::decode_from_reader(reader)?,
            )),
            SmsgChatRestricted::OPCODE => Ok(Self::SmsgChatRestricted(
                SmsgChatRestricted::decode_from_reader(reader)?,
            )),
            SmsgExpectedSpamRecords::OPCODE => Ok(Self::SmsgExpectedSpamRecords(
                SmsgExpectedSpamRecords::decode_from_reader(reader)?,
            )),
            SmsgDefenseMessage::OPCODE => Ok(Self::SmsgDefenseMessage(
                SmsgDefenseMessage::decode_from_reader(reader)?,
            )),
            SmsgMotd::OPCODE => Ok(Self::SmsgMotd(SmsgMotd::decode_from_reader(reader)?)),
            SmsgGmMessageChat::OPCODE => Ok(Self::SmsgGmMessageChat(
                SmsgGmMessageChat::decode_from_reader(reader)?,
            )),
            SmsgUserlistAdd::OPCODE => Ok(Self::SmsgUserlistAdd(
                SmsgUserlistAdd::decode_from_reader(reader)?,
            )),
            SmsgUserlistRemove::OPCODE => Ok(Self::SmsgUserlistRemove(
                SmsgUserlistRemove::decode_from_reader(reader)?,
            )),
            SmsgUserlistUpdate::OPCODE => Ok(Self::SmsgUserlistUpdate(
                SmsgUserlistUpdate::decode_from_reader(reader)?,
            )),
            SmsgChannelNotify::OPCODE => {
                Ok(Self::SmsgChannelNotify(decode_channel_notify(reader)?))
            }
            SmsgChannelList::OPCODE => Ok(Self::SmsgChannelList(
                SmsgChannelList::decode_from_reader(reader)?,
            )),
            SmsgVoiceSessionRosterUpdate::OPCODE => Ok(Self::SmsgVoiceSessionRosterUpdate(
                SmsgVoiceSessionRosterUpdate::decode_from_reader(reader)?,
            )),
            SmsgVoiceSessionLeave::OPCODE => Ok(Self::SmsgVoiceSessionLeave(
                SmsgVoiceSessionLeave::decode_from_reader(reader)?,
            )),
            SmsgVoiceSetTalkerMuted::OPCODE => Ok(Self::SmsgVoiceSetTalkerMuted(
                SmsgVoiceSetTalkerMuted::decode_from_reader(reader)?,
            )),
            SmsgVoiceParentalControls::OPCODE => Ok(Self::SmsgVoiceParentalControls(
                SmsgVoiceParentalControls::decode_from_reader(reader)?,
            )),
            SmsgChannelMemberCount::OPCODE => Ok(Self::SmsgChannelMemberCount(
                SmsgChannelMemberCount::decode_from_reader(reader)?,
            )),
            SmsgAvailableVoiceChannel::OPCODE => Ok(Self::SmsgAvailableVoiceChannel(
                SmsgAvailableVoiceChannel::decode_from_reader(reader)?,
            )),
            SmsgComsatReconnectTry::OPCODE => Ok(Self::SmsgComsatReconnectTry(
                SmsgComsatReconnectTry::decode_from_reader(reader),
            )),
            SmsgComsatDisconnect::OPCODE => Ok(Self::SmsgComsatDisconnect(
                SmsgComsatDisconnect::decode_from_reader(reader),
            )),
            SmsgComsatConnectFail::OPCODE => Ok(Self::SmsgComsatConnectFail(
                SmsgComsatConnectFail::decode_from_reader(reader),
            )),
            SmsgVoiceChatStatus::OPCODE => Ok(Self::SmsgVoiceChatStatus(
                SmsgVoiceChatStatus::decode_from_reader(reader)?,
            )),
            SmsgVoicesessionFull::OPCODE => Ok(Self::SmsgVoicesessionFull(
                SmsgVoicesessionFull::decode_from_reader(reader),
            )),
            SmsgGuildQueryResponse::OPCODE => Ok(Self::SmsgGuildQueryResponse(
                SmsgGuildQueryResponse::decode_from_reader(reader)?,
            )),
            SmsgGuildInvite::OPCODE => Ok(Self::SmsgGuildInvite(
                SmsgGuildInvite::decode_from_reader(reader)?,
            )),
            SmsgGuildDecline::OPCODE => Ok(Self::SmsgGuildDecline(
                SmsgGuildDecline::decode_from_reader(reader)?,
            )),
            SmsgGuildInfo::OPCODE => Ok(Self::SmsgGuildInfo(SmsgGuildInfo::decode_from_reader(
                reader,
            )?)),
            SmsgGuildRoster::OPCODE => Ok(Self::SmsgGuildRoster(
                SmsgGuildRoster::decode_from_reader(reader)?,
            )),
            SmsgGuildEvent::OPCODE => Ok(Self::SmsgGuildEvent(SmsgGuildEvent::decode_from_reader(
                reader,
            )?)),
            SmsgGuildCommandResult::OPCODE => Ok(Self::SmsgGuildCommandResult(
                SmsgGuildCommandResult::decode_from_reader(reader)?,
            )),
            SmsgSaveGuildEmblem::OPCODE => Ok(Self::SmsgSaveGuildEmblem(
                SmsgSaveGuildEmblem::decode_from_reader(reader)?,
            )),
            SmsgGuildPermissions::OPCODE => Ok(Self::SmsgGuildPermissions(
                SmsgGuildPermissions::decode_from_reader(reader)?,
            )),
            SmsgGuildEventLogQuery::OPCODE => Ok(Self::SmsgGuildEventLogQuery(
                SmsgGuildEventLogQuery::decode_from_reader(reader)?,
            )),
            SmsgGuildBankList::OPCODE => Ok(Self::SmsgGuildBankList(
                SmsgGuildBankList::decode_from_reader(reader)?,
            )),
            SmsgGuildBankLogQuery::OPCODE => Ok(Self::SmsgGuildBankLogQuery(
                SmsgGuildBankLogQuery::decode_from_reader(reader)?,
            )),
            SmsgGuildBankMoneyWithdrawn::OPCODE => Ok(Self::SmsgGuildBankMoneyWithdrawn(
                SmsgGuildBankMoneyWithdrawn::decode_from_reader(reader)?,
            )),
            SmsgGuildBankTextQuery::OPCODE => Ok(Self::SmsgGuildBankTextQuery(
                SmsgGuildBankTextQuery::decode_from_reader(reader)?,
            )),
            SmsgPetitionShowlist::OPCODE => Ok(Self::SmsgPetitionShowlist(
                SmsgPetitionShowlist::decode_from_reader(reader)?,
            )),
            SmsgPetitionShowSignatures::OPCODE => Ok(Self::SmsgPetitionShowSignatures(
                SmsgPetitionShowSignatures::decode_from_reader(reader)?,
            )),
            SmsgPetitionSignResults::OPCODE => Ok(Self::SmsgPetitionSignResults(
                SmsgPetitionSignResults::decode_from_reader(reader)?,
            )),
            MsgPetitionDecline::SERVER_OPCODE => Ok(Self::SmsgPetitionDecline(
                MsgPetitionDecline::decode_from_reader(reader)?,
            )),
            SmsgTurnInPetitionResults::OPCODE => Ok(Self::SmsgTurnInPetitionResults(
                SmsgTurnInPetitionResults::decode_from_reader(reader)?,
            )),
            SmsgPetitionQueryResponse::OPCODE => Ok(Self::SmsgPetitionQueryResponse(
                SmsgPetitionQueryResponse::decode_from_reader(reader)?,
            )),
            MsgTabardVendorActivate::SERVER_OPCODE => Ok(Self::SmsgTabardVendorActivate(
                MsgTabardVendorActivate::decode_from_reader(reader)?,
            )),
            MsgPetitionRename::SERVER_OPCODE => Ok(Self::SmsgPetitionRename(
                MsgPetitionRename::decode_from_reader(reader)?,
            )),
            SmsgOfferPetitionError::OPCODE => Ok(Self::SmsgOfferPetitionError(
                SmsgOfferPetitionError::decode_from_reader(reader)?,
            )),
            SmsgPetGodMode::OPCODE => Ok(Self::SmsgPetGodMode(SmsgPetGodMode::decode_from_reader(
                reader,
            )?)),
            SmsgPetNameQueryResponse::OPCODE => Ok(Self::SmsgPetNameQueryResponse(
                SmsgPetNameQueryResponse::decode_from_reader(reader)?,
            )),
            SmsgPetTameFailure::OPCODE => Ok(Self::SmsgPetTameFailure(
                SmsgPetTameFailure::decode_from_reader(reader)?,
            )),
            SmsgPetNameInvalid::OPCODE => Ok(Self::SmsgPetNameInvalid(
                SmsgPetNameInvalid::decode_from_reader(reader)?,
            )),
            SmsgPetSpells::OPCODE => Ok(Self::SmsgPetSpells(SmsgPetSpells::decode_from_reader(
                reader,
            )?)),
            SmsgPetMode::OPCODE => Ok(Self::SmsgPetMode(SmsgPetMode::decode_from_reader(reader)?)),
            SmsgListStabledPets::OPCODE => Ok(Self::SmsgListStabledPets(
                SmsgListStabledPets::decode_from_reader(reader)?,
            )),
            SmsgStableResult::OPCODE => Ok(Self::SmsgStableResult(
                SmsgStableResult::decode_from_reader(reader)?,
            )),
            SmsgPetBroken::OPCODE => Ok(Self::SmsgPetBroken(SmsgPetBroken::decode_from_reader(
                reader,
            ))),
            SmsgPetActionFeedback::OPCODE => Ok(Self::SmsgPetActionFeedback(
                SmsgPetActionFeedback::decode_from_reader(reader)?,
            )),
            SmsgPetActionSound::OPCODE => Ok(Self::SmsgPetActionSound(
                SmsgPetActionSound::decode_from_reader(reader)?,
            )),
            SmsgPetDismissSound::OPCODE => Ok(Self::SmsgPetDismissSound(
                SmsgPetDismissSound::decode_from_reader(reader)?,
            )),
            SmsgPetRenameable::OPCODE => Ok(Self::SmsgPetRenameable(
                SmsgPetRenameable::decode_from_reader(reader),
            )),
            SmsgPetUpdateComboPoints::OPCODE => Ok(Self::SmsgPetUpdateComboPoints(
                SmsgPetUpdateComboPoints::decode_from_reader(reader)?,
            )),
            SmsgPetLearnedSpell::OPCODE => Ok(Self::SmsgPetLearnedSpell(
                SmsgPetLearnedSpell::decode_from_reader(reader)?,
            )),
            SmsgPetUnlearnedSpell::OPCODE => Ok(Self::SmsgPetUnlearnedSpell(
                SmsgPetUnlearnedSpell::decode_from_reader(reader)?,
            )),
            SmsgPetGuids::OPCODE => Ok(Self::SmsgPetGuids(SmsgPetGuids::decode_from_reader(
                reader,
            )?)),
            SmsgInitializeFactions::OPCODE => Ok(Self::SmsgInitializeFactions(
                SmsgInitializeFactions::decode_from_reader(reader)?,
            )),
            SmsgSetFactionVisible::OPCODE => Ok(Self::SmsgSetFactionVisible(
                SmsgSetFactionVisible::decode_from_reader(reader)?,
            )),
            SmsgSetFactionStanding::OPCODE => Ok(Self::SmsgSetFactionStanding(
                SmsgSetFactionStanding::decode_from_reader(reader)?,
            )),
            SmsgLogXpGain::OPCODE => Ok(Self::SmsgLogXpGain(SmsgLogXpGain::decode_from_reader(
                reader,
            )?)),
            SmsgLevelUpInfo::OPCODE => Ok(Self::SmsgLevelUpInfo(
                SmsgLevelUpInfo::decode_from_reader(reader)?,
            )),
            SmsgExplorationExperience::OPCODE => Ok(Self::SmsgExplorationExperience(
                SmsgExplorationExperience::decode_from_reader(reader)?,
            )),
            SmsgSetForcedReactions::OPCODE => Ok(Self::SmsgSetForcedReactions(
                SmsgSetForcedReactions::decode_from_reader(reader)?,
            )),
            SmsgSetFactionAtwar::OPCODE => Ok(Self::SmsgSetFactionAtwar(
                SmsgSetFactionAtwar::decode_from_reader(reader)?,
            )),
            SmsgToggleXpGain::OPCODE => Ok(Self::SmsgToggleXpGain(
                SmsgToggleXpGain::decode_from_reader(reader)?,
            )),
            SmsgAuthChallenge::OPCODE => Ok(Self::SmsgAuthChallenge(
                SmsgAuthChallenge::decode_from_reader(reader)?,
            )),
            SmsgAuthResponse::OPCODE => Ok(Self::SmsgAuthResponse(decode_auth_response(reader)?)),
            SmsgLogoutResponse::OPCODE => Ok(Self::SmsgLogoutResponse(
                SmsgLogoutResponse::decode_from_reader(reader)?,
            )),
            SmsgLogoutComplete::OPCODE => Ok(Self::SmsgLogoutComplete(
                SmsgLogoutComplete::decode_from_reader(reader),
            )),
            _ => Self::decode_remaining_from_reader(opcode, reader, info.canonical_name()),
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "ordered family decoders share reader and fallback handling for compound children"
    )]
    fn decode_remaining_from_reader(
        opcode: ServerOpcode,
        reader: &mut Reader<'_>,
        canonical_name: &'static str,
    ) -> Result<Self, ServerPayloadError> {
        if let Some(payload) = decode_death_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_spell_cast_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_spell_state_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_group_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_gossip_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_quest_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_auction_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_loot_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_vendor_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_inventory_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_spellbook_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        if let Some(payload) = decode_combat_log_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        match opcode.value() {
            SmsgBattlefieldPortDenied::OPCODE => Ok(Self::SmsgBattlefieldPortDenied(
                SmsgBattlefieldPortDenied::decode_from_reader(reader)?,
            )),
            SmsgRemovedFromPvpQueue::OPCODE => Ok(Self::SmsgRemovedFromPvpQueue(
                SmsgRemovedFromPvpQueue::decode_from_reader(reader)?,
            )),
            SmsgBattlefieldList::OPCODE => Ok(Self::SmsgBattlefieldList(
                SmsgBattlefieldList::decode_from_reader(reader)?,
            )),
            SmsgPvpCredit::OPCODE => Ok(Self::SmsgPvpCredit(SmsgPvpCredit::decode_from_reader(
                reader,
            )?)),
            SmsgBattlefieldStatus::OPCODE => Ok(Self::SmsgBattlefieldStatus(
                SmsgBattlefieldStatus::decode_from_reader(reader)?,
            )),
            SmsgInspectHonorStats::OPCODE => Ok(Self::SmsgInspectHonorStats(
                SmsgInspectHonorStats::decode_from_reader(reader)?,
            )),
            SmsgPvpLogData::OPCODE => Ok(Self::SmsgPvpLogData(SmsgPvpLogData::decode_from_reader(
                reader,
            )?)),
            SmsgAreaSpiritHealerTime::OPCODE => Ok(Self::SmsgAreaSpiritHealerTime(
                SmsgAreaSpiritHealerTime::decode_from_reader(reader)?,
            )),
            SmsgBattlegroundPlayerPositions::OPCODE => Ok(Self::SmsgBattlegroundPlayerPositions(
                SmsgBattlegroundPlayerPositions::decode_from_reader(reader)?,
            )),
            SmsgBattlegroundPlayerJoined::OPCODE => Ok(Self::SmsgBattlegroundPlayerJoined(
                SmsgBattlegroundPlayerJoined::decode_from_reader(reader)?,
            )),
            SmsgBattlegroundPlayerLeft::OPCODE => Ok(Self::SmsgBattlegroundPlayerLeft(
                SmsgBattlegroundPlayerLeft::decode_from_reader(reader)?,
            )),
            SmsgReportPvpAfkResult::OPCODE => Ok(Self::SmsgReportPvpAfkResult(
                SmsgReportPvpAfkResult::decode_from_reader(reader)?,
            )),
            SmsgBattlegroundInfoThrottled::OPCODE => Ok(Self::SmsgBattlegroundInfoThrottled(
                SmsgBattlegroundInfoThrottled::decode_from_reader(reader)?,
            )),
            SmsgBattlefieldMgrEntryInvite::OPCODE => Ok(Self::SmsgBattlefieldMgrEntryInvite(
                SmsgBattlefieldMgrEntryInvite::decode_from_reader(reader)?,
            )),
            SmsgBattlefieldMgrEntered::OPCODE => Ok(Self::SmsgBattlefieldMgrEntered(
                SmsgBattlefieldMgrEntered::decode_from_reader(reader)?,
            )),
            SmsgBattlefieldMgrQueueInvite::OPCODE => Ok(Self::SmsgBattlefieldMgrQueueInvite(
                SmsgBattlefieldMgrQueueInvite::decode_from_reader(reader)?,
            )),
            SmsgBattlefieldMgrQueueRequestResponse::OPCODE => {
                Ok(Self::SmsgBattlefieldMgrQueueRequestResponse(
                    SmsgBattlefieldMgrQueueRequestResponse::decode_from_reader(reader)?,
                ))
            }
            SmsgBattlefieldMgrEjectPending::OPCODE => Ok(Self::SmsgBattlefieldMgrEjectPending(
                SmsgBattlefieldMgrEjectPending::decode_from_reader(reader)?,
            )),
            SmsgBattlefieldMgrEjected::OPCODE => Ok(Self::SmsgBattlefieldMgrEjected(
                SmsgBattlefieldMgrEjected::decode_from_reader(reader)?,
            )),
            SmsgBattlefieldMgrStateChange::OPCODE => Ok(Self::SmsgBattlefieldMgrStateChange(
                SmsgBattlefieldMgrStateChange::decode_from_reader(reader)?,
            )),
            SmsgArenaTeamCommandResult::OPCODE => Ok(Self::SmsgArenaTeamCommandResult(
                SmsgArenaTeamCommandResult::decode_from_reader(reader)?,
            )),
            SmsgArenaTeamQueryResponse::OPCODE => Ok(Self::SmsgArenaTeamQueryResponse(
                SmsgArenaTeamQueryResponse::decode_from_reader(reader)?,
            )),
            SmsgArenaTeamRoster::OPCODE => Ok(Self::SmsgArenaTeamRoster(
                SmsgArenaTeamRoster::decode_from_reader(reader)?,
            )),
            SmsgArenaTeamInvite::OPCODE => Ok(Self::SmsgArenaTeamInvite(
                SmsgArenaTeamInvite::decode_from_reader(reader)?,
            )),
            SmsgArenaTeamEvent::OPCODE => Ok(Self::SmsgArenaTeamEvent(
                SmsgArenaTeamEvent::decode_from_reader(reader)?,
            )),
            SmsgArenaTeamStats::OPCODE => Ok(Self::SmsgArenaTeamStats(
                SmsgArenaTeamStats::decode_from_reader(reader)?,
            )),
            SmsgArenaError::OPCODE => Ok(Self::SmsgArenaError(SmsgArenaError::decode_from_reader(
                reader,
            )?)),
            SmsgInspectArenaTeamsServer::OPCODE => Ok(Self::SmsgInspectArenaTeamsServer(
                SmsgInspectArenaTeamsServer::decode_from_reader(reader)?,
            )),
            SmsgCommentatorStateChanged::OPCODE => Ok(Self::SmsgCommentatorStateChanged(
                SmsgCommentatorStateChanged::decode_from_reader(reader)?,
            )),
            SmsgCommentatorMapInfo::OPCODE => Ok(Self::SmsgCommentatorMapInfo(
                SmsgCommentatorMapInfo::decode_from_reader(reader)?,
            )),
            SmsgCommentatorPlayerInfo::OPCODE => Ok(Self::SmsgCommentatorPlayerInfo(
                SmsgCommentatorPlayerInfo::decode_from_reader(reader)?,
            )),
            SmsgArenaUnitDestroyed::OPCODE => Ok(Self::SmsgArenaUnitDestroyed(
                SmsgArenaUnitDestroyed::decode_from_reader(reader)?,
            )),
            SmsgArenaTeamChangeFailedQueued::OPCODE => Ok(Self::SmsgArenaTeamChangeFailedQueued(
                SmsgArenaTeamChangeFailedQueued::decode_from_reader(reader)?,
            )),
            SmsgCommentatorSkirmishQueueResult1::OPCODE => {
                Ok(Self::SmsgCommentatorSkirmishQueueResult1(
                    SmsgCommentatorSkirmishQueueResult1::decode_from_reader(reader)?,
                ))
            }
            SmsgCommentatorSkirmishQueueResult2::OPCODE => {
                Ok(Self::SmsgCommentatorSkirmishQueueResult2(
                    SmsgCommentatorSkirmishQueueResult2::decode_from_reader(reader)?,
                ))
            }
            SmsgLogoutCancelAck::OPCODE => Ok(Self::SmsgLogoutCancelAck(
                SmsgLogoutCancelAck::decode_from_reader(reader),
            )),
            SmsgTriggerMovie::OPCODE => Ok(Self::SmsgTriggerMovie(
                SmsgTriggerMovie::decode_from_reader(reader)?,
            )),
            SmsgPong::OPCODE => Ok(Self::SmsgPong(SmsgPong::decode_from_reader(reader)?)),
            SmsgTimeSyncRequest::OPCODE => Ok(Self::SmsgTimeSyncRequest(
                SmsgTimeSyncRequest::decode_from_reader(reader)?,
            )),
            SmsgLoginSettimespeed::OPCODE => Ok(Self::SmsgLoginSettimespeed(
                SmsgLoginSettimespeed::decode_from_reader(reader)?,
            )),
            SmsgWardenData::OPCODE => Ok(Self::SmsgWardenData(SmsgWardenData::decode_from_reader(
                reader,
            )?)),
            SmsgNewWorld::OPCODE => Ok(Self::SmsgNewWorld(SmsgNewWorld::decode_from_reader(
                reader,
            )?)),
            SmsgTransferAborted::OPCODE => Ok(Self::SmsgTransferAborted(
                SmsgTransferAborted::decode_from_reader(reader)?,
            )),
            SmsgMoveTeleport::OPCODE => Ok(Self::SmsgMoveTeleport(
                SmsgMoveTeleport::decode_from_reader(reader)?,
            )),
            SmsgMoveTeleportAck::OPCODE => Ok(Self::SmsgMoveTeleportAck(
                SmsgMoveTeleportAck::decode_from_reader(reader)?,
            )),
            SmsgBindpointupdate::OPCODE => Ok(Self::SmsgBindpointupdate(
                SmsgBindpointupdate::decode_from_reader(reader)?,
            )),
            SmsgBindzonereply::OPCODE => Ok(Self::SmsgBindzonereply(
                SmsgBindzonereply::decode_from_reader(reader)?,
            )),
            SmsgPlayerbound::OPCODE => Ok(Self::SmsgPlayerbound(
                SmsgPlayerbound::decode_from_reader(reader)?,
            )),
            SmsgLfgTeleportDenied::OPCODE => Ok(Self::SmsgLfgTeleportDenied(
                SmsgLfgTeleportDenied::decode_from_reader(reader)?,
            )),
            SmsgBinderConfirm::OPCODE => Ok(Self::SmsgBinderConfirm(
                SmsgBinderConfirm::decode_from_reader(reader)?,
            )),
            SmsgTransferPending::OPCODE => {
                Ok(Self::SmsgTransferPending(decode_transfer_pending(reader)?))
            }
            MsgMoveStartForward::SERVER_OPCODE => Ok(Self::SmsgMoveStartForward(
                MsgMoveStartForward::decode_from_reader(reader)?,
            )),
            MsgMoveStop::SERVER_OPCODE => {
                Ok(Self::SmsgMoveStop(MsgMoveStop::decode_from_reader(reader)?))
            }
            MsgMoveStartStrafeLeft::SERVER_OPCODE => Ok(Self::SmsgMoveStartStrafeLeft(
                MsgMoveStartStrafeLeft::decode_from_reader(reader)?,
            )),
            MsgMoveStartStrafeRight::SERVER_OPCODE => Ok(Self::SmsgMoveStartStrafeRight(
                MsgMoveStartStrafeRight::decode_from_reader(reader)?,
            )),
            MsgMoveStopStrafe::SERVER_OPCODE => Ok(Self::SmsgMoveStopStrafe(
                MsgMoveStopStrafe::decode_from_reader(reader)?,
            )),
            MsgMoveJump::SERVER_OPCODE => {
                Ok(Self::SmsgMoveJump(MsgMoveJump::decode_from_reader(reader)?))
            }
            MsgMoveStartTurnLeft::SERVER_OPCODE => Ok(Self::SmsgMoveStartTurnLeft(
                MsgMoveStartTurnLeft::decode_from_reader(reader)?,
            )),
            MsgMoveStartTurnRight::SERVER_OPCODE => Ok(Self::SmsgMoveStartTurnRight(
                MsgMoveStartTurnRight::decode_from_reader(reader)?,
            )),
            MsgMoveStopTurn::SERVER_OPCODE => Ok(Self::SmsgMoveStopTurn(
                MsgMoveStopTurn::decode_from_reader(reader)?,
            )),
            MsgMoveStartPitchUp::SERVER_OPCODE => Ok(Self::SmsgMoveStartPitchUp(
                MsgMoveStartPitchUp::decode_from_reader(reader)?,
            )),
            MsgMoveStartPitchDown::SERVER_OPCODE => Ok(Self::SmsgMoveStartPitchDown(
                MsgMoveStartPitchDown::decode_from_reader(reader)?,
            )),
            MsgMoveStopPitch::SERVER_OPCODE => Ok(Self::SmsgMoveStopPitch(
                MsgMoveStopPitch::decode_from_reader(reader)?,
            )),
            MsgMoveSetRunMode::SERVER_OPCODE => Ok(Self::SmsgMoveSetRunMode(
                MsgMoveSetRunMode::decode_from_reader(reader)?,
            )),
            MsgMoveSetWalkMode::SERVER_OPCODE => Ok(Self::SmsgMoveSetWalkMode(
                MsgMoveSetWalkMode::decode_from_reader(reader)?,
            )),
            MsgMoveFallLand::SERVER_OPCODE => Ok(Self::SmsgMoveFallLand(
                MsgMoveFallLand::decode_from_reader(reader)?,
            )),
            MsgMoveStartSwim::SERVER_OPCODE => Ok(Self::SmsgMoveStartSwim(
                MsgMoveStartSwim::decode_from_reader(reader)?,
            )),
            MsgMoveStopSwim::SERVER_OPCODE => Ok(Self::SmsgMoveStopSwim(
                MsgMoveStopSwim::decode_from_reader(reader)?,
            )),
            MsgMoveSetFacing::SERVER_OPCODE => Ok(Self::SmsgMoveSetFacing(
                MsgMoveSetFacing::decode_from_reader(reader)?,
            )),
            MsgMoveSetPitch::SERVER_OPCODE => Ok(Self::SmsgMoveSetPitch(
                MsgMoveSetPitch::decode_from_reader(reader)?,
            )),
            MsgMoveHeartbeat::SERVER_OPCODE => Ok(Self::SmsgMoveHeartbeat(
                MsgMoveHeartbeat::decode_from_reader(reader)?,
            )),
            MsgMoveStartAscend::SERVER_OPCODE => Ok(Self::SmsgMoveStartAscend(
                MsgMoveStartAscend::decode_from_reader(reader)?,
            )),
            MsgMoveStopAscend::SERVER_OPCODE => Ok(Self::SmsgMoveStopAscend(
                MsgMoveStopAscend::decode_from_reader(reader)?,
            )),
            MsgMoveStartDescend::SERVER_OPCODE => Ok(Self::SmsgMoveStartDescend(
                MsgMoveStartDescend::decode_from_reader(reader)?,
            )),
            SmsgMoveUpdateCanTransitionBetweenSwimAndFly::OPCODE => {
                Ok(Self::SmsgMoveUpdateCanTransitionBetweenSwimAndFly(
                    SmsgMoveUpdateCanTransitionBetweenSwimAndFly::decode_from_reader(reader)?,
                ))
            }
            0x01F6 | 0x02FB => Err(ServerPayloadError::MissingWorldDecodeLimits { opcode }),
            0x051E => Ok(Self::SmsgMultipleMoves(MultipleMoves::decode_from_reader(
                reader,
            )?)),
            SmsgRaidReadyCheckConfirm::OPCODE => Ok(Self::SmsgRaidReadyCheckConfirm(
                decode_raid_ready_check_confirm(reader)?,
            )),
            SmsgSendMailResult::OPCODE => Ok(Self::SmsgSendMailResult(
                SmsgSendMailResult::decode_from_reader(reader)?,
            )),
            SmsgMailListResult::OPCODE => Ok(Self::SmsgMailListResult(
                SmsgMailListResult::decode_from_reader(reader)?,
            )),
            SmsgQueryNextMailTime::OPCODE => Ok(Self::SmsgQueryNextMailTime(
                SmsgQueryNextMailTime::decode_from_reader(reader)?,
            )),
            SmsgReceivedMail::OPCODE => Ok(Self::SmsgReceivedMail(
                SmsgReceivedMail::decode_from_reader(reader)?,
            )),
            SmsgShowMailbox::OPCODE => Ok(Self::SmsgShowMailbox(
                SmsgShowMailbox::decode_from_reader(reader)?,
            )),
            SmsgCharCreate::OPCODE => Ok(Self::SmsgCharCreate(SmsgCharCreate::decode_from_reader(
                reader,
            )?)),
            SmsgCharEnum::OPCODE => Ok(Self::SmsgCharEnum(SmsgCharEnum::decode_from_reader(
                reader,
            )?)),
            SmsgCharDelete::OPCODE => Ok(Self::SmsgCharDelete(SmsgCharDelete::decode_from_reader(
                reader,
            )?)),
            SmsgCharacterLoginFailed::OPCODE => Ok(Self::SmsgCharacterLoginFailed(
                SmsgCharacterLoginFailed::decode_from_reader(reader)?,
            )),
            SmsgLoginVerifyWorld::OPCODE => Ok(Self::SmsgLoginVerifyWorld(
                SmsgLoginVerifyWorld::decode_from_reader(reader)?,
            )),
            SmsgInvalidPromotionCode::OPCODE => Ok(Self::SmsgInvalidPromotionCode(
                SmsgInvalidPromotionCode::decode_from_reader(reader),
            )),
            SmsgEnableBarberShop::OPCODE => Ok(Self::SmsgEnableBarberShop(
                SmsgEnableBarberShop::decode_from_reader(reader),
            )),
            SmsgBarberShopResult::OPCODE => Ok(Self::SmsgBarberShopResult(
                SmsgBarberShopResult::decode_from_reader(reader)?,
            )),
            SmsgRealmSplit::OPCODE => Ok(Self::SmsgRealmSplit(SmsgRealmSplit::decode_from_reader(
                reader,
            )?)),
            SmsgCharRename::OPCODE => Ok(Self::SmsgCharRename(SmsgCharRename::decode_from_reader(
                reader,
            )?)),
            SmsgCharCustomize::OPCODE => Ok(Self::SmsgCharCustomize(
                SmsgCharCustomize::decode_from_reader(reader)?,
            )),
            SmsgCharFactionChange::OPCODE => Ok(Self::SmsgCharFactionChange(
                SmsgCharFactionChange::decode_from_reader(reader)?,
            )),
            _ => decode_query_from_reader(opcode, reader, canonical_name),
        }
    }

    /// Decodes a payload using shared ordered context and explicit limits.
    pub(crate) fn decode_from_reader_with_context(
        opcode: ServerOpcode,
        reader: &mut Reader<'_>,
        limits: &WorldDecodeLimits,
        cursor: &mut ServerDecodeCursor<'_>,
    ) -> Result<Self, ServerPayloadError> {
        resolve_server_opcode(opcode)?;
        if let Some(payload) = decode_contextual_owner_from_reader(opcode, reader)? {
            return Ok(payload);
        }
        match opcode.value() {
            0x01F6 => {
                let remaining = reader.remaining()?;
                let compressed_body = reader.take(remaining)?;
                let envelope = CompressedUpdateObject::decode_body(
                    compressed_body,
                    limits.decompressed_output_limit,
                )?;
                let update_body = envelope.into_update_body();
                Ok(Self::SmsgCompressedUpdateObject(
                    SmsgUpdateObject::decode_body(&update_body)?,
                ))
            }
            0x051E => Ok(Self::SmsgMultipleMoves(MultipleMoves::decode_from_reader(
                reader,
            )?)),
            0x02FB => {
                let remaining = reader.remaining()?;
                let compressed_body = reader.take(remaining)?;
                Ok(Self::SmsgCompressedMoves(CompressedMoves::decode_body(
                    compressed_body,
                    limits.decompressed_output_limit,
                )?))
            }
            SmsgUpdateAccountData::OPCODE => {
                let remaining = reader.remaining()?;
                let body = reader.take(remaining)?;
                Ok(Self::SmsgUpdateAccountData(
                    SmsgUpdateAccountData::decode_body(body, limits.decompressed_output_limit)?,
                ))
            }
            SmsgAddonInfo::OPCODE => {
                let expected_count = cursor.next_addon_count()?;
                Ok(Self::SmsgAddonInfo(SmsgAddonInfo::decode_from_reader(
                    reader,
                    expected_count,
                )?))
            }
            SmsgKickReason::OPCODE => {
                let context = cursor.next_kick_reason_context()?;
                let remaining = reader.remaining()?;
                let mut child = reader.subreader(remaining)?;
                let message = SmsgKickReason::decode_from_reader(&mut child, context)?;
                child.finish().map_err(LfgError::from)?;
                Ok(Self::SmsgKickReason(message))
            }
            _ => Self::decode_from_reader(opcode, reader),
        }
    }

    /// Encodes this complete payload body, excluding its server opcode.
    ///
    /// The compression level is unused by these uncompressed payloads; it is
    /// part of the envelope-facing interface for compressed message variants.
    ///
    /// # Errors
    ///
    /// Preserves the owning message codec's write error. No partial body
    /// escapes.
    #[must_use = "handle server payload encoding errors"]
    #[expect(
        clippy::too_many_lines,
        reason = "one exhaustive static match preserves typed owner-body encoding"
    )]
    pub fn encode_body(
        &self,
        compression_level: ZlibCompressionLevel,
    ) -> Result<Vec<u8>, ServerPayloadError> {
        if let Some(body) = self.encode_group_body()? {
            return Ok(body);
        }
        if let Some(body) = self.encode_gossip_body()? {
            return Ok(body);
        }
        if let Some(body) = self.encode_quest_body()? {
            return Ok(body);
        }
        if let Some(body) = self.encode_auction_body()? {
            return Ok(body);
        }
        if let Some(body) = self.encode_loot_body()? {
            return Ok(body);
        }
        if let Some(body) = self.encode_vendor_body()? {
            return Ok(body);
        }
        if let Some(body) = self.encode_inventory_body()? {
            return Ok(body);
        }
        if let Some(body) = self.encode_spellbook_body()? {
            return Ok(body);
        }
        if let Some(body) = self.encode_spell_state_body()? {
            return Ok(body);
        }
        if let Some(body) = self.encode_combat_log_body()? {
            return Ok(body);
        }
        match self {
            Self::SmsgCheckForBots(message) => Ok(message.encode_body()?),
            Self::SmsgCooldownCheat(message) => Ok(message.encode_body()?),
            Self::SmsgTestDropRateResult(message) => Ok(message.encode_body()?),
            Self::SmsgCheatDumpItemsDebugOnlyResponse(message)
            | Self::SmsgItemQuerySingleResponse(message) => Ok(message.encode_body()?),
            Self::SmsgForceActionShow(message) => Ok(message.encode_body()?),
            Self::SmsgGodmode(message) => Ok(message.encode_body()?),
            Self::SmsgMovementUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgCounterCommand(message) => Ok(message.encode_body()?),
            Self::SmsgRateCommand(message) => Ok(message.encode_body()?),
            Self::SmsgMoveKnockBack(message) => Ok(message.encode_body()?),
            Self::SmsgMoveKnockBackBroadcast(message) => Ok(message.encode_body()?),
            Self::SmsgMonsterMove(message) => Ok(message.encode_body()?),
            Self::SmsgMonsterMoveTransport(message) => Ok(message.encode_body()?),
            Self::SplineRate(message) => Ok(message.encode_body()?),
            Self::SplineState(message) => Ok(message.encode_body()?),
            Self::SmsgFlightSplineSync(message) => Ok(message.encode_body()?),
            Self::SmsgMountResult(message) => Ok(message.encode_body()?),
            Self::SmsgDismountResult(message) => Ok(message.encode_body()?),
            Self::SmsgMountSpecialAnimation(message) => Ok(message.encode_body()?),
            Self::SmsgShowTaxiNodes(message) => Ok(message.encode_body()?),
            Self::SmsgTaxiNodeStatus(message) => Ok(message.encode_body()?),
            Self::SmsgActivateTaxiReply(message) => Ok(message.encode_body()?),
            Self::SmsgNewTaxiPath(message) => Ok(message.encode_body()?),
            Self::SmsgDismount(message) => Ok(message.encode_body()?),
            Self::SmsgOnCancelExpectedRideVehicleAura(message) => Ok(message.encode_body()?),
            Self::SmsgPlayerVehicleData(message) => Ok(message.encode_body()?),
            Self::SmsgAiReaction(message) => Ok(message.encode_body()?),
            Self::SmsgAttackStart(message) => Ok(message.encode_body()?),
            Self::SmsgAttackStop(message) => Ok(message.encode_body()?),
            Self::SmsgAttackSwingNotInRange(message) => Ok(message.encode_body()?),
            Self::SmsgAttackSwingBadFacing(message) => Ok(message.encode_body()?),
            Self::SmsgAttackSwingDeadTarget(message) => Ok(message.encode_body()?),
            Self::SmsgAttackSwingCantAttack(message) => Ok(message.encode_body()?),
            Self::SmsgAttackerStateUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgCancelCombat(message) => Ok(message.encode_body()?),
            Self::SmsgDuelRequested(message) => Ok(message.encode_body()?),
            Self::SmsgDuelOutOfBounds(message) => Ok(message.encode_body()?),
            Self::SmsgDuelInBounds(message) => Ok(message.encode_body()?),
            Self::SmsgDuelComplete(message) => Ok(message.encode_body()?),
            Self::SmsgDuelWinner(message) => Ok(message.encode_body()?),
            Self::SmsgEnvironmentalDamageLog(message) => Ok(message.encode_body()?),
            Self::SmsgZoneUnderAttack(message) => Ok(message.encode_body()?),
            Self::SmsgProcResist(message) => Ok(message.encode_body()?),
            Self::SmsgResetRangedCombatTimer(message) => Ok(message.encode_body()?),
            Self::SmsgDuelCountdown(message) => Ok(message.encode_body()?),
            Self::SmsgDurabilityDamageDeath(message) => Ok(message.encode_body()?),
            Self::SmsgClientControlUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgMoveTimeSkipped(message) => Ok(message.encode_body()?),
            Self::SmsgMoveSetCanTransitionBetweenSwimAndFly(message) => Ok(message.encode_body()?),
            Self::SmsgMoveUnsetCanTransitionBetweenSwimAndFly(message) => {
                Ok(message.encode_body()?)
            }
            Self::SmsgMoveSetCollisionHgt(message) => Ok(message.encode_body()?),
            Self::SmsgForceRunSpeedChange(message) => Ok(message.encode_body()?),
            Self::SmsgRateUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgDestructibleBuildingDamage(message) => Ok(message.encode_body()?),
            Self::SmsgGameObjectCustomAnimation(message) => Ok(message.encode_body()?),
            Self::SmsgGameObjectPageText(message) => Ok(message.encode_body()?),
            Self::SmsgGameObjectDespawnAnimation(message) => Ok(message.encode_body()?),
            Self::SmsgPlayObjectSound(message) => Ok(message.encode_body()?),
            Self::SmsgGameObjectResetState(message) => Ok(message.encode_body()?),
            Self::SmsgAreaTriggerMessage(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarSendCalendar(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarSendEvent(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarFilterGuild(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarArenaTeam(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarEventInvite(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarEventInviteRemoved(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarEventStatus(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarCommandResult(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarRaidLockoutAdded(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarRaidLockoutRemoved(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarEventInviteAlert(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarEventInviteRemovedAlert(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarEventInviteStatusAlert(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarEventRemovedAlert(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarEventUpdatedAlert(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarEventModeratorStatusAlert(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarSendNumPending(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarEventInviteNotes(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarEventInviteNotesAlert(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarRaidLockoutUpdated(message) => Ok(message.encode_body()?),
            Self::SmsgCalendarClearPendingAction(message) => Ok(message.encode_body()?),
            Self::SmsgAccountDataTimes(message) => Ok(message.encode_body()?),
            Self::SmsgActionButtons(message) => Ok(message.encode_body()?),
            Self::SmsgUpdateAccountData(message) => {
                Ok(message.prepare_body(compression_level)?.into_bytes())
            }
            Self::SmsgUpdateAccountDataComplete(message) => Ok(message.encode_body()?),
            Self::SmsgClientcacheVersion(message) => Ok(message.encode_body()?),
            Self::SmsgAchievementEarned(message) => Ok(message.encode_body()?),
            Self::SmsgCriteriaUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgRespondInspectAchievements(message) => Ok(message.encode_body()?),
            Self::SmsgAllAchievementData(message) => Ok(message.encode_body()?),
            Self::SmsgServerFirstAchievement(message) => Ok(message.encode_body()?),
            Self::SmsgCriteriaDeleted(message) => Ok(message.encode_body()?),
            Self::SmsgAchievementDeleted(message) => Ok(message.encode_body()?),
            Self::SmsgBattlefieldPortDenied(message) => Ok(message.encode_body()?),
            Self::SmsgRemovedFromPvpQueue(message) => Ok(message.encode_body()?),
            Self::SmsgBattlefieldList(message) => Ok(message.encode_body()?),
            Self::SmsgPvpCredit(message) => Ok(message.encode_body()?),
            Self::SmsgBattlefieldStatus(message) => Ok(message.encode_body()?),
            Self::SmsgInspectHonorStats(message) => Ok(message.encode_body()?),
            Self::SmsgPvpLogData(message) => Ok(message.encode_body()?),
            Self::SmsgAreaSpiritHealerTime(message) => Ok(message.encode_body()?),
            Self::SmsgBattlegroundPlayerPositions(message) => Ok(message.encode_body()?),
            Self::SmsgBattlegroundPlayerJoined(message) => Ok(message.encode_body()?),
            Self::SmsgBattlegroundPlayerLeft(message) => Ok(message.encode_body()?),
            Self::SmsgReportPvpAfkResult(message) => Ok(message.encode_body()?),
            Self::SmsgBattlegroundInfoThrottled(message) => Ok(message.encode_body()?),
            Self::SmsgBattlefieldMgrEntryInvite(message) => Ok(message.encode_body()?),
            Self::SmsgBattlefieldMgrEntered(message) => Ok(message.encode_body()?),
            Self::SmsgBattlefieldMgrQueueInvite(message) => Ok(message.encode_body()?),
            Self::SmsgBattlefieldMgrQueueRequestResponse(message) => Ok(message.encode_body()?),
            Self::SmsgBattlefieldMgrEjectPending(message) => Ok(message.encode_body()?),
            Self::SmsgBattlefieldMgrEjected(message) => Ok(message.encode_body()?),
            Self::SmsgBattlefieldMgrStateChange(message) => Ok(message.encode_body()?),
            Self::SmsgArenaTeamCommandResult(message) => Ok(message.encode_body()?),
            Self::SmsgArenaTeamQueryResponse(message) => Ok(message.encode_body()?),
            Self::SmsgArenaTeamRoster(message) => Ok(message.encode_body()?),
            Self::SmsgArenaTeamInvite(message) => Ok(message.encode_body()?),
            Self::SmsgArenaTeamEvent(message) => Ok(message.encode_body()?),
            Self::SmsgArenaTeamStats(message) => Ok(message.encode_body()?),
            Self::SmsgArenaError(message) => Ok(message.encode_body()?),
            Self::SmsgInspectArenaTeamsServer(message) => Ok(message.encode_body()?),
            Self::SmsgCommentatorStateChanged(message) => Ok(message.encode_body()?),
            Self::SmsgCommentatorMapInfo(message) => Ok(message.encode_body()?),
            Self::SmsgCommentatorPlayerInfo(message) => Ok(message.encode_body()?),
            Self::SmsgArenaUnitDestroyed(message) => Ok(message.encode_body()?),
            Self::SmsgArenaTeamChangeFailedQueued(message) => Ok(message.encode_body()?),
            Self::SmsgCommentatorSkirmishQueueResult1(message) => Ok(message.encode_body()?),
            Self::SmsgCommentatorSkirmishQueueResult2(message) => Ok(message.encode_body()?),
            Self::SmsgAddonInfo(message) => Ok(message.encode_body()?),
            Self::SmsgKickReason(message) => Ok(message.encode_body()?),
            Self::SmsgLfgPlayerReward(message) => Ok(message.encode_body()?),
            Self::SmsgLfgOfferContinue(message) => Ok(message.encode_body()?),
            Self::SmsgLfgRoleChosen(message) => Ok(message.encode_body()?),
            Self::SmsgUpdateLfgList(message) => Ok(message.encode_body()?),
            Self::SmsgLfgProposalUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgLfgRoleCheckUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgLfgJoinResult(message) => Ok(message.encode_body()?),
            Self::SmsgLfgQueueStatus(message) => Ok(message.encode_body()?),
            Self::SmsgLfgUpdatePlayer(message) => Ok(message.encode_body()?),
            Self::SmsgLfgUpdateParty(message) => Ok(message.encode_body()?),
            Self::SmsgLfgUpdateSearch(message) => Ok(message.encode_body()?),
            Self::SmsgLfgBootProposalUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgLfgPlayerInfo(message) => Ok(message.encode_body()?),
            Self::SmsgLfgPartyInfo(message) => Ok(message.encode_body()?),
            Self::SmsgLfgDisabled(message) => Ok(message.encode_body()?),
            Self::SmsgOpenLfgDungeonFinder(message) => Ok(message.encode_body()?),
            Self::SmsgCastFailed(message) => Ok(message.encode_body()?),
            Self::SmsgPetCastFailed(message) => Ok(message.encode_body()?),
            Self::SmsgSpellCooldown(message) => Ok(message.encode_body()?),
            Self::SmsgAuraUpdateAll(message) => Ok(message.encode_body()?),
            Self::SmsgTradeStatus(message) => Ok(message.encode_body()?),
            Self::SmsgTradeStatusExtended(message) => Ok(message.encode_body()?),
            Self::SmsgRaidTargetUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgAuthChallenge(message) => Ok(message.encode_body()?),
            Self::SmsgAuthResponse(message) => Ok(message.encode_body()?),
            Self::SmsgChannelNotify(message) => Ok(message.encode_body()?),
            Self::SmsgChannelList(message) => Ok(message.encode_body()?),
            Self::SmsgVoiceSessionRosterUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgVoiceSessionLeave(message) => Ok(message.encode_body()?),
            Self::SmsgVoiceSetTalkerMuted(message) => Ok(message.encode_body()?),
            Self::SmsgVoiceParentalControls(message) => Ok(message.encode_body()?),
            Self::SmsgChannelMemberCount(message) => Ok(message.encode_body()?),
            Self::SmsgAvailableVoiceChannel(message) => Ok(message.encode_body()?),
            Self::SmsgComsatReconnectTry(message) => Ok(message.encode_body()?),
            Self::SmsgComsatDisconnect(message) => Ok(message.encode_body()?),
            Self::SmsgComsatConnectFail(message) => Ok(message.encode_body()?),
            Self::SmsgVoiceChatStatus(message) => Ok(message.encode_body()?),
            Self::SmsgVoicesessionFull(message) => Ok(message.encode_body()?),
            Self::SmsgGuildQueryResponse(message) => Ok(message.encode_body()?),
            Self::SmsgGuildInvite(message) => Ok(message.encode_body()?),
            Self::SmsgGuildDecline(message) => Ok(message.encode_body()?),
            Self::SmsgGuildInfo(message) => Ok(message.encode_body()?),
            Self::SmsgGuildRoster(message) => Ok(message.encode_body()?),
            Self::SmsgGuildEvent(message) => Ok(message.encode_body()?),
            Self::SmsgGuildCommandResult(message) => Ok(message.encode_body()?),
            Self::SmsgSaveGuildEmblem(message) => Ok(message.encode_body()?),
            Self::SmsgGuildPermissions(message) => Ok(message.encode_body()?),
            Self::SmsgGuildEventLogQuery(message) => Ok(message.encode_body()?),
            Self::SmsgGuildBankList(message) => Ok(message.encode_body()?),
            Self::SmsgGuildBankLogQuery(message) => Ok(message.encode_body()?),
            Self::SmsgGuildBankMoneyWithdrawn(message) => Ok(message.encode_body()?),
            Self::SmsgGuildBankTextQuery(message) => Ok(message.encode_body()?),
            Self::SmsgPetitionShowlist(message) => Ok(message.encode_body()?),
            Self::SmsgPetitionShowSignatures(message) => Ok(message.encode_body()?),
            Self::SmsgPetitionSignResults(message) => Ok(message.encode_body()?),
            Self::SmsgPetitionDecline(message) => Ok(message.encode_body()?),
            Self::SmsgTurnInPetitionResults(message) => Ok(message.encode_body()?),
            Self::SmsgPetitionQueryResponse(message) => Ok(message.encode_body()?),
            Self::SmsgTabardVendorActivate(message) => Ok(message.encode_body()?),
            Self::SmsgPetitionRename(message) => Ok(message.encode_body()?),
            Self::SmsgOfferPetitionError(message) => Ok(message.encode_body()?),
            Self::SmsgPetGodMode(message) => Ok(message.encode_body()?),
            Self::SmsgPetNameQueryResponse(message) => Ok(message.encode_body()?),
            Self::SmsgPetTameFailure(message) => Ok(message.encode_body()?),
            Self::SmsgPetNameInvalid(message) => Ok(message.encode_body()?),
            Self::SmsgPetSpells(message) => Ok(message.encode_body()?),
            Self::SmsgPetMode(message) => Ok(message.encode_body()?),
            Self::SmsgListStabledPets(message) => Ok(message.encode_body()?),
            Self::SmsgStableResult(message) => Ok(message.encode_body()?),
            Self::SmsgPetBroken(message) => Ok(message.encode_body()?),
            Self::SmsgPetActionFeedback(message) => Ok(message.encode_body()?),
            Self::SmsgPetActionSound(message) => Ok(message.encode_body()?),
            Self::SmsgPetDismissSound(message) => Ok(message.encode_body()?),
            Self::SmsgPetRenameable(message) => Ok(message.encode_body()?),
            Self::SmsgPetUpdateComboPoints(message) => Ok(message.encode_body()?),
            Self::SmsgPetLearnedSpell(message) => Ok(message.encode_body()?),
            Self::SmsgPetUnlearnedSpell(message) => Ok(message.encode_body()?),
            Self::SmsgPetGuids(message) => Ok(message.encode_body()?),
            Self::SmsgInitializeFactions(message) => Ok(message.encode_body()?),
            Self::SmsgSetFactionVisible(message) => Ok(message.encode_body()?),
            Self::SmsgSetFactionStanding(message) => Ok(message.encode_body()?),
            Self::SmsgLogXpGain(message) => Ok(message.encode_body()?),
            Self::SmsgLevelUpInfo(message) => Ok(message.encode_body()?),
            Self::SmsgExplorationExperience(message) => Ok(message.encode_body()?),
            Self::SmsgSetForcedReactions(message) => Ok(message.encode_body()?),
            Self::SmsgSetFactionAtwar(message) => Ok(message.encode_body()?),
            Self::SmsgToggleXpGain(message) => Ok(message.encode_body()?),
            Self::SmsgTutorialFlags(message) => Ok(message.encode_body()?),
            Self::SmsgGameTimeUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgGameTimeSet(message) => Ok(message.encode_body()?),
            Self::SmsgGameSpeedSet(message) => Ok(message.encode_body()?),
            Self::SmsgServerTime(message) => Ok(message.encode_body()?),
            Self::SmsgTriggerCinematic(message) => Ok(message.encode_body()?),
            Self::SmsgChangePlayerDifficultyResult(message) => Ok(message.encode_body()?),
            Self::SmsgPlayMusic(message) => Ok(message.encode_body()?),
            Self::SmsgInitWorldStates(message) => Ok(message.encode_body()?),
            Self::SmsgUpdateWorldState(message) => Ok(message.encode_body()?),
            Self::SmsgPlaySound(message) => Ok(message.encode_body()?),
            Self::SmsgWeather(message) => Ok(message.encode_body()?),
            Self::SmsgPlayTimeWarning(message) => Ok(message.encode_body()?),
            Self::SmsgSetDungeonDifficulty(message) => Ok(message.encode_body()?),
            Self::SmsgForceDisplayUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgOverrideLight(message) => Ok(message.encode_body()?),
            Self::SmsgSummonCancel(message) => Ok(message.encode_body()?),
            Self::SmsgCameraShake(message) => Ok(message.encode_body()?),
            Self::SmsgContactList(message) => Ok(message.encode_body()?),
            Self::SmsgSetPlayerDeclinedNamesResult(message) => Ok(message.encode_body()?),
            Self::SmsgWho(message) => Ok(message.encode_body()?),
            Self::SmsgWhois(message) => Ok(message.encode_body()?),
            Self::SmsgFriendStatus(message) => Ok(message.encode_body()?),
            Self::SmsgPlayedTime(message) => Ok(message.encode_body()?),
            Self::SmsgRWhois(message) => Ok(message.encode_body()?),
            Self::SmsgStandStateUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgInvalidatePlayer(message) => Ok(message.encode_body()?),
            Self::SmsgTitleEarned(message) => Ok(message.encode_body()?),
            Self::SmsgCrossedInebriationThreshold(message) => Ok(message.encode_body()?),
            Self::SmsgFeatureSystemStatus(message) => Ok(message.encode_body()?),
            Self::SmsgMessageChat(message) => Ok(message.encode_body()?),
            Self::SmsgEmote(message) => Ok(message.encode_body()?),
            Self::SmsgTextEmote(message) => Ok(message.encode_body()?),
            Self::SmsgNotification(message) => Ok(message.encode_body()?),
            Self::SmsgChatWrongFaction(message) => Ok(message.encode_body()?),
            Self::SmsgServerMessage(message) => Ok(message.encode_body()?),
            Self::SmsgChatNotInParty(message) => Ok(message.encode_body()?),
            Self::SmsgChatPlayerNotFound(message) => Ok(message.encode_body()?),
            Self::SmsgChatRestricted(message) => Ok(message.encode_body()?),
            Self::SmsgExpectedSpamRecords(message) => Ok(message.encode_body()?),
            Self::SmsgDefenseMessage(message) => Ok(message.encode_body()?),
            Self::SmsgMotd(message) => Ok(message.encode_body()?),
            Self::SmsgGmMessageChat(message) => Ok(message.encode_body()?),
            Self::SmsgUserlistAdd(message) => Ok(message.encode_body()?),
            Self::SmsgUserlistRemove(message) => Ok(message.encode_body()?),
            Self::SmsgUserlistUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgLogoutResponse(message) => Ok(message.encode_body()?),
            Self::SmsgLogoutComplete(message) => Ok(message.encode_body()?),
            Self::SmsgLogoutCancelAck(message) => Ok(message.encode_body()?),
            Self::SmsgTriggerMovie(message) => Ok(message.encode_body()?),
            Self::SmsgPong(message) => Ok(message.encode_body()?),
            Self::SmsgTimeSyncRequest(message) => Ok(message.encode_body()?),
            Self::SmsgLoginSettimespeed(message) => Ok(message.encode_body()?),
            Self::SmsgWardenData(message) => Ok(message.encode_body()?),
            Self::SmsgGmTicketCreate(message) => Ok(message.encode_body()?),
            Self::SmsgGmTicketUpdateText(message) => Ok(message.encode_body()?),
            Self::SmsgGmTicketGetTicket(message) => Ok(message.encode_body()?),
            Self::SmsgGmTicketDeleteTicket(message) => Ok(message.encode_body()?),
            Self::SmsgGmTicketSystemStatus(message) => Ok(message.encode_body()?),
            Self::SmsgGmTicketStatusUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgComplainResult(message) => Ok(message.encode_body()?),
            Self::SmsgGmResponseDbError(message) => Ok(message.encode_body()?),
            Self::SmsgGmResponseReceived(message) => Ok(message.encode_body()?),
            Self::SmsgGmResponseStatusUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgReferAFriendExpired(message) => Ok(message.encode_body()?),
            Self::SmsgProposeLevelGrant(message) => Ok(message.encode_body()?),
            Self::SmsgReferAFriendFailure(message) => Ok(message.encode_body()?),
            Self::SmsgMinigameSetup(message) => Ok(message.encode_body()?),
            Self::SmsgMinigameState(message) => Ok(message.encode_body()?),
            Self::SmsgNotifyDance(message) => Ok(message.encode_body()?),
            Self::SmsgPlayDance(message) => Ok(message.encode_body()?),
            Self::SmsgStopDance(message) => Ok(message.encode_body()?),
            Self::SmsgDanceQueryResponse(message) => Ok(message.encode_body()?),
            Self::SmsgInvalidateDance(message) => Ok(message.encode_body()?),
            Self::SmsgLearnedDanceMoves(message) => Ok(message.encode_body()?),
            Self::SmsgRedirectClient(message) => Ok(message.encode_body()?),
            Self::SmsgSuspendComms(message) => Ok(message.encode_body()?),
            Self::SmsgForceSendQueuedPackets(message) => Ok(message.encode_body()?),
            Self::SmsgNewWorld(message) => Ok(message.encode_body()?),
            Self::SmsgTransferAborted(message) => Ok(message.encode_body()?),
            Self::SmsgMoveTeleport(message) => Ok(message.encode_body()?),
            Self::SmsgMoveTeleportAck(message) => Ok(message.encode_body()?),
            Self::SmsgBindpointupdate(message) => Ok(message.encode_body()?),
            Self::SmsgBindzonereply(message) => Ok(message.encode_body()?),
            Self::SmsgPlayerbound(message) => Ok(message.encode_body()?),
            Self::SmsgLfgTeleportDenied(message) => Ok(message.encode_body()?),
            Self::SmsgBinderConfirm(message) => Ok(message.encode_body()?),
            Self::SmsgTransferPending(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStartForward(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStop(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStartStrafeLeft(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStartStrafeRight(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStopStrafe(message) => Ok(message.encode_body()?),
            Self::SmsgMoveJump(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStartTurnLeft(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStartTurnRight(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStopTurn(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStartPitchUp(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStartPitchDown(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStopPitch(message) => Ok(message.encode_body()?),
            Self::SmsgMoveSetRunMode(message) => Ok(message.encode_body()?),
            Self::SmsgMoveSetWalkMode(message) => Ok(message.encode_body()?),
            Self::SmsgMoveFallLand(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStartSwim(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStopSwim(message) => Ok(message.encode_body()?),
            Self::SmsgMoveSetFacing(message) => Ok(message.encode_body()?),
            Self::SmsgMoveSetPitch(message) => Ok(message.encode_body()?),
            Self::SmsgMoveHeartbeat(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStartAscend(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStopAscend(message) => Ok(message.encode_body()?),
            Self::SmsgMoveStartDescend(message) => Ok(message.encode_body()?),
            Self::SmsgMoveUpdateCanTransitionBetweenSwimAndFly(message) => {
                Ok(message.encode_body()?)
            }
            Self::SmsgRaidReadyCheckConfirm(message) => Ok(message.encode_body()?),
            Self::SmsgSendMailResult(message) => Ok(message.encode_body()?),
            Self::SmsgMailListResult(message) => Ok(message.encode_body()?),
            Self::SmsgQueryNextMailTime(message) => Ok(message.encode_body()?),
            Self::SmsgReceivedMail(message) => Ok(message.encode_body()?),
            Self::SmsgShowMailbox(message) => Ok(message.encode_body()?),
            Self::SmsgCharCreate(message) => Ok(message.encode_body()?),
            Self::SmsgCharEnum(message) => Ok(message.encode_body()?),
            Self::SmsgCharDelete(message) => Ok(message.encode_body()?),
            Self::SmsgCharacterLoginFailed(message) => Ok(message.encode_body()?),
            Self::SmsgLoginVerifyWorld(message) => Ok(message.encode_body()?),
            Self::SmsgInvalidPromotionCode(message) => Ok(message.encode_body()?),
            Self::SmsgEnableBarberShop(message) => Ok(message.encode_body()?),
            Self::SmsgBarberShopResult(message) => Ok(message.encode_body()?),
            Self::SmsgRealmSplit(message) => Ok(message.encode_body()?),
            Self::SmsgCharRename(message) => Ok(message.encode_body()?),
            Self::SmsgCharCustomize(message) => Ok(message.encode_body()?),
            Self::SmsgCharFactionChange(message) => Ok(message.encode_body()?),
            Self::SmsgInstanceLockWarningQuery(message) => Ok(message.encode_body()?),
            Self::SmsgQueryTimeResponse(message) => Ok(message.encode_body()?),
            Self::SmsgCorpseQuery(message) => Ok(message.encode_body()?),
            Self::SmsgCorpseMapPositionQueryResponse(message) => Ok(message.encode_body()?),
            Self::SmsgWorldStateUiTimerUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgPageTextQueryResponse(message) => Ok(message.encode_body()?),
            Self::SmsgNameQueryResponse(message) => Ok(message.encode_body()?),
            Self::SmsgItemNameQueryResponse(message) => Ok(message.encode_body()?),
            Self::SmsgItemTextQueryResponse(message) => Ok(message.encode_body()?),
            Self::SmsgGameobjectQueryResponse(message) => Ok(message.encode_body()?),
            Self::SmsgCreatureQueryResponse(message) => Ok(message.encode_body()?),
            Self::SmsgInspectResultsUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgItemQueryMultipleResponse(message) => Ok(message.encode_body()?),
            Self::SmsgUpdateObject(message) => Ok(message.encode_body()?),
            Self::SmsgDestroyObject(message) => Ok(message.encode_body()?),
            Self::SmsgCompressedUpdateObject(message) => {
                encode_compressed_update_object_body(message, compression_level)
            }
            Self::SmsgMultipleMoves(message) => Ok(message.encode_body()?),
            Self::SmsgCompressedMoves(message) => Ok(message.encode_body(compression_level)?),
            Self::SmsgCorpseReclaimDelay(message) => Ok(message.encode_body()?),
            Self::SmsgForcedDeathUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgPreResurrect(message) => Ok(message.encode_body()?),
            Self::SmsgDeathReleaseLoc(message) => Ok(message.encode_body()?),
            Self::SmsgResurrectFailed(message) => Ok(message.encode_body()?),
            Self::SmsgResurrectRequest(message) => Ok(message.encode_body()?),
            Self::SmsgSpiritHealerConfirm(message) => Ok(message.encode_body()?),
            Self::SmsgPlayerBindError(message) => Ok(message.encode_body()?),
            Self::SmsgCorpseNotInInstance(message) => Ok(message.encode_body()?),
            Self::SmsgSpellStart(message) => Ok(message.encode_body()?),
            Self::SmsgSpellGo(message) => Ok(message.encode_body()?),
            Self::SmsgSpellFailure(message) => Ok(message.encode_body()?),
            Self::SmsgChannelStart(message) => Ok(message.encode_body()?),
            Self::SmsgChannelUpdate(message) => Ok(message.encode_body()?),
            Self::SmsgResumeCastBar(message) => Ok(message.encode_body()?),
            Self::SmsgSpellDelayed(message) => Ok(message.encode_body()?),
            Self::SmsgSpellFailedOther(message) => Ok(message.encode_body()?),
            Self::SmsgSpellUpdateChainTargets(message) => Ok(message.encode_body()?),
            Self::SmsgNotifyDestLocSpellCast(message) => Ok(message.encode_body()?),
            Self::SmsgSetProjectilePosition(message) => Ok(message.encode_body()?),
            _ => {
                let opcode = self.opcode();
                let info = resolve_server_opcode(opcode)?;
                Err(ServerPayloadError::CodecNotRouted {
                    opcode,
                    canonical_name: info.canonical_name(),
                })
            }
        }
    }

    fn encode_group_body(&self) -> Result<Option<Vec<u8>>, ServerPayloadError> {
        match self {
            Self::SmsgGroupDestroyed(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgGroupUninvite(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgRaidReadyCheckFinished(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgRaidReadyCheckError(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgGroupActionThrottled(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgResetFailedNotify(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgRaidGroupOnly(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgInstanceSaveCreated(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgInstanceReset(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgInstanceResetFailed(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgUpdateLastInstance(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgUpdateInstanceOwnership(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgInstanceDifficulty(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSetPhaseShift(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgNotifyPartySquelch(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgEchoPartySquelch(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgGroupCancel(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgGroupDecline(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgGroupSetLeader(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgMinimapPing(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgRealGroupUpdate(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgRaidReadyCheck(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSetRaidDifficulty(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgPartyCommandResult(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgGroupJoinedBattleground(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgRaidInstanceInfo(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgRaidInstanceMessage(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgGroupInvite(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgGroupList(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgPartyMemberStats(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgPartyMemberStatsFull(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgUpdateInstanceEncounterUnit(message) => Ok(Some(message.encode_body()?)),
            _ => Ok(None),
        }
    }

    fn encode_gossip_body(&self) -> Result<Option<Vec<u8>>, ServerPayloadError> {
        match self {
            Self::SmsgGossipMessage(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgGossipComplete(message) => Ok(Some(message.encode_body())),
            Self::SmsgNpcTextUpdate(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgGossipPoi(message) => Ok(Some(message.encode_body()?)),
            _ => Ok(None),
        }
    }

    fn encode_quest_body(&self) -> Result<Option<Vec<u8>>, ServerPayloadError> {
        match self {
            Self::SmsgQuestgiverStatus(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestgiverQuestInvalid(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestgiverQuestComplete(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestgiverQuestFailed(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestLogFull(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestUpdateFailed(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestUpdateFailedTimer(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestUpdateComplete(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestUpdateAddKill(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestUpdateAddPvpKill(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestPushResult(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestForceRemove(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestgiverStatusMultiple(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestConfirmAccept(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQueryQuestsCompletedResponse(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestPoiQueryResponse(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestQueryResponse(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestgiverQuestList(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestgiverQuestDetails(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestgiverRequestItems(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgQuestgiverOfferReward(message) => Ok(Some(message.encode_body()?)),
            _ => Ok(None),
        }
    }

    fn encode_auction_body(&self) -> Result<Option<Vec<u8>>, ServerPayloadError> {
        match self {
            Self::SmsgAuctionHello(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgAuctionCommandResult(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgAuctionListResult(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgAuctionOwnerListResult(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgAuctionBidderNotification(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgAuctionOwnerNotification(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgAuctionBidderListResult(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgAuctionRemovedNotification(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgAuctionListPendingSales(message) => Ok(Some(message.encode_body()?)),
            _ => Ok(None),
        }
    }

    fn encode_loot_body(&self) -> Result<Option<Vec<u8>>, ServerPayloadError> {
        match self {
            Self::SmsgLootResponse(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgLootReleaseResponse(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgLootRemoved(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgLootMoneyNotify(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgLootItemNotify(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgLootClearMoney(message) => Ok(Some(message.encode_body()?)),
            Self::RandomRollServer(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgLootAllPassed(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgLootRollWon(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgLootStartRoll(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgLootRoll(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgLootMasterList(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgLootList(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgLootSlotChanged(message) => Ok(Some(message.encode_body()?)),
            _ => Ok(None),
        }
    }

    fn encode_vendor_body(&self) -> Result<Option<Vec<u8>>, ServerPayloadError> {
        match self {
            Self::SmsgListInventory(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSellItem(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgBuyItem(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgTrainerList(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgTrainerBuySucceeded(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgTrainerBuyFailed(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgShowBank(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgBuyBankSlotResult(message) => Ok(Some(message.encode_body()?)),
            _ => Ok(None),
        }
    }

    fn encode_inventory_body(&self) -> Result<Option<Vec<u8>>, ServerPayloadError> {
        match self {
            Self::SmsgReadItemOk(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgReadItemFailed(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgItemCooldown(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgInventoryChangeFailure(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgOpenContainer(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgEquipmentSetSaved(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgItemPushResult(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgBuyFailed(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgItemTimeUpdate(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgItemEnchantTimeUpdate(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgItemRefundInfoResponse(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgItemRefundResult(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgEquipmentSetList(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgEquipmentSetUseResult(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSocketGemsResult(message) => Ok(Some(message.encode_body()?)),
            _ => Ok(None),
        }
    }

    fn encode_spellbook_body(&self) -> Result<Option<Vec<u8>>, ServerPayloadError> {
        match self {
            Self::SmsgInitialSpells(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSetProficiency(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgLearnedSpell(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSupercededSpell(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgRemovedSpell(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgTalentWipeConfirm(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgInspectTalent(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSendUnlearnSpells(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgTalentsInfo(message) => Ok(Some(message.encode_body()?)),
            _ => Ok(None),
        }
    }

    fn encode_spell_state_body(&self) -> Result<Option<Vec<u8>>, ServerPayloadError> {
        match self {
            Self::SmsgCooldownEvent(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgBreakTarget(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgFishNotHooked(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgFishEscaped(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgPauseMirrorTimer(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgStopMirrorTimer(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgClearFarSightImmediate(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgPlaySpellVisual(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgPlaySpellImpact(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSetFlatSpellModifier(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSetPctSpellModifier(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSpellBreakLog(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgStartMirrorTimer(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgClearCooldown(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgCancelAutoRepeat(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSummonRequest(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgFeignDeathResisted(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgPlayerSkinned(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgUpdateComboPoints(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgClearTarget(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgMirrorimageData(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgTotemCreated(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgHealthUpdate(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgPowerUpdate(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgConvertRune(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgResyncRunes(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgAddRunePower(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgModifyCooldown(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgAuraUpdate(message) => Ok(Some(message.encode_body()?)),
            _ => Ok(None),
        }
    }

    fn encode_combat_log_body(&self) -> Result<Option<Vec<u8>>, ServerPayloadError> {
        match self {
            Self::SmsgDispelFailed(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSpellHealLog(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSpellEnergizeLog(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgEnchantmentLog(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgPartyKillLog(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSpellDamageShield(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSpellInstakillLog(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSpellOrDamageImmune(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgCombatEventFailed(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSpellDispelLog(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSpellStealLog(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgHighestThreatUpdate(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgThreatUpdate(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgThreatRemove(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgThreatClear(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSpellLogMiss(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSpellLogExecute(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgPeriodicAuraLog(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgSpellNonMeleeDamageLog(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgDamageCalcLog(message) => Ok(Some(message.encode_body()?)),
            Self::SmsgCombatLogMultiple(message) => Ok(Some(message.encode_body()?)),
            _ => Ok(None),
        }
    }
}

fn encode_compressed_update_object_body(
    message: &SmsgUpdateObject,
    compression_level: ZlibCompressionLevel,
) -> Result<Vec<u8>, ServerPayloadError> {
    let update_body = message.encode_body()?;
    Ok(CompressedUpdateObject::new(update_body)?.encode_body(compression_level)?)
}

fn decode_contextual_owner_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    if let Some(payload) = decode_presentation_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_object_update_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_movement_control_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_monster_movement_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_taxi_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_vehicle_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_combat_control_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_death_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_spell_cast_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_spell_state_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_group_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_gossip_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_quest_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_auction_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_loot_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_vendor_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_inventory_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_spellbook_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    if let Some(payload) = decode_combat_log_from_reader(opcode, reader)? {
        return Ok(Some(payload));
    }
    Ok(None)
}

fn decode_calendar_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgCalendarSendCalendar::OPCODE => Some(ServerWorldPayload::SmsgCalendarSendCalendar(
            SmsgCalendarSendCalendar::decode_from_reader(reader)?,
        )),
        SmsgCalendarSendEvent::OPCODE => Some(ServerWorldPayload::SmsgCalendarSendEvent(
            SmsgCalendarSendEvent::decode_from_reader(reader)?,
        )),
        SmsgCalendarFilterGuild::OPCODE => Some(ServerWorldPayload::SmsgCalendarFilterGuild(
            SmsgCalendarFilterGuild::decode_from_reader(reader)?,
        )),
        SmsgCalendarArenaTeam::OPCODE => Some(ServerWorldPayload::SmsgCalendarArenaTeam(
            SmsgCalendarArenaTeam::decode_from_reader(reader)?,
        )),
        SmsgCalendarEventInvite::OPCODE => Some(ServerWorldPayload::SmsgCalendarEventInvite(
            SmsgCalendarEventInvite::decode_from_reader(reader)?,
        )),
        SmsgCalendarEventInviteRemoved::OPCODE => {
            Some(ServerWorldPayload::SmsgCalendarEventInviteRemoved(
                SmsgCalendarEventInviteRemoved::decode_from_reader(reader)?,
            ))
        }
        SmsgCalendarEventStatus::OPCODE => Some(ServerWorldPayload::SmsgCalendarEventStatus(
            SmsgCalendarEventStatus::decode_from_reader(reader)?,
        )),
        SmsgCalendarCommandResult::OPCODE => Some(ServerWorldPayload::SmsgCalendarCommandResult(
            SmsgCalendarCommandResult::decode_from_reader(reader)?,
        )),
        SmsgCalendarRaidLockoutAdded::OPCODE => {
            Some(ServerWorldPayload::SmsgCalendarRaidLockoutAdded(
                SmsgCalendarRaidLockoutAdded::decode_body(reader.take(24)?)?,
            ))
        }
        SmsgCalendarRaidLockoutRemoved::OPCODE => {
            Some(ServerWorldPayload::SmsgCalendarRaidLockoutRemoved(
                SmsgCalendarRaidLockoutRemoved::decode_from_reader(reader)?,
            ))
        }
        SmsgCalendarEventInviteAlert::OPCODE => {
            Some(ServerWorldPayload::SmsgCalendarEventInviteAlert(
                SmsgCalendarEventInviteAlert::decode_from_reader(reader)?,
            ))
        }
        SmsgCalendarEventInviteRemovedAlert::OPCODE => {
            Some(ServerWorldPayload::SmsgCalendarEventInviteRemovedAlert(
                SmsgCalendarEventInviteRemovedAlert::decode_body(reader.take(17)?)?,
            ))
        }
        SmsgCalendarEventInviteStatusAlert::OPCODE => {
            Some(ServerWorldPayload::SmsgCalendarEventInviteStatusAlert(
                SmsgCalendarEventInviteStatusAlert::decode_body(reader.take(17)?)?,
            ))
        }
        SmsgCalendarEventRemovedAlert::OPCODE => {
            Some(ServerWorldPayload::SmsgCalendarEventRemovedAlert(
                SmsgCalendarEventRemovedAlert::decode_body(reader.take(13)?)?,
            ))
        }
        SmsgCalendarEventUpdatedAlert::OPCODE => {
            Some(ServerWorldPayload::SmsgCalendarEventUpdatedAlert(
                SmsgCalendarEventUpdatedAlert::decode_from_reader(reader)?,
            ))
        }
        SmsgCalendarEventModeratorStatusAlert::OPCODE => {
            Some(ServerWorldPayload::SmsgCalendarEventModeratorStatusAlert(
                SmsgCalendarEventModeratorStatusAlert::decode_from_reader(reader)?,
            ))
        }
        SmsgCalendarSendNumPending::OPCODE => Some(ServerWorldPayload::SmsgCalendarSendNumPending(
            SmsgCalendarSendNumPending::decode_body(reader.take(4)?)?,
        )),
        SmsgCalendarEventInviteNotes::OPCODE => {
            Some(ServerWorldPayload::SmsgCalendarEventInviteNotes(
                SmsgCalendarEventInviteNotes::decode_from_reader(reader)?,
            ))
        }
        SmsgCalendarEventInviteNotesAlert::OPCODE => {
            Some(ServerWorldPayload::SmsgCalendarEventInviteNotesAlert(
                SmsgCalendarEventInviteNotesAlert::decode_from_reader(reader)?,
            ))
        }
        SmsgCalendarRaidLockoutUpdated::OPCODE => {
            Some(ServerWorldPayload::SmsgCalendarRaidLockoutUpdated(
                SmsgCalendarRaidLockoutUpdated::decode_body(reader.take(20)?)?,
            ))
        }
        SmsgCalendarClearPendingAction::OPCODE => {
            Some(ServerWorldPayload::SmsgCalendarClearPendingAction(
                SmsgCalendarClearPendingAction::decode_body(reader.take(0)?)?,
            ))
        }
        _ => None,
    };
    Ok(payload)
}

fn decode_group_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgGroupDestroyed::OPCODE => Some(ServerWorldPayload::SmsgGroupDestroyed(
            SmsgGroupDestroyed::decode_from_reader(reader),
        )),
        SmsgGroupUninvite::OPCODE => Some(ServerWorldPayload::SmsgGroupUninvite(
            SmsgGroupUninvite::decode_from_reader(reader),
        )),
        SmsgRaidReadyCheckFinished::OPCODE => Some(ServerWorldPayload::SmsgRaidReadyCheckFinished(
            SmsgRaidReadyCheckFinished::decode_from_reader(reader),
        )),
        SmsgRaidReadyCheckError::OPCODE => Some(ServerWorldPayload::SmsgRaidReadyCheckError(
            SmsgRaidReadyCheckError::decode_from_reader(reader),
        )),
        SmsgGroupActionThrottled::OPCODE => Some(ServerWorldPayload::SmsgGroupActionThrottled(
            SmsgGroupActionThrottled::decode_from_reader(reader),
        )),
        SmsgResetFailedNotify::OPCODE => Some(ServerWorldPayload::SmsgResetFailedNotify(
            SmsgResetFailedNotify::decode_from_reader(reader),
        )),
        SmsgRaidGroupOnly::OPCODE => Some(ServerWorldPayload::SmsgRaidGroupOnly(
            SmsgRaidGroupOnly::decode_from_reader(reader)?,
        )),
        SmsgInstanceSaveCreated::OPCODE => Some(ServerWorldPayload::SmsgInstanceSaveCreated(
            SmsgInstanceSaveCreated::decode_from_reader(reader)?,
        )),
        SmsgInstanceReset::OPCODE => Some(ServerWorldPayload::SmsgInstanceReset(
            SmsgInstanceReset::decode_from_reader(reader)?,
        )),
        SmsgInstanceResetFailed::OPCODE => Some(ServerWorldPayload::SmsgInstanceResetFailed(
            SmsgInstanceResetFailed::decode_from_reader(reader)?,
        )),
        SmsgUpdateLastInstance::OPCODE => Some(ServerWorldPayload::SmsgUpdateLastInstance(
            SmsgUpdateLastInstance::decode_from_reader(reader)?,
        )),
        SmsgUpdateInstanceOwnership::OPCODE => {
            Some(ServerWorldPayload::SmsgUpdateInstanceOwnership(
                SmsgUpdateInstanceOwnership::decode_from_reader(reader)?,
            ))
        }
        SmsgInstanceDifficulty::OPCODE => Some(ServerWorldPayload::SmsgInstanceDifficulty(
            SmsgInstanceDifficulty::decode_from_reader(reader)?,
        )),
        SmsgSetPhaseShift::OPCODE => Some(ServerWorldPayload::SmsgSetPhaseShift(
            SmsgSetPhaseShift::decode_from_reader(reader)?,
        )),
        SmsgNotifyPartySquelch::OPCODE => Some(ServerWorldPayload::SmsgNotifyPartySquelch(
            SmsgNotifyPartySquelch::decode_from_reader(reader)?,
        )),
        SmsgEchoPartySquelch::OPCODE => Some(ServerWorldPayload::SmsgEchoPartySquelch(
            SmsgEchoPartySquelch::decode_from_reader(reader)?,
        )),
        SmsgGroupCancel::OPCODE => Some(ServerWorldPayload::SmsgGroupCancel(
            SmsgGroupCancel::decode_from_reader(reader)?,
        )),
        SmsgGroupDecline::OPCODE => Some(ServerWorldPayload::SmsgGroupDecline(
            SmsgGroupDecline::decode_from_reader(reader)?,
        )),
        SmsgGroupSetLeader::OPCODE => Some(ServerWorldPayload::SmsgGroupSetLeader(
            SmsgGroupSetLeader::decode_from_reader(reader)?,
        )),
        SmsgMinimapPing::OPCODE => Some(ServerWorldPayload::SmsgMinimapPing(
            SmsgMinimapPing::decode_from_reader(reader)?,
        )),
        SmsgRealGroupUpdate::OPCODE => Some(ServerWorldPayload::SmsgRealGroupUpdate(
            SmsgRealGroupUpdate::decode_from_reader(reader)?,
        )),
        SmsgRaidReadyCheck::OPCODE => Some(ServerWorldPayload::SmsgRaidReadyCheck(
            SmsgRaidReadyCheck::decode_from_reader(reader)?,
        )),
        SmsgSetRaidDifficulty::OPCODE => Some(ServerWorldPayload::SmsgSetRaidDifficulty(
            SmsgSetRaidDifficulty::decode_from_reader(reader)?,
        )),
        SmsgPartyCommandResult::OPCODE => Some(ServerWorldPayload::SmsgPartyCommandResult(
            SmsgPartyCommandResult::decode_from_reader(reader)?,
        )),
        SmsgGroupJoinedBattleground::OPCODE => {
            Some(ServerWorldPayload::SmsgGroupJoinedBattleground(
                SmsgGroupJoinedBattleground::decode_from_reader(reader)?,
            ))
        }
        SmsgRaidInstanceInfo::OPCODE => Some(ServerWorldPayload::SmsgRaidInstanceInfo(
            SmsgRaidInstanceInfo::decode_from_reader(reader)?,
        )),
        SmsgRaidInstanceMessage::OPCODE => Some(ServerWorldPayload::SmsgRaidInstanceMessage(
            SmsgRaidInstanceMessage::decode_from_reader(reader)?,
        )),
        _ => return decode_group_extended_from_reader(opcode, reader),
    };
    Ok(payload)
}

fn decode_group_extended_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgGroupInvite::OPCODE => Some(ServerWorldPayload::SmsgGroupInvite(
            SmsgGroupInvite::decode_from_reader(reader)?,
        )),
        SmsgGroupList::OPCODE => Some(ServerWorldPayload::SmsgGroupList(
            SmsgGroupList::decode_from_reader(reader)?,
        )),
        SmsgPartyMemberStats::OPCODE => Some(ServerWorldPayload::SmsgPartyMemberStats(
            SmsgPartyMemberStats::decode_from_reader(reader)?,
        )),
        SmsgPartyMemberStatsFull::OPCODE => Some(ServerWorldPayload::SmsgPartyMemberStatsFull(
            SmsgPartyMemberStatsFull::decode_from_reader(reader)?,
        )),
        SmsgUpdateInstanceEncounterUnit::OPCODE => {
            Some(ServerWorldPayload::SmsgUpdateInstanceEncounterUnit(
                SmsgUpdateInstanceEncounterUnit::decode_from_reader(reader)?,
            ))
        }
        _ => None,
    };
    Ok(payload)
}

fn decode_gossip_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgGossipMessage::OPCODE => Some(ServerWorldPayload::SmsgGossipMessage(
            SmsgGossipMessage::decode_from_reader(reader)?,
        )),
        SmsgGossipComplete::OPCODE => Some(ServerWorldPayload::SmsgGossipComplete(
            SmsgGossipComplete::decode_from_reader(reader),
        )),
        SmsgNpcTextUpdate::OPCODE => Some(ServerWorldPayload::SmsgNpcTextUpdate(
            SmsgNpcTextUpdate::decode_from_reader(reader)?,
        )),
        SmsgGossipPoi::OPCODE => Some(ServerWorldPayload::SmsgGossipPoi(
            SmsgGossipPoi::decode_from_reader(reader)?,
        )),
        _ => None,
    };
    Ok(payload)
}

fn decode_quest_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgQuestgiverStatus::OPCODE => Some(ServerWorldPayload::SmsgQuestgiverStatus(
            SmsgQuestgiverStatus::decode_from_reader(reader)?,
        )),
        SmsgQuestgiverQuestInvalid::OPCODE => Some(ServerWorldPayload::SmsgQuestgiverQuestInvalid(
            SmsgQuestgiverQuestInvalid::decode_from_reader(reader)?,
        )),
        SmsgQuestgiverQuestComplete::OPCODE => {
            Some(ServerWorldPayload::SmsgQuestgiverQuestComplete(
                SmsgQuestgiverQuestComplete::decode_from_reader(reader)?,
            ))
        }
        SmsgQuestgiverQuestFailed::OPCODE => Some(ServerWorldPayload::SmsgQuestgiverQuestFailed(
            SmsgQuestgiverQuestFailed::decode_from_reader(reader)?,
        )),
        SmsgQuestLogFull::OPCODE => Some(ServerWorldPayload::SmsgQuestLogFull(
            SmsgQuestLogFull::decode_from_reader(reader),
        )),
        SmsgQuestUpdateFailed::OPCODE => Some(ServerWorldPayload::SmsgQuestUpdateFailed(
            SmsgQuestUpdateFailed::decode_from_reader(reader)?,
        )),
        SmsgQuestUpdateFailedTimer::OPCODE => Some(ServerWorldPayload::SmsgQuestUpdateFailedTimer(
            SmsgQuestUpdateFailedTimer::decode_from_reader(reader)?,
        )),
        SmsgQuestUpdateComplete::OPCODE => Some(ServerWorldPayload::SmsgQuestUpdateComplete(
            SmsgQuestUpdateComplete::decode_from_reader(reader)?,
        )),
        SmsgQuestUpdateAddKill::OPCODE => Some(ServerWorldPayload::SmsgQuestUpdateAddKill(
            SmsgQuestUpdateAddKill::decode_from_reader(reader)?,
        )),
        SmsgQuestUpdateAddPvpKill::OPCODE => Some(ServerWorldPayload::SmsgQuestUpdateAddPvpKill(
            SmsgQuestUpdateAddPvpKill::decode_from_reader(reader)?,
        )),
        SmsgQuestPushResult::OPCODE => Some(ServerWorldPayload::SmsgQuestPushResult(
            SmsgQuestPushResult::decode_from_reader(reader)?,
        )),
        SmsgQuestForceRemove::OPCODE => Some(ServerWorldPayload::SmsgQuestForceRemove(
            SmsgQuestForceRemove::decode_from_reader(reader)?,
        )),
        SmsgQuestgiverStatusMultiple::OPCODE => {
            Some(ServerWorldPayload::SmsgQuestgiverStatusMultiple(
                SmsgQuestgiverStatusMultiple::decode_from_reader(reader)?,
            ))
        }
        SmsgQuestConfirmAccept::OPCODE => Some(ServerWorldPayload::SmsgQuestConfirmAccept(
            SmsgQuestConfirmAccept::decode_from_reader(reader)?,
        )),
        SmsgQueryQuestsCompletedResponse::OPCODE => {
            Some(ServerWorldPayload::SmsgQueryQuestsCompletedResponse(
                SmsgQueryQuestsCompletedResponse::decode_from_reader(reader)?,
            ))
        }
        SmsgQuestPoiQueryResponse::OPCODE => Some(ServerWorldPayload::SmsgQuestPoiQueryResponse(
            SmsgQuestPoiQueryResponse::decode_from_reader(reader)?,
        )),
        SmsgQuestQueryResponse::OPCODE => Some(ServerWorldPayload::SmsgQuestQueryResponse(
            SmsgQuestQueryResponse::decode_from_reader(reader)?,
        )),
        SmsgQuestgiverQuestList::OPCODE => Some(ServerWorldPayload::SmsgQuestgiverQuestList(
            SmsgQuestgiverQuestList::decode_from_reader(reader)?,
        )),
        SmsgQuestgiverQuestDetails::OPCODE => Some(ServerWorldPayload::SmsgQuestgiverQuestDetails(
            SmsgQuestgiverQuestDetails::decode_from_reader(reader)?,
        )),
        SmsgQuestgiverRequestItems::OPCODE => Some(ServerWorldPayload::SmsgQuestgiverRequestItems(
            SmsgQuestgiverRequestItems::decode_from_reader(reader)?,
        )),
        SmsgQuestgiverOfferReward::OPCODE => Some(ServerWorldPayload::SmsgQuestgiverOfferReward(
            SmsgQuestgiverOfferReward::decode_from_reader(reader)?,
        )),
        _ => None,
    };
    Ok(payload)
}

fn decode_auction_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgAuctionHello::OPCODE => Some(ServerWorldPayload::SmsgAuctionHello(
            SmsgAuctionHello::decode_from_reader(reader)?,
        )),
        SmsgAuctionCommandResult::OPCODE => Some(ServerWorldPayload::SmsgAuctionCommandResult(
            SmsgAuctionCommandResult::decode_from_reader(reader)?,
        )),
        SmsgAuctionListResult::OPCODE => Some(ServerWorldPayload::SmsgAuctionListResult(
            SmsgAuctionListResult::decode_from_reader(reader)?,
        )),
        SmsgAuctionOwnerListResult::OPCODE => Some(ServerWorldPayload::SmsgAuctionOwnerListResult(
            SmsgAuctionOwnerListResult::decode_from_reader(reader)?,
        )),
        SmsgAuctionBidderNotification::OPCODE => {
            Some(ServerWorldPayload::SmsgAuctionBidderNotification(
                SmsgAuctionBidderNotification::decode_from_reader(reader)?,
            ))
        }
        SmsgAuctionOwnerNotification::OPCODE => {
            Some(ServerWorldPayload::SmsgAuctionOwnerNotification(
                SmsgAuctionOwnerNotification::decode_from_reader(reader)?,
            ))
        }
        SmsgAuctionBidderListResult::OPCODE => {
            Some(ServerWorldPayload::SmsgAuctionBidderListResult(
                SmsgAuctionBidderListResult::decode_from_reader(reader)?,
            ))
        }
        SmsgAuctionRemovedNotification::OPCODE => {
            Some(ServerWorldPayload::SmsgAuctionRemovedNotification(
                SmsgAuctionRemovedNotification::decode_from_reader(reader)?,
            ))
        }
        SmsgAuctionListPendingSales::OPCODE => {
            Some(ServerWorldPayload::SmsgAuctionListPendingSales(
                SmsgAuctionListPendingSales::decode_from_reader(reader)?,
            ))
        }
        _ => None,
    };
    Ok(payload)
}

fn decode_loot_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgLootResponse::OPCODE => Some(ServerWorldPayload::SmsgLootResponse(
            SmsgLootResponse::decode_from_reader(reader)?,
        )),
        SmsgLootReleaseResponse::OPCODE => Some(ServerWorldPayload::SmsgLootReleaseResponse(
            SmsgLootReleaseResponse::decode_from_reader(reader)?,
        )),
        SmsgLootRemoved::OPCODE => Some(ServerWorldPayload::SmsgLootRemoved(
            SmsgLootRemoved::decode_from_reader(reader)?,
        )),
        SmsgLootMoneyNotify::OPCODE => Some(ServerWorldPayload::SmsgLootMoneyNotify(
            SmsgLootMoneyNotify::decode_from_reader(reader)?,
        )),
        SmsgLootItemNotify::OPCODE => Some(ServerWorldPayload::SmsgLootItemNotify(
            SmsgLootItemNotify::decode_from_reader(reader)?,
        )),
        SmsgLootClearMoney::OPCODE => Some(ServerWorldPayload::SmsgLootClearMoney(
            SmsgLootClearMoney::decode_from_reader(reader),
        )),
        MsgRandomRollServer::OPCODE => Some(ServerWorldPayload::RandomRollServer(
            MsgRandomRollServer::decode_from_reader(reader)?,
        )),
        SmsgLootAllPassed::OPCODE => Some(ServerWorldPayload::SmsgLootAllPassed(
            SmsgLootAllPassed::decode_from_reader(reader)?,
        )),
        SmsgLootRollWon::OPCODE => Some(ServerWorldPayload::SmsgLootRollWon(
            SmsgLootRollWon::decode_from_reader(reader)?,
        )),
        SmsgLootStartRoll::OPCODE => Some(ServerWorldPayload::SmsgLootStartRoll(
            SmsgLootStartRoll::decode_from_reader(reader)?,
        )),
        SmsgLootRoll::OPCODE => Some(ServerWorldPayload::SmsgLootRoll(
            SmsgLootRoll::decode_from_reader(reader)?,
        )),
        SmsgLootMasterList::OPCODE => Some(ServerWorldPayload::SmsgLootMasterList(
            SmsgLootMasterList::decode_from_reader(reader)?,
        )),
        SmsgLootList::OPCODE => Some(ServerWorldPayload::SmsgLootList(
            SmsgLootList::decode_from_reader(reader)?,
        )),
        SmsgLootSlotChanged::OPCODE => Some(ServerWorldPayload::SmsgLootSlotChanged(
            SmsgLootSlotChanged::decode_from_reader(reader)?,
        )),
        _ => None,
    };
    Ok(payload)
}

fn decode_vendor_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgListInventory::OPCODE => Some(ServerWorldPayload::SmsgListInventory(
            SmsgListInventory::decode_from_reader(reader)?,
        )),
        SmsgSellItem::OPCODE => Some(ServerWorldPayload::SmsgSellItem(
            SmsgSellItem::decode_from_reader(reader)?,
        )),
        SmsgBuyItem::OPCODE => Some(ServerWorldPayload::SmsgBuyItem(
            SmsgBuyItem::decode_from_reader(reader)?,
        )),
        SmsgTrainerList::OPCODE => Some(ServerWorldPayload::SmsgTrainerList(
            SmsgTrainerList::decode_from_reader(reader)?,
        )),
        SmsgTrainerBuySucceeded::OPCODE => Some(ServerWorldPayload::SmsgTrainerBuySucceeded(
            SmsgTrainerBuySucceeded::decode_from_reader(reader)?,
        )),
        SmsgTrainerBuyFailed::OPCODE => Some(ServerWorldPayload::SmsgTrainerBuyFailed(
            SmsgTrainerBuyFailed::decode_from_reader(reader)?,
        )),
        SmsgShowBank::OPCODE => Some(ServerWorldPayload::SmsgShowBank(
            SmsgShowBank::decode_from_reader(reader)?,
        )),
        SmsgBuyBankSlotResult::OPCODE => Some(ServerWorldPayload::SmsgBuyBankSlotResult(
            SmsgBuyBankSlotResult::decode_from_reader(reader)?,
        )),
        _ => None,
    };
    Ok(payload)
}

fn decode_inventory_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgReadItemOk::OPCODE => Some(ServerWorldPayload::SmsgReadItemOk(
            SmsgReadItemOk::decode_from_reader(reader)?,
        )),
        SmsgReadItemFailed::OPCODE => Some(ServerWorldPayload::SmsgReadItemFailed(
            SmsgReadItemFailed::decode_from_reader(reader)?,
        )),
        SmsgItemCooldown::OPCODE => Some(ServerWorldPayload::SmsgItemCooldown(
            SmsgItemCooldown::decode_from_reader(reader)?,
        )),
        SmsgInventoryChangeFailure::OPCODE => Some(ServerWorldPayload::SmsgInventoryChangeFailure(
            SmsgInventoryChangeFailure::decode_from_reader(reader)?,
        )),
        SmsgOpenContainer::OPCODE => Some(ServerWorldPayload::SmsgOpenContainer(
            SmsgOpenContainer::decode_from_reader(reader)?,
        )),
        SmsgEquipmentSetSaved::OPCODE => Some(ServerWorldPayload::SmsgEquipmentSetSaved(
            SmsgEquipmentSetSaved::decode_from_reader(reader)?,
        )),
        SmsgItemPushResult::OPCODE => Some(ServerWorldPayload::SmsgItemPushResult(
            SmsgItemPushResult::decode_from_reader(reader)?,
        )),
        SmsgBuyFailed::OPCODE => Some(ServerWorldPayload::SmsgBuyFailed(
            SmsgBuyFailed::decode_from_reader(reader)?,
        )),
        SmsgItemTimeUpdate::OPCODE => Some(ServerWorldPayload::SmsgItemTimeUpdate(
            SmsgItemTimeUpdate::decode_from_reader(reader)?,
        )),
        SmsgItemEnchantTimeUpdate::OPCODE => Some(ServerWorldPayload::SmsgItemEnchantTimeUpdate(
            SmsgItemEnchantTimeUpdate::decode_from_reader(reader)?,
        )),
        SmsgItemRefundInfoResponse::OPCODE => Some(ServerWorldPayload::SmsgItemRefundInfoResponse(
            SmsgItemRefundInfoResponse::decode_from_reader(reader)?,
        )),
        SmsgItemRefundResult::OPCODE => Some(ServerWorldPayload::SmsgItemRefundResult(
            SmsgItemRefundResult::decode_from_reader(reader)?,
        )),
        SmsgEquipmentSetList::OPCODE => Some(ServerWorldPayload::SmsgEquipmentSetList(
            SmsgEquipmentSetList::decode_from_reader(reader)?,
        )),
        SmsgEquipmentSetUseResult::OPCODE => Some(ServerWorldPayload::SmsgEquipmentSetUseResult(
            SmsgEquipmentSetUseResult::decode_from_reader(reader)?,
        )),
        SmsgSocketGemsResult::OPCODE => Some(ServerWorldPayload::SmsgSocketGemsResult(
            SmsgSocketGemsResult::decode_from_reader(reader)?,
        )),
        _ => None,
    };
    Ok(payload)
}

fn decode_spellbook_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgInitialSpells::OPCODE => Some(ServerWorldPayload::SmsgInitialSpells(
            SmsgInitialSpells::decode_from_reader(reader)?,
        )),
        SmsgSetProficiency::OPCODE => Some(ServerWorldPayload::SmsgSetProficiency(
            SmsgSetProficiency::decode_from_reader(reader)?,
        )),
        SmsgLearnedSpell::OPCODE => Some(ServerWorldPayload::SmsgLearnedSpell(
            SmsgLearnedSpell::decode_from_reader(reader)?,
        )),
        SmsgSupercededSpell::OPCODE => Some(ServerWorldPayload::SmsgSupercededSpell(
            SmsgSupercededSpell::decode_from_reader(reader)?,
        )),
        SmsgRemovedSpell::OPCODE => Some(ServerWorldPayload::SmsgRemovedSpell(
            SmsgRemovedSpell::decode_from_reader(reader)?,
        )),
        SmsgTalentWipeConfirmServer::OPCODE => Some(ServerWorldPayload::SmsgTalentWipeConfirm(
            SmsgTalentWipeConfirmServer::decode_from_reader(reader)?,
        )),
        SmsgInspectTalent::OPCODE => Some(ServerWorldPayload::SmsgInspectTalent(
            SmsgInspectTalent::decode_from_reader(reader)?,
        )),
        SmsgSendUnlearnSpells::OPCODE => Some(ServerWorldPayload::SmsgSendUnlearnSpells(
            SmsgSendUnlearnSpells::decode_from_reader(reader)?,
        )),
        SmsgTalentsInfo::OPCODE => Some(ServerWorldPayload::SmsgTalentsInfo(
            SmsgTalentsInfo::decode_from_reader(reader)?,
        )),
        _ => None,
    };
    Ok(payload)
}

fn decode_death_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgCorpseReclaimDelay::OPCODE => Some(ServerWorldPayload::SmsgCorpseReclaimDelay(
            SmsgCorpseReclaimDelay::decode_from_reader(reader)?,
        )),
        SmsgForcedDeathUpdate::OPCODE => Some(ServerWorldPayload::SmsgForcedDeathUpdate(
            SmsgForcedDeathUpdate::decode_from_reader(reader),
        )),
        SmsgPreResurrect::OPCODE => Some(ServerWorldPayload::SmsgPreResurrect(
            SmsgPreResurrect::decode_from_reader(reader)?,
        )),
        SmsgDeathReleaseLoc::OPCODE => Some(ServerWorldPayload::SmsgDeathReleaseLoc(
            SmsgDeathReleaseLoc::decode_from_reader(reader)?,
        )),
        SmsgResurrectFailed::OPCODE => Some(ServerWorldPayload::SmsgResurrectFailed(
            SmsgResurrectFailed::decode_from_reader(reader),
        )),
        SmsgResurrectRequest::OPCODE => Some(ServerWorldPayload::SmsgResurrectRequest(
            SmsgResurrectRequest::decode_from_reader(reader)?,
        )),
        SmsgSpiritHealerConfirm::OPCODE => Some(ServerWorldPayload::SmsgSpiritHealerConfirm(
            SmsgSpiritHealerConfirm::decode_from_reader(reader)?,
        )),
        SmsgPlayerBindError::OPCODE => Some(ServerWorldPayload::SmsgPlayerBindError(
            SmsgPlayerBindError::decode_from_reader(reader),
        )),
        SmsgCorpseNotInInstance::OPCODE => Some(ServerWorldPayload::SmsgCorpseNotInInstance(
            SmsgCorpseNotInInstance::decode_from_reader(reader),
        )),
        _ => None,
    };
    Ok(payload)
}

fn decode_spell_cast_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgSpellStart::OPCODE => Some(ServerWorldPayload::SmsgSpellStart(
            SmsgSpellStart::decode_from_reader(reader)?,
        )),
        SmsgSpellGo::OPCODE => Some(ServerWorldPayload::SmsgSpellGo(
            SmsgSpellGo::decode_from_reader(reader)?,
        )),
        SmsgSpellFailure::OPCODE => Some(ServerWorldPayload::SmsgSpellFailure(
            SmsgSpellFailure::decode_from_reader(reader)?,
        )),
        SmsgChannelStart::OPCODE => Some(ServerWorldPayload::SmsgChannelStart(
            SmsgChannelStart::decode_from_reader(reader)?,
        )),
        SmsgChannelUpdate::OPCODE => Some(ServerWorldPayload::SmsgChannelUpdate(
            SmsgChannelUpdate::decode_from_reader(reader)?,
        )),
        SmsgResumeCastBar::OPCODE => Some(ServerWorldPayload::SmsgResumeCastBar(
            SmsgResumeCastBar::decode_from_reader(reader)?,
        )),
        SmsgSpellDelayed::OPCODE => Some(ServerWorldPayload::SmsgSpellDelayed(
            SmsgSpellDelayed::decode_from_reader(reader)?,
        )),
        SmsgSpellFailedOther::OPCODE => Some(ServerWorldPayload::SmsgSpellFailedOther(
            SmsgSpellFailedOther::decode_from_reader(reader)?,
        )),
        SmsgSpellUpdateChainTargets::OPCODE => {
            Some(ServerWorldPayload::SmsgSpellUpdateChainTargets(
                SmsgSpellUpdateChainTargets::decode_from_reader(reader)?,
            ))
        }
        SmsgNotifyDestLocSpellCast::OPCODE => Some(ServerWorldPayload::SmsgNotifyDestLocSpellCast(
            SmsgNotifyDestLocSpellCast::decode_from_reader(reader)?,
        )),
        SmsgSetProjectilePosition::OPCODE => Some(ServerWorldPayload::SmsgSetProjectilePosition(
            SmsgSetProjectilePosition::decode_from_reader(reader)?,
        )),
        _ => None,
    };
    Ok(payload)
}

fn decode_spell_state_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgCooldownEvent::OPCODE => Some(ServerWorldPayload::SmsgCooldownEvent(
            SmsgCooldownEvent::decode_from_reader(reader)?,
        )),
        SmsgBreakTarget::OPCODE => Some(ServerWorldPayload::SmsgBreakTarget(
            SmsgBreakTarget::decode_from_reader(reader)?,
        )),
        SmsgFishNotHooked::OPCODE => Some(ServerWorldPayload::SmsgFishNotHooked(
            SmsgFishNotHooked::decode_from_reader(reader),
        )),
        SmsgFishEscaped::OPCODE => Some(ServerWorldPayload::SmsgFishEscaped(
            SmsgFishEscaped::decode_from_reader(reader),
        )),
        SmsgPauseMirrorTimer::OPCODE => Some(ServerWorldPayload::SmsgPauseMirrorTimer(
            SmsgPauseMirrorTimer::decode_from_reader(reader)?,
        )),
        SmsgStopMirrorTimer::OPCODE => Some(ServerWorldPayload::SmsgStopMirrorTimer(
            SmsgStopMirrorTimer::decode_from_reader(reader)?,
        )),
        SmsgClearFarSightImmediate::OPCODE => Some(ServerWorldPayload::SmsgClearFarSightImmediate(
            SmsgClearFarSightImmediate::decode_from_reader(reader),
        )),
        SmsgPlaySpellVisual::OPCODE => Some(ServerWorldPayload::SmsgPlaySpellVisual(
            SmsgPlaySpellVisual::decode_from_reader(reader)?,
        )),
        SmsgPlaySpellImpact::OPCODE => Some(ServerWorldPayload::SmsgPlaySpellImpact(
            SmsgPlaySpellImpact::decode_from_reader(reader)?,
        )),
        SmsgSetFlatSpellModifier::OPCODE => Some(ServerWorldPayload::SmsgSetFlatSpellModifier(
            SmsgSetFlatSpellModifier::decode_from_reader(reader)?,
        )),
        SmsgSetPctSpellModifier::OPCODE => Some(ServerWorldPayload::SmsgSetPctSpellModifier(
            SmsgSetPctSpellModifier::decode_from_reader(reader)?,
        )),
        SmsgSpellBreakLog::OPCODE => Some(ServerWorldPayload::SmsgSpellBreakLog(
            SmsgSpellBreakLog::decode_from_reader(reader)?,
        )),
        SmsgStartMirrorTimer::OPCODE => Some(ServerWorldPayload::SmsgStartMirrorTimer(
            SmsgStartMirrorTimer::decode_from_reader(reader)?,
        )),
        SmsgClearCooldown::OPCODE => Some(ServerWorldPayload::SmsgClearCooldown(
            SmsgClearCooldown::decode_from_reader(reader)?,
        )),
        SmsgCancelAutoRepeat::OPCODE => Some(ServerWorldPayload::SmsgCancelAutoRepeat(
            SmsgCancelAutoRepeat::decode_from_reader(reader)?,
        )),
        SmsgSummonRequest::OPCODE => Some(ServerWorldPayload::SmsgSummonRequest(
            SmsgSummonRequest::decode_from_reader(reader)?,
        )),
        SmsgFeignDeathResisted::OPCODE => Some(ServerWorldPayload::SmsgFeignDeathResisted(
            SmsgFeignDeathResisted::decode_from_reader(reader),
        )),
        SmsgPlayerSkinned::OPCODE => Some(ServerWorldPayload::SmsgPlayerSkinned(
            SmsgPlayerSkinned::decode_from_reader(reader)?,
        )),
        SmsgUpdateComboPoints::OPCODE => Some(ServerWorldPayload::SmsgUpdateComboPoints(
            SmsgUpdateComboPoints::decode_from_reader(reader)?,
        )),
        SmsgClearTarget::OPCODE => Some(ServerWorldPayload::SmsgClearTarget(
            SmsgClearTarget::decode_from_reader(reader)?,
        )),
        SmsgMirrorimageData::OPCODE => Some(ServerWorldPayload::SmsgMirrorimageData(
            SmsgMirrorimageData::decode_from_reader(reader)?,
        )),
        SmsgTotemCreated::OPCODE => Some(ServerWorldPayload::SmsgTotemCreated(
            SmsgTotemCreated::decode_from_reader(reader)?,
        )),
        SmsgHealthUpdate::OPCODE => Some(ServerWorldPayload::SmsgHealthUpdate(
            SmsgHealthUpdate::decode_from_reader(reader)?,
        )),
        SmsgPowerUpdate::OPCODE => Some(ServerWorldPayload::SmsgPowerUpdate(
            SmsgPowerUpdate::decode_from_reader(reader)?,
        )),
        SmsgConvertRune::OPCODE => Some(ServerWorldPayload::SmsgConvertRune(
            SmsgConvertRune::decode_from_reader(reader)?,
        )),
        SmsgResyncRunes::OPCODE => Some(ServerWorldPayload::SmsgResyncRunes(
            SmsgResyncRunes::decode_from_reader(reader)?,
        )),
        SmsgAddRunePower::OPCODE => Some(ServerWorldPayload::SmsgAddRunePower(
            SmsgAddRunePower::decode_from_reader(reader)?,
        )),
        SmsgModifyCooldown::OPCODE => Some(ServerWorldPayload::SmsgModifyCooldown(
            SmsgModifyCooldown::decode_from_reader(reader)?,
        )),
        SmsgAuraUpdate::OPCODE => Some(ServerWorldPayload::SmsgAuraUpdate(
            SmsgAuraUpdate::decode_from_reader(reader)?,
        )),
        _ => None,
    };
    Ok(payload)
}

fn decode_combat_log_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgSpellHealLog::OPCODE => Some(ServerWorldPayload::SmsgSpellHealLog(
            SmsgSpellHealLog::decode_from_reader(reader)?,
        )),
        SmsgSpellEnergizeLog::OPCODE => Some(ServerWorldPayload::SmsgSpellEnergizeLog(
            SmsgSpellEnergizeLog::decode_from_reader(reader)?,
        )),
        SmsgEnchantmentLog::OPCODE => Some(ServerWorldPayload::SmsgEnchantmentLog(
            SmsgEnchantmentLog::decode_from_reader(reader)?,
        )),
        SmsgPartyKillLog::OPCODE => Some(ServerWorldPayload::SmsgPartyKillLog(
            SmsgPartyKillLog::decode_from_reader(reader)?,
        )),
        SmsgSpellDamageShield::OPCODE => Some(ServerWorldPayload::SmsgSpellDamageShield(
            SmsgSpellDamageShield::decode_from_reader(reader)?,
        )),
        SmsgSpellInstakillLog::OPCODE => Some(ServerWorldPayload::SmsgSpellInstakillLog(
            SmsgSpellInstakillLog::decode_from_reader(reader)?,
        )),
        SmsgSpellOrDamageImmune::OPCODE => Some(ServerWorldPayload::SmsgSpellOrDamageImmune(
            SmsgSpellOrDamageImmune::decode_from_reader(reader)?,
        )),
        SmsgCombatEventFailed::OPCODE => Some(ServerWorldPayload::SmsgCombatEventFailed(
            SmsgCombatEventFailed::decode_from_reader(reader)?,
        )),
        SmsgSpellDispelLog::OPCODE => Some(ServerWorldPayload::SmsgSpellDispelLog(
            SmsgSpellDispelLog::decode_from_reader(reader)?,
        )),
        SmsgSpellStealLog::OPCODE => Some(ServerWorldPayload::SmsgSpellStealLog(
            SmsgSpellStealLog::decode_from_reader(reader)?,
        )),
        SmsgHighestThreatUpdate::OPCODE => Some(ServerWorldPayload::SmsgHighestThreatUpdate(
            SmsgHighestThreatUpdate::decode_from_reader(reader)?,
        )),
        SmsgThreatUpdate::OPCODE => Some(ServerWorldPayload::SmsgThreatUpdate(
            SmsgThreatUpdate::decode_from_reader(reader)?,
        )),
        SmsgThreatRemove::OPCODE => Some(ServerWorldPayload::SmsgThreatRemove(
            SmsgThreatRemove::decode_from_reader(reader)?,
        )),
        SmsgThreatClear::OPCODE => Some(ServerWorldPayload::SmsgThreatClear(
            SmsgThreatClear::decode_from_reader(reader)?,
        )),
        SmsgSpellLogMiss::OPCODE => Some(ServerWorldPayload::SmsgSpellLogMiss(
            SmsgSpellLogMiss::decode_from_reader(reader)?,
        )),
        SmsgSpellLogExecute::OPCODE => Some(ServerWorldPayload::SmsgSpellLogExecute(
            SmsgSpellLogExecute::decode_from_reader(reader)?,
        )),
        SmsgPeriodicAuraLog::OPCODE => Some(ServerWorldPayload::SmsgPeriodicAuraLog(
            SmsgPeriodicAuraLog::decode_from_reader(reader)?,
        )),
        SmsgSpellNonMeleeDamageLog::OPCODE => Some(ServerWorldPayload::SmsgSpellNonMeleeDamageLog(
            SmsgSpellNonMeleeDamageLog::decode_from_reader(reader)?,
        )),
        SmsgDamageCalcLog::OPCODE => Some(ServerWorldPayload::SmsgDamageCalcLog(
            SmsgDamageCalcLog::decode_from_reader(reader)?,
        )),
        SmsgCombatLogMultiple::OPCODE => Some(ServerWorldPayload::SmsgCombatLogMultiple(
            SmsgCombatLogMultiple::decode_from_reader(reader)?,
        )),
        _ => None,
    };
    Ok(payload)
}

fn decode_query_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
    canonical_name: &'static str,
) -> Result<ServerWorldPayload, ServerPayloadError> {
    match opcode.value() {
        SmsgInstanceLockWarningQuery::OPCODE => {
            Ok(ServerWorldPayload::SmsgInstanceLockWarningQuery(
                SmsgInstanceLockWarningQuery::decode_from_reader(reader)?,
            ))
        }
        SmsgQueryTimeResponse::OPCODE => Ok(ServerWorldPayload::SmsgQueryTimeResponse(
            SmsgQueryTimeResponse::decode_from_reader(reader)?,
        )),
        SmsgCorpseQuery::OPCODE => Ok(ServerWorldPayload::SmsgCorpseQuery(
            SmsgCorpseQuery::decode_from_reader(reader)?,
        )),
        SmsgCorpseMapPositionQueryResponse::OPCODE => {
            Ok(ServerWorldPayload::SmsgCorpseMapPositionQueryResponse(
                SmsgCorpseMapPositionQueryResponse::decode_from_reader(reader)?,
            ))
        }
        SmsgWorldStateUiTimerUpdate::OPCODE => Ok(ServerWorldPayload::SmsgWorldStateUiTimerUpdate(
            SmsgWorldStateUiTimerUpdate::decode_from_reader(reader)?,
        )),
        SmsgPageTextQueryResponse::OPCODE => Ok(ServerWorldPayload::SmsgPageTextQueryResponse(
            SmsgPageTextQueryResponse::decode_from_reader(reader)?,
        )),
        SmsgNameQueryResponse::OPCODE => Ok(ServerWorldPayload::SmsgNameQueryResponse(
            SmsgNameQueryResponse::decode_from_reader(reader)?,
        )),
        SmsgItemNameQueryResponse::OPCODE => Ok(ServerWorldPayload::SmsgItemNameQueryResponse(
            SmsgItemNameQueryResponse::decode_from_reader(reader)?,
        )),
        SmsgItemTextQueryResponse::OPCODE => Ok(ServerWorldPayload::SmsgItemTextQueryResponse(
            SmsgItemTextQueryResponse::decode_from_reader(reader)?,
        )),
        SmsgGameobjectQueryResponse::OPCODE => Ok(ServerWorldPayload::SmsgGameobjectQueryResponse(
            SmsgGameobjectQueryResponse::decode_from_reader(reader)?,
        )),
        SmsgCreatureQueryResponse::OPCODE => Ok(ServerWorldPayload::SmsgCreatureQueryResponse(
            SmsgCreatureQueryResponse::decode_from_reader(reader)?,
        )),
        SmsgItemQuerySingleResponse::OPCODE => Ok(ServerWorldPayload::SmsgItemQuerySingleResponse(
            SmsgItemQuerySingleResponse::decode_from_reader(reader)?,
        )),
        SmsgInspectResultsUpdate::OPCODE => Ok(ServerWorldPayload::SmsgInspectResultsUpdate(
            SmsgInspectResultsUpdate::decode_from_reader(reader)?,
        )),
        SmsgItemQueryMultipleResponse::OPCODE => {
            Ok(ServerWorldPayload::SmsgItemQueryMultipleResponse(
                SmsgItemQueryMultipleResponse::decode_from_reader(reader)?,
            ))
        }
        _ => Err(ServerPayloadError::CodecNotRouted {
            opcode,
            canonical_name,
        }),
    }
}

fn decode_combat_control_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    match opcode.value() {
        SmsgAiReaction::OPCODE => Ok(Some(ServerWorldPayload::SmsgAiReaction(
            SmsgAiReaction::decode_body(reader.take(12)?)?,
        ))),
        SmsgAttackStart::OPCODE => Ok(Some(ServerWorldPayload::SmsgAttackStart(
            SmsgAttackStart::decode_body(reader.take(16)?)?,
        ))),
        SmsgAttackStop::OPCODE => Ok(Some(ServerWorldPayload::SmsgAttackStop(
            SmsgAttackStop::decode_from_reader(reader)?,
        ))),
        SmsgAttackSwingNotInRange::OPCODE => {
            Ok(Some(ServerWorldPayload::SmsgAttackSwingNotInRange(
                SmsgAttackSwingNotInRange::decode_body(reader.take(0)?)?,
            )))
        }
        SmsgAttackSwingBadFacing::OPCODE => Ok(Some(ServerWorldPayload::SmsgAttackSwingBadFacing(
            SmsgAttackSwingBadFacing::decode_body(reader.take(0)?)?,
        ))),
        SmsgAttackSwingDeadTarget::OPCODE => {
            Ok(Some(ServerWorldPayload::SmsgAttackSwingDeadTarget(
                SmsgAttackSwingDeadTarget::decode_body(reader.take(0)?)?,
            )))
        }
        SmsgAttackSwingCantAttack::OPCODE => {
            Ok(Some(ServerWorldPayload::SmsgAttackSwingCantAttack(
                SmsgAttackSwingCantAttack::decode_body(reader.take(0)?)?,
            )))
        }
        SmsgAttackerStateUpdate::OPCODE => Ok(Some(ServerWorldPayload::SmsgAttackerStateUpdate(
            SmsgAttackerStateUpdate::decode_from_reader(reader)?,
        ))),
        SmsgCancelCombat::OPCODE => Ok(Some(ServerWorldPayload::SmsgCancelCombat(
            SmsgCancelCombat::decode_body(reader.take(0)?)?,
        ))),
        SmsgDuelRequested::OPCODE => Ok(Some(ServerWorldPayload::SmsgDuelRequested(
            SmsgDuelRequested::decode_body(reader.take(16)?)?,
        ))),
        SmsgDuelOutOfBounds::OPCODE => Ok(Some(ServerWorldPayload::SmsgDuelOutOfBounds(
            SmsgDuelOutOfBounds::decode_body(reader.take(0)?)?,
        ))),
        SmsgDuelInBounds::OPCODE => Ok(Some(ServerWorldPayload::SmsgDuelInBounds(
            SmsgDuelInBounds::decode_body(reader.take(0)?)?,
        ))),
        SmsgDuelComplete::OPCODE => Ok(Some(ServerWorldPayload::SmsgDuelComplete(
            SmsgDuelComplete::decode_body(reader.take(1)?)?,
        ))),
        SmsgDuelWinner::OPCODE => Ok(Some(ServerWorldPayload::SmsgDuelWinner(
            SmsgDuelWinner::decode_from_reader(reader)?,
        ))),
        SmsgEnvironmentalDamageLog::OPCODE => {
            Ok(Some(ServerWorldPayload::SmsgEnvironmentalDamageLog(
                SmsgEnvironmentalDamageLog::decode_from_reader(reader)?,
            )))
        }
        SmsgZoneUnderAttack::OPCODE => Ok(Some(ServerWorldPayload::SmsgZoneUnderAttack(
            SmsgZoneUnderAttack::decode_body(reader.take(4)?)?,
        ))),
        SmsgProcResist::OPCODE => Ok(Some(ServerWorldPayload::SmsgProcResist(
            SmsgProcResist::decode_body(reader.take(21)?)?,
        ))),
        SmsgResetRangedCombatTimer::OPCODE => {
            Ok(Some(ServerWorldPayload::SmsgResetRangedCombatTimer(
                SmsgResetRangedCombatTimer::decode_body(reader.take(4)?)?,
            )))
        }
        SmsgDuelCountdown::OPCODE => Ok(Some(ServerWorldPayload::SmsgDuelCountdown(
            SmsgDuelCountdown::decode_body(reader.take(4)?)?,
        ))),
        SmsgDurabilityDamageDeath::OPCODE => {
            Ok(Some(ServerWorldPayload::SmsgDurabilityDamageDeath(
                SmsgDurabilityDamageDeath::decode_body(reader.take(0)?)?,
            )))
        }
        _ => Ok(None),
    }
}

fn decode_vehicle_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    match opcode.value() {
        SmsgOnCancelExpectedRideVehicleAura::OPCODE => Ok(Some(
            ServerWorldPayload::SmsgOnCancelExpectedRideVehicleAura(
                SmsgOnCancelExpectedRideVehicleAura::decode_body(reader.take(0)?)?,
            ),
        )),
        SmsgPlayerVehicleData::OPCODE => Ok(Some(ServerWorldPayload::SmsgPlayerVehicleData(
            SmsgPlayerVehicleData::decode_from_reader(reader)?,
        ))),
        _ => Ok(None),
    }
}

fn decode_taxi_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    match opcode.value() {
        SmsgMountresult::OPCODE => Ok(Some(ServerWorldPayload::SmsgMountResult(
            SmsgMountresult::decode_body(reader.take(4)?)?,
        ))),
        SmsgDismountresult::OPCODE => Ok(Some(ServerWorldPayload::SmsgDismountResult(
            SmsgDismountresult::decode_body(reader.take(4)?)?,
        ))),
        SmsgMountspecialAnim::OPCODE => Ok(Some(ServerWorldPayload::SmsgMountSpecialAnimation(
            SmsgMountspecialAnim::decode_body(reader.take(8)?)?,
        ))),
        SmsgShowtaxinodes::OPCODE => Ok(Some(ServerWorldPayload::SmsgShowTaxiNodes(
            SmsgShowtaxinodes::decode_from_reader(reader)?,
        ))),
        SmsgTaxinodeStatus::OPCODE => Ok(Some(ServerWorldPayload::SmsgTaxiNodeStatus(
            SmsgTaxinodeStatus::decode_body(reader.take(9)?)?,
        ))),
        SmsgActivatetaxireply::OPCODE => Ok(Some(ServerWorldPayload::SmsgActivateTaxiReply(
            SmsgActivatetaxireply::decode_body(reader.take(4)?)?,
        ))),
        SmsgNewTaxiPath::OPCODE => Ok(Some(ServerWorldPayload::SmsgNewTaxiPath(
            SmsgNewTaxiPath::decode_body(reader.take(0)?)?,
        ))),
        SmsgDismount::OPCODE => Ok(Some(ServerWorldPayload::SmsgDismount(
            SmsgDismount::decode_from_reader(reader)?,
        ))),
        _ => Ok(None),
    }
}

fn decode_monster_movement_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    match opcode.value() {
        SmsgMonsterMove::OPCODE => {
            return Ok(Some(ServerWorldPayload::SmsgMonsterMove(
                SmsgMonsterMove::decode_from_reader(reader)?,
            )));
        }
        SmsgMonsterMoveTransport::OPCODE => {
            return Ok(Some(ServerWorldPayload::SmsgMonsterMoveTransport(
                SmsgMonsterMoveTransport::decode_from_reader(reader)?,
            )));
        }
        SmsgFlightSplineSync::OPCODE => {
            return Ok(Some(ServerWorldPayload::SmsgFlightSplineSync(
                SmsgFlightSplineSync::decode_from_reader(reader)?,
            )));
        }
        _ => {}
    }
    let rate_kind = match opcode.value() {
        0x02FE => Some(SplineRateKind::Run),
        0x02FF => Some(SplineRateKind::RunBack),
        0x0300 => Some(SplineRateKind::Swim),
        0x0301 => Some(SplineRateKind::Walk),
        0x0302 => Some(SplineRateKind::SwimBack),
        0x0303 => Some(SplineRateKind::Turn),
        0x0385 => Some(SplineRateKind::Flight),
        0x0386 => Some(SplineRateKind::FlightBack),
        0x045E => Some(SplineRateKind::Pitch),
        _ => None,
    };
    if let Some(kind) = rate_kind {
        return Ok(Some(ServerWorldPayload::SplineRate(
            SplineRate::decode_from_reader(kind, reader)?,
        )));
    }
    let state_kind = match opcode.value() {
        0x0304 => Some(SplineStateKind::Unroot),
        0x0305 => Some(SplineStateKind::FeatherFall),
        0x0306 => Some(SplineStateKind::NormalFall),
        0x0307 => Some(SplineStateKind::SetHover),
        0x0308 => Some(SplineStateKind::UnsetHover),
        0x0309 => Some(SplineStateKind::WaterWalk),
        0x030A => Some(SplineStateKind::LandWalk),
        0x030B => Some(SplineStateKind::StartSwim),
        0x030C => Some(SplineStateKind::StopSwim),
        0x030D => Some(SplineStateKind::Run),
        0x030E => Some(SplineStateKind::Walk),
        0x031A => Some(SplineStateKind::Root),
        0x0422 => Some(SplineStateKind::SetFlying),
        0x0423 => Some(SplineStateKind::UnsetFlying),
        0x04D3 => Some(SplineStateKind::GravityDisable),
        0x04D4 => Some(SplineStateKind::GravityEnable),
        _ => None,
    };
    if let Some(kind) = state_kind {
        return Ok(Some(ServerWorldPayload::SplineState(
            SplineState::decode_from_reader(kind, reader)?,
        )));
    }
    Ok(None)
}

#[expect(
    clippy::too_many_lines,
    reason = "static opcode mapping keeps direction-specific movement control routes auditable"
)]
fn decode_movement_control_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    if opcode.value() == SmsgForceRunSpeedChange::OPCODE {
        return Ok(Some(ServerWorldPayload::SmsgForceRunSpeedChange(
            SmsgForceRunSpeedChange::decode_from_reader(reader)?,
        )));
    }
    let counter_kind = match opcode.value() {
        0x00DE => Some(ServerCounterKind::WaterWalk),
        0x00DF => Some(ServerCounterKind::LandWalk),
        0x00E8 => Some(ServerCounterKind::Root),
        0x00EA => Some(ServerCounterKind::Unroot),
        0x00F2 => Some(ServerCounterKind::FeatherFall),
        0x00F3 => Some(ServerCounterKind::NormalFall),
        0x00F4 => Some(ServerCounterKind::SetHover),
        0x00F5 => Some(ServerCounterKind::UnsetHover),
        0x0343 => Some(ServerCounterKind::SetCanFly),
        0x0344 => Some(ServerCounterKind::UnsetCanFly),
        0x04CE => Some(ServerCounterKind::DisableGravity),
        0x04D0 => Some(ServerCounterKind::EnableGravity),
        _ => None,
    };
    if let Some(kind) = counter_kind {
        return Ok(Some(ServerWorldPayload::SmsgCounterCommand(
            SmsgCounterCommand::decode_from_reader(kind, reader)?,
        )));
    }
    let rate_command_kind = match opcode.value() {
        0x00E4 => Some(ServerRateKind::RunBack),
        0x00E6 => Some(ServerRateKind::Swim),
        0x02DA => Some(ServerRateKind::Walk),
        0x02DC => Some(ServerRateKind::SwimBack),
        0x02DE => Some(ServerRateKind::Turn),
        0x0381 => Some(ServerRateKind::Flight),
        0x0383 => Some(ServerRateKind::FlightBack),
        0x045C => Some(ServerRateKind::Pitch),
        0x0516 => Some(ServerRateKind::CollisionHeight),
        _ => None,
    };
    if let Some(kind) = rate_command_kind {
        return Ok(Some(ServerWorldPayload::SmsgRateCommand(
            SmsgRateCommand::decode_from_reader(kind, reader)?,
        )));
    }
    match opcode.value() {
        SmsgMoveKnockBack::OPCODE => {
            return Ok(Some(ServerWorldPayload::SmsgMoveKnockBack(
                SmsgMoveKnockBack::decode_from_reader(reader)?,
            )));
        }
        SmsgMoveKnockBackBroadcast::OPCODE => {
            return Ok(Some(ServerWorldPayload::SmsgMoveKnockBackBroadcast(
                SmsgMoveKnockBackBroadcast::decode_from_reader(reader)?,
            )));
        }
        _ => {}
    }
    let rate_kind = match opcode.value() {
        0x00CD => Some(ServerRateUpdateKind::Run),
        0x00CF => Some(ServerRateUpdateKind::RunBack),
        0x00D1 => Some(ServerRateUpdateKind::Walk),
        0x00D3 => Some(ServerRateUpdateKind::Swim),
        0x00D5 => Some(ServerRateUpdateKind::SwimBack),
        0x00D8 => Some(ServerRateUpdateKind::Turn),
        0x037E => Some(ServerRateUpdateKind::Flight),
        0x0380 => Some(ServerRateUpdateKind::FlightBack),
        0x045B => Some(ServerRateUpdateKind::Pitch),
        _ => None,
    };
    if let Some(kind) = rate_kind {
        return Ok(Some(ServerWorldPayload::SmsgRateUpdate(
            SmsgRateUpdate::decode_from_reader(kind, reader)?,
        )));
    }
    match opcode.value() {
        SmsgClientControlUpdate::OPCODE => {
            return Ok(Some(ServerWorldPayload::SmsgClientControlUpdate(
                SmsgClientControlUpdate::decode_from_reader(reader)?,
            )));
        }
        SmsgMoveTimeSkipped::OPCODE => {
            return Ok(Some(ServerWorldPayload::SmsgMoveTimeSkipped(
                SmsgMoveTimeSkipped::decode_from_reader(reader)?,
            )));
        }
        SmsgMoveSetCanTransitionBetweenSwimAndFly::OPCODE => {
            return Ok(Some(
                ServerWorldPayload::SmsgMoveSetCanTransitionBetweenSwimAndFly(
                    SmsgMoveSetCanTransitionBetweenSwimAndFly::decode_from_reader(reader)?,
                ),
            ));
        }
        SmsgMoveUnsetCanTransitionBetweenSwimAndFly::OPCODE => {
            return Ok(Some(
                ServerWorldPayload::SmsgMoveUnsetCanTransitionBetweenSwimAndFly(
                    SmsgMoveUnsetCanTransitionBetweenSwimAndFly::decode_from_reader(reader)?,
                ),
            ));
        }
        SmsgMoveSetCollisionHgt::OPCODE => {
            return Ok(Some(ServerWorldPayload::SmsgMoveSetCollisionHgt(
                SmsgMoveSetCollisionHgt::decode_from_reader(reader)?,
            )));
        }
        _ => {}
    }
    let movement_kind = match opcode.value() {
        0x00B6 => Some(ServerMovementKind::StartBackward),
        0x00D9 => Some(ServerMovementKind::ToggleCollision),
        0x00EC => Some(ServerMovementKind::Root),
        0x00ED => Some(ServerMovementKind::Unroot),
        0x00F7 => Some(ServerMovementKind::Hover),
        0x02B0 => Some(ServerMovementKind::FeatherFall),
        0x02B1 => Some(ServerMovementKind::WaterWalk),
        0x0341 => Some(ServerMovementKind::StartSwimCheat),
        0x0342 => Some(ServerMovementKind::StopSwimCheat),
        0x03AD => Some(ServerMovementKind::UpdateCanFly),
        0x04D2 => Some(ServerMovementKind::GravityChange),
        _ => None,
    };
    if let Some(kind) = movement_kind {
        return Ok(Some(ServerWorldPayload::SmsgMovementUpdate(
            SmsgMovementUpdate::decode_from_reader(kind, reader)?,
        )));
    }
    Ok(None)
}

fn decode_object_update_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgUpdateObject::OPCODE => Some(ServerWorldPayload::SmsgUpdateObject(
            SmsgUpdateObject::decode_from_reader(reader)?,
        )),
        SmsgDestroyObject::OPCODE => Some(ServerWorldPayload::SmsgDestroyObject(
            SmsgDestroyObject::decode_from_reader(reader)?,
        )),
        _ => None,
    };
    Ok(payload)
}

fn decode_gameobject_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgDestructibleBuildingDamage::OPCODE => {
            Some(ServerWorldPayload::SmsgDestructibleBuildingDamage(
                SmsgDestructibleBuildingDamage::decode_from_reader(reader)?,
            ))
        }
        SmsgGameObjectCustomAnimation::OPCODE => {
            Some(ServerWorldPayload::SmsgGameObjectCustomAnimation(
                SmsgGameObjectCustomAnimation::decode_from_reader(reader)?,
            ))
        }
        SmsgGameObjectPageText::OPCODE => Some(ServerWorldPayload::SmsgGameObjectPageText(
            SmsgGameObjectPageText::decode_from_reader(reader)?,
        )),
        SmsgGameObjectDespawnAnimation::OPCODE => {
            Some(ServerWorldPayload::SmsgGameObjectDespawnAnimation(
                SmsgGameObjectDespawnAnimation::decode_from_reader(reader)?,
            ))
        }
        SmsgPlayObjectSound::OPCODE => Some(ServerWorldPayload::SmsgPlayObjectSound(
            SmsgPlayObjectSound::decode_from_reader(reader)?,
        )),
        SmsgGameObjectResetState::OPCODE => Some(ServerWorldPayload::SmsgGameObjectResetState(
            SmsgGameObjectResetState::decode_from_reader(reader)?,
        )),
        SmsgAreaTriggerMessage::OPCODE => Some(ServerWorldPayload::SmsgAreaTriggerMessage(
            SmsgAreaTriggerMessage::decode_from_reader(reader)?,
        )),
        _ => None,
    };
    Ok(payload)
}

fn decode_presentation_from_reader(
    opcode: ServerOpcode,
    reader: &mut Reader<'_>,
) -> Result<Option<ServerWorldPayload>, ServerPayloadError> {
    let payload = match opcode.value() {
        SmsgGameTimeUpdate::OPCODE => Some(ServerWorldPayload::SmsgGameTimeUpdate(
            SmsgGameTimeUpdate::decode_from_reader(reader)?,
        )),
        SmsgGameTimeSet::OPCODE => Some(ServerWorldPayload::SmsgGameTimeSet(
            SmsgGameTimeSet::decode_from_reader(reader)?,
        )),
        SmsgGameSpeedSet::OPCODE => Some(ServerWorldPayload::SmsgGameSpeedSet(
            SmsgGameSpeedSet::decode_from_reader(reader)?,
        )),
        SmsgServerTime::OPCODE => Some(ServerWorldPayload::SmsgServerTime(
            SmsgServerTime::decode_from_reader(reader)?,
        )),
        SmsgTriggerCinematic::OPCODE => Some(ServerWorldPayload::SmsgTriggerCinematic(
            SmsgTriggerCinematic::decode_from_reader(reader)?,
        )),
        SmsgChangePlayerDifficultyResult::OPCODE => {
            Some(ServerWorldPayload::SmsgChangePlayerDifficultyResult(
                SmsgChangePlayerDifficultyResult::decode_from_reader(reader)?,
            ))
        }
        SmsgPlayMusic::OPCODE => Some(ServerWorldPayload::SmsgPlayMusic(
            SmsgPlayMusic::decode_from_reader(reader)?,
        )),
        SmsgInitWorldStates::OPCODE => Some(ServerWorldPayload::SmsgInitWorldStates(
            SmsgInitWorldStates::decode_from_reader(reader)?,
        )),
        SmsgUpdateWorldState::OPCODE => Some(ServerWorldPayload::SmsgUpdateWorldState(
            SmsgUpdateWorldState::decode_from_reader(reader)?,
        )),
        SmsgPlaySound::OPCODE => Some(ServerWorldPayload::SmsgPlaySound(
            SmsgPlaySound::decode_from_reader(reader)?,
        )),
        SmsgWeather::OPCODE => Some(ServerWorldPayload::SmsgWeather(
            SmsgWeather::decode_from_reader(reader)?,
        )),
        SmsgPlayTimeWarning::OPCODE => Some(ServerWorldPayload::SmsgPlayTimeWarning(
            SmsgPlayTimeWarning::decode_from_reader(reader)?,
        )),
        SmsgSetDungeonDifficulty::OPCODE => Some(ServerWorldPayload::SmsgSetDungeonDifficulty(
            SmsgSetDungeonDifficulty::decode_from_reader(reader)?,
        )),
        SmsgForceDisplayUpdate::OPCODE => Some(ServerWorldPayload::SmsgForceDisplayUpdate(
            SmsgForceDisplayUpdate::decode_from_reader(reader)?,
        )),
        SmsgOverrideLight::OPCODE => Some(ServerWorldPayload::SmsgOverrideLight(
            SmsgOverrideLight::decode_from_reader(reader)?,
        )),
        SmsgSummonCancel::OPCODE => Some(ServerWorldPayload::SmsgSummonCancel(
            SmsgSummonCancel::decode_from_reader(reader),
        )),
        SmsgCameraShake::OPCODE => Some(ServerWorldPayload::SmsgCameraShake(
            SmsgCameraShake::decode_from_reader(reader)?,
        )),
        _ => None,
    };
    Ok(payload)
}

fn decode_cast_failed(reader: &mut Reader<'_>) -> Result<SmsgCastFailed, ServerPayloadError> {
    let remaining = reader.remaining()?;
    let mut child = reader.subreader(remaining)?;
    let message = SmsgCastFailed::decode_from_reader(&mut child)?;
    child.finish().map_err(SpellCastError::from)?;
    Ok(message)
}

fn decode_pet_cast_failed(
    reader: &mut Reader<'_>,
) -> Result<SmsgPetCastFailed, ServerPayloadError> {
    let remaining = reader.remaining()?;
    let mut child = reader.subreader(remaining)?;
    let message = SmsgPetCastFailed::decode_from_reader(&mut child)?;
    child.finish().map_err(SpellCastError::from)?;
    Ok(message)
}

fn decode_spell_cooldown(reader: &mut Reader<'_>) -> Result<SmsgSpellCooldown, ServerPayloadError> {
    let remaining = reader.remaining()?;
    let mut child = reader.subreader(remaining)?;
    let message = SmsgSpellCooldown::decode_from_reader(&mut child)?;
    child.finish().map_err(SpellStateError::from)?;
    Ok(message)
}

fn decode_aura_update_all(
    reader: &mut Reader<'_>,
) -> Result<SmsgAuraUpdateAll, ServerPayloadError> {
    let remaining = reader.remaining()?;
    let mut child = reader.subreader(remaining)?;
    let message = SmsgAuraUpdateAll::decode_from_reader(&mut child)?;
    child.finish().map_err(SpellStateError::from)?;
    Ok(message)
}

fn decode_raid_target_update(
    reader: &mut Reader<'_>,
) -> Result<SmsgRaidTargetUpdate, ServerPayloadError> {
    let remaining = reader.remaining()?;
    let mut child = reader.subreader(remaining)?;
    let message = SmsgRaidTargetUpdate::decode_from_reader(&mut child)?;
    child.finish().map_err(GroupError::from)?;
    Ok(message)
}

fn decode_trade_status_extended(
    reader: &mut Reader<'_>,
) -> Result<SmsgTradeStatusExtended, ServerPayloadError> {
    let remaining = reader.remaining()?;
    let mut child = reader.subreader(remaining)?;
    let message = SmsgTradeStatusExtended::decode_from_reader(&mut child)?;
    child.finish().map_err(TradeError::from)?;
    Ok(message)
}

fn decode_declined_names_result(
    reader: &mut Reader<'_>,
) -> Result<SmsgSetPlayerDeclinedNamesResult, ServerPayloadError> {
    let result = reader.peek_u32_le()?;
    if SmsgSetPlayerDeclinedNamesResult::result_uses_remaining_boundary(result) {
        let remaining = reader.remaining()?;
        let mut child = reader.subreader(remaining)?;
        let message = SmsgSetPlayerDeclinedNamesResult::decode_from_reader(&mut child)?;
        child.finish().map_err(SocialError::from)?;
        Ok(message)
    } else {
        Ok(SmsgSetPlayerDeclinedNamesResult::decode_from_reader(
            reader,
        )?)
    }
}

fn decode_contact_list(reader: &mut Reader<'_>) -> Result<SmsgContactList, ServerPayloadError> {
    let remaining = reader.remaining()?;
    let mut child = reader.subreader(remaining)?;
    let message = SmsgContactList::decode_from_reader(&mut child)?;
    child.finish().map_err(SocialError::from)?;
    Ok(message)
}

fn decode_channel_notify(reader: &mut Reader<'_>) -> Result<SmsgChannelNotify, ServerPayloadError> {
    let selector = reader
        .peek(1)?
        .first()
        .copied()
        .ok_or(ReadError::LengthOverflow {
            field: "channel notification selector peek",
        })?;
    if SmsgChannelNotify::selector_uses_remaining_boundary(selector) {
        let remaining = reader.remaining()?;
        let mut child = reader.subreader(remaining)?;
        let message = SmsgChannelNotify::decode_from_reader(&mut child)?;
        child.finish().map_err(ChannelError::from)?;
        Ok(message)
    } else {
        Ok(SmsgChannelNotify::decode_from_reader(reader)?)
    }
}

fn decode_auth_response(reader: &mut Reader<'_>) -> Result<SmsgAuthResponse, ServerPayloadError> {
    let result = reader
        .peek(1)?
        .first()
        .copied()
        .ok_or(ReadError::LengthOverflow {
            field: "authentication response selector peek",
        })?;
    if SmsgAuthResponse::result_uses_remaining_boundary(result) {
        let remaining = reader.remaining()?;
        let mut child = reader.subreader(remaining)?;
        let message = SmsgAuthResponse::decode_from_reader(&mut child)?;
        child.finish().map_err(AuthenticationError::from)?;
        Ok(message)
    } else {
        Ok(SmsgAuthResponse::decode_from_reader(reader)?)
    }
}

fn decode_transfer_pending(
    reader: &mut Reader<'_>,
) -> Result<SmsgTransferPending, ServerPayloadError> {
    let remaining = reader.remaining()?;
    let mut child = reader.subreader(remaining)?;
    let message = SmsgTransferPending::decode_from_reader(&mut child)?;
    child.finish().map_err(TeleportError::from)?;
    Ok(message)
}

fn decode_raid_ready_check_confirm(
    reader: &mut Reader<'_>,
) -> Result<SmsgRaidReadyCheckConfirm, ServerPayloadError> {
    let remaining = reader.remaining()?;
    let mut child = reader.subreader(remaining)?;
    let message = SmsgRaidReadyCheckConfirm::decode_from_reader(&mut child)?;
    child.finish().map_err(GroupError::from)?;
    Ok(message)
}
