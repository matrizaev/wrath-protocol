//! Reviewed arena-team, inspect, and commentator payload bodies owned by SPEC-052.

pub use self::commentator::{
    CmsgCommentatorEnable, CmsgCommentatorEnterInstance, CmsgCommentatorExitInstance,
    CmsgCommentatorGetMapInfo, CmsgCommentatorGetPlayerInfo, CmsgCommentatorInstanceCommand,
    CmsgCommentatorSkirmishQueueCommand, SmsgCommentatorMapInfo, SmsgCommentatorPlayerInfo,
    SmsgCommentatorSkirmishQueueResult1, SmsgCommentatorSkirmishQueueResult2,
    SmsgCommentatorStateChanged,
};
pub use self::error::ArenaError;
pub use self::inspect::{CmsgInspectArenaTeamsClient, SmsgInspectArenaTeamsServer};
pub use self::team_client::{
    CmsgArenaTeamAccept, CmsgArenaTeamDecline, CmsgArenaTeamDisband, CmsgArenaTeamInvite,
    CmsgArenaTeamLeader, CmsgArenaTeamLeave, CmsgArenaTeamQuery, CmsgArenaTeamRemove,
    CmsgArenaTeamRoster,
};
pub use self::team_server::{
    SmsgArenaError, SmsgArenaTeamChangeFailedQueued, SmsgArenaTeamCommandResult,
    SmsgArenaTeamEvent, SmsgArenaTeamInvite, SmsgArenaTeamQueryResponse, SmsgArenaTeamRoster,
    SmsgArenaTeamStats, SmsgArenaUnitDestroyed,
};
pub use self::types::{
    ArenaMember, CommentatorInstance, CommentatorInstanceKey, CommentatorMap, CommentatorPlayer,
    SkirmishQueueEntry,
};

mod commentator;
mod error;
mod inspect;
mod team_client;
mod team_server;
mod types;
mod wire;
