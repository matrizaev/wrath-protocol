//! Provisional build-12340 spell-state message bodies under SPEC-070.
//!
//! These payload codecs exclude world framing. Complete decoders enforce their
//! documented body boundaries; retained flags and scalar values remain raw.

pub use self::aura_update::{
    AuraDuration, AuraUpdate, AuraUpdateFields, AuraUpdateFlags, SmsgAuraUpdateAll,
};
pub use self::cooldown::{SmsgSpellCooldown, SpellCooldownEntry};
pub use self::error::SpellStateError;
pub use self::target_clear::SmsgClearTarget;

mod aura_update;
mod cooldown;
mod error;
mod target_clear;
