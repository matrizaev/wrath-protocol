//! Provisional SPEC-070 combat and spell-log body codecs.

pub use self::error::CombatLogError;
pub use self::non_melee_damage::{
    DamageLogDebug, SmsgSpellNonMeleeDamageLog, SmsgSpellNonMeleeDamageLogFields,
};

mod error;
mod non_melee_damage;
