//! Combat, spell, and threat-log body codecs for SPEC-032.

pub use self::combat_event_failed::SmsgCombatEventFailed;
pub use self::damage_calc::{DamageCalcLogEntry, SmsgDamageCalcLog};
pub use self::dispel_failed::SmsgDispelFailed;
pub use self::error::CombatLogError;
pub use self::fixed::{
    SmsgEnchantmentLog, SmsgPartyKillLog, SmsgSpellDamageShield, SmsgSpellEnergizeLog,
    SmsgSpellHealLog, SmsgSpellHealLogFields, SmsgSpellInstakillLog, SmsgSpellOrDamageImmune,
};
pub use self::multiple::{
    CombatLog14f, CombatLog14fEntry, CombatLogMultiplePayload, CombatLogMultipleRecord,
    SmsgCombatLogMultiple,
};
pub use self::non_melee_damage::{
    DamageLogDebug, SmsgSpellNonMeleeDamageLog, SmsgSpellNonMeleeDamageLogFields,
};
pub use self::periodic_aura::{AuraLogEntry, AuraLogPayload, SmsgPeriodicAuraLog};
pub use self::spell_execute::{SmsgSpellLogExecute, SpellExecuteLog, SpellExecuteValue};
pub use self::spell_lists::{
    DispelledSpellRecord, SmsgSpellDispelLog, SmsgSpellStealLog, SpellStealRecord,
};
pub use self::spell_log_miss::{SmsgSpellLogMiss, SmsgSpellLogMissFields, SpellLogMissTarget};
pub use self::threat::{
    SmsgHighestThreatUpdate, SmsgThreatClear, SmsgThreatRemove, SmsgThreatUpdate, ThreatUpdateUnit,
};

mod combat_event_failed;
mod damage_calc;
mod dispel_failed;
mod error;
mod fixed;
mod multiple;
mod non_melee_damage;
mod periodic_aura;
mod spell_execute;
mod spell_lists;
mod spell_log_miss;
mod threat;
