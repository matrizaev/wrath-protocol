//! Achievement inspection and notification payloads owned by SPEC-054.

pub use self::criteria_deleted::SmsgCriteriaDeleted;
pub use self::criteria_update::SmsgCriteriaUpdate;
pub use self::data::{AchievementData, SmsgAllAchievementData, SmsgRespondInspectAchievements};
pub use self::deleted::SmsgAchievementDeleted;
pub use self::earned::SmsgAchievementEarned;
pub use self::error::AchievementError;
pub use self::query_inspect_achievements::CmsgQueryInspectAchievements;
pub use self::server_first::{
    SERVER_FIRST_NAME_MAXIMUM_BYTES, SERVER_FIRST_NAME_MAXIMUM_WIRE_BYTES,
    SmsgServerFirstAchievement,
};
pub use self::types::{
    AchievementId, AchievementRecord, AchievementStreamTerminator, CriteriaId, CriteriaProgress,
};

mod criteria_deleted;
mod criteria_update;
mod data;
mod deleted;
mod earned;
mod error;
mod query_inspect_achievements;
mod server_first;
mod types;
