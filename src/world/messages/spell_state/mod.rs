//! Build-12340 spell-state message bodies under SPEC-031.
//!
//! Payload codecs exclude world framing. Complete decoders enforce documented
//! body boundaries; catalog identifiers and raw flags remain lossless.

pub use self::add_rune_power::SmsgAddRunePower;
pub use self::aura_update::{
    AuraDuration, AuraUpdate, AuraUpdateFields, AuraUpdateFlags, SmsgAuraUpdateAll,
};
pub use self::aura_update_single::SmsgAuraUpdate;
pub use self::break_target::SmsgBreakTarget;
pub use self::cancel_aura::CmsgCancelAura;
pub use self::cancel_auto_repeat::SmsgCancelAutoRepeat;
pub use self::cancel_auto_repeat_spell::CmsgCancelAutoRepeatSpell;
pub use self::cancel_growth_aura::CmsgCancelGrowthAura;
pub use self::cancel_temp_enchantment::CmsgCancelTempEnchantment;
pub use self::clear_cooldown::SmsgClearCooldown;
pub use self::clear_far_sight_immediate::SmsgClearFarSightImmediate;
pub use self::convert_rune::SmsgConvertRune;
pub use self::cooldown::{SmsgSpellCooldown, SpellCooldownEntry};
pub use self::cooldown_event::SmsgCooldownEvent;
pub use self::error::SpellStateError;
pub use self::far_sight::{CmsgFarSight, FarSightOperation};
pub use self::feign_death_resisted::SmsgFeignDeathResisted;
pub use self::fish_escaped::SmsgFishEscaped;
pub use self::fish_not_hooked::SmsgFishNotHooked;
pub use self::get_mirrorimage_data::CmsgGetMirrorimageData;
pub use self::health_update::SmsgHealthUpdate;
pub use self::mirrorimage_data::{
    MirrorimageCustomization, MirrorimageDataFields, SmsgMirrorimageData,
};
pub use self::modify_cooldown::SmsgModifyCooldown;
pub use self::pause_mirror_timer::SmsgPauseMirrorTimer;
pub use self::play_spell_impact::SmsgPlaySpellImpact;
pub use self::play_spell_visual::SmsgPlaySpellVisual;
pub use self::player_skinned::SmsgPlayerSkinned;
pub use self::power_update::{PowerType, SmsgPowerUpdate};
pub use self::resync_runes::{ResyncRune, SmsgResyncRunes};
pub use self::set_flat_spell_modifier::SmsgSetFlatSpellModifier;
pub use self::set_pct_spell_modifier::SmsgSetPctSpellModifier;
pub use self::spell_break_log::{SmsgSpellBreakLog, SpellBreakLogEntry};
pub use self::start_mirror_timer::SmsgStartMirrorTimer;
pub use self::stop_mirror_timer::SmsgStopMirrorTimer;
pub use self::summon_request::SmsgSummonRequest;
pub use self::summon_response::CmsgSummonResponse;
pub use self::target_clear::SmsgClearTarget;
pub use self::totem_created::SmsgTotemCreated;
pub use self::totem_destroyed::CmsgTotemDestroyed;
pub use self::update_combo_points::SmsgUpdateComboPoints;

mod add_rune_power;
mod aura_update;
mod aura_update_single;
mod break_target;
mod cancel_aura;
mod cancel_auto_repeat;
mod cancel_auto_repeat_spell;
mod cancel_growth_aura;
mod cancel_temp_enchantment;
mod clear_cooldown;
mod clear_far_sight_immediate;
mod convert_rune;
mod cooldown;
mod cooldown_event;
mod error;
mod far_sight;
mod feign_death_resisted;
mod fish_escaped;
mod fish_not_hooked;
mod get_mirrorimage_data;
mod health_update;
mod mirrorimage_data;
mod modify_cooldown;
mod pause_mirror_timer;
mod play_spell_impact;
mod play_spell_visual;
mod player_skinned;
mod power_update;
mod resync_runes;
mod set_flat_spell_modifier;
mod set_pct_spell_modifier;
mod spell_break_log;
mod start_mirror_timer;
mod stop_mirror_timer;
mod summon_request;
mod summon_response;
mod target_clear;
mod totem_created;
mod totem_destroyed;
mod update_combo_points;

/// Lossless mirror-timer selector word.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct MirrorTimerType(u32);

impl MirrorTimerType {
    /// Constructs selector without catalog validation.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns raw selector word.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Lossless area identifier carried by summon requests.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct AreaId(u32);

impl AreaId {
    /// Constructs identifier without content-catalog validation.
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    /// Returns raw identifier.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }
}
