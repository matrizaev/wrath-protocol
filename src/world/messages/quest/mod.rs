//! Provisional quest message bodies and shared fixed-width records owned by SPEC-040.

pub use self::dialog_responses::{SmsgQuestgiverOfferReward, SmsgQuestgiverQuestDetails};
pub use self::error::QuestError;
pub use self::menu::{QuestListEntry, SmsgQuestgiverQuestList};
pub use self::records::{
    QuestDetailsEmote, QuestGiverReward, QuestItemRequirement, QuestItemReward, QuestObjective,
    QuestOfferEmote,
};
pub use self::requests::{
    CmsgQuestQuery, CmsgQuestgiverAcceptQuest, CmsgQuestgiverChooseReward,
    CmsgQuestgiverCompleteQuest, CmsgQuestgiverHello, CmsgQuestgiverQueryQuest,
    CmsgQuestgiverRequestReward, CmsgQuestgiverStatusQuery,
};
pub use self::results::{
    SmsgQuestUpdateAddKill, SmsgQuestUpdateComplete, SmsgQuestgiverQuestComplete,
    SmsgQuestgiverStatus,
};
pub use self::template_response::SmsgQuestQueryResponse;

mod dialog_responses;
mod error;
mod menu;
mod records;
mod requests;
mod results;
mod template_response;
