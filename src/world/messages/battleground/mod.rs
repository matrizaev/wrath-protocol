//! Reviewed build-12340 battleground and PvP message bodies.
//!
//! Message payloads exclude world frame headers. Unknown identifiers and
//! boolean-like octets remain raw. Decoding validates wire shape and native
//! receiver storage bounds; it does not apply battleground eligibility or
//! gameplay policy.

pub use self::error::BattlegroundError;
pub use self::honor::SmsgInspectHonorStats;
pub use self::manager::{
    CmsgBattlefieldMgrEntryInviteResponse, CmsgBattlefieldMgrExitRequest,
    CmsgBattlefieldMgrQueueInviteResponse, SmsgBattlefieldMgrEjectPending,
    SmsgBattlefieldMgrEjected, SmsgBattlefieldMgrEntered, SmsgBattlefieldMgrEntryInvite,
    SmsgBattlefieldMgrQueueInvite, SmsgBattlefieldMgrQueueRequestResponse,
    SmsgBattlefieldMgrStateChange,
};
pub use self::positions::{
    PlayerPosition, SmsgAreaSpiritHealerTime, SmsgBattlegroundPlayerJoined,
    SmsgBattlegroundPlayerLeft, SmsgBattlegroundPlayerPositions,
};
pub use self::requests::{
    BattlefieldQueueData, CmsgAreaSpiritHealerQueue, CmsgBattlefieldList,
    CmsgBattlefieldMgrQueueRequest, CmsgBattlefieldPort, CmsgBattlefieldStatus,
    CmsgBattlegroundPlayerPositions, CmsgBattlemasterHello, CmsgBattlemasterJoin,
    CmsgBattlemasterJoinArena, CmsgInspectHonorStats, CmsgLeaveBattlefield, CmsgPvpLogData,
    CmsgReportPvpAfk, CmsgTogglePvp,
};
pub use self::score::{
    ArenaPvpScore, ArenaTeamInfo, ArenaTeamRatings, BattlegroundPvpScore, PvpScore,
    SmsgBattlefieldPortDenied, SmsgBattlegroundInfoThrottled, SmsgPvpCredit, SmsgPvpLogData,
    SmsgRemovedFromPvpQueue, SmsgReportPvpAfkResult,
};
pub use self::status::{
    BattlefieldListRandom, BattlefieldRandomRewards, BattlefieldStatusDetails,
    BattlefieldStatusState, SmsgBattlefieldList, SmsgBattlefieldStatus,
};

mod error;
mod honor;
mod manager;
mod positions;
mod requests;
mod score;
mod status;
