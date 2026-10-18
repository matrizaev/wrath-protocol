//! Provisional SPEC-070 spellbook message bodies owned by SPEC-033.

pub use self::error::SpellbookError;
pub use self::initial_spells::{
    CooldownSpell, InitialSpell, SmsgInitialSpells, SmsgInitialSpellsFields,
};

mod error;
mod initial_spells;
