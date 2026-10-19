//! Build-12340 spellbook, talent, skill, and proficiency message bodies.

pub use self::error::SpellbookError;
pub use self::ids::{SkillId, TalentId};
pub use self::initial_spells::{
    CooldownSpell, InitialSpell, InitialSpellsFields, SmsgInitialSpells,
};
pub use self::inspect_talent::{
    InspectTalentGear, InspectTalentGearSet, InspectTalentSpec, SmsgInspectTalent,
};
pub use self::preview::{CmsgLearnPreviewTalents, CmsgLearnPreviewTalentsPet};
pub use self::records::{InspectTalent, PreviewTalent};
pub use self::requests::{CmsgLearnTalent, CmsgSkillBuyRank, CmsgSkillBuyStep, SkillBuyRankEntry};
pub use self::single::{
    CmsgTalentWipeConfirmClient, CmsgUnlearnSkill, SmsgLearnedSpell, SmsgRemovedSpell,
    SmsgSendUnlearnSpells, SmsgSetProficiency, SmsgSupercededSpell, SmsgTalentWipeConfirmServer,
};
pub use self::talents_info::{SmsgTalentsInfo, TalentInfoData, TalentInfoSpec, TalentInfoType};

mod error;
mod ids;
mod initial_spells;
mod inspect_talent;
mod preview;
mod records;
mod requests;
mod single;
mod talents_info;
