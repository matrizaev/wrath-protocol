//! Build-12340 spell-casting, channel, and target body codecs.
//!
//! Body codecs exclude world framing. Every complete decoder rejects trailing
//! bytes; retained scalar IDs, counters, flags, and result octets remain raw.
//! Wire contracts and evidence are recorded in SPEC-030. Native EOF behavior
//! remains unclaimed where static paths do not establish it.

pub use self::ammo::SpellAmmo;
pub use self::cancel_channeling::CmsgCancelChanneling;
pub use self::cancel_request::CmsgCancelCast;
pub use self::cast_failure::{CastFailureTail, SmsgCastFailed};
pub use self::cast_go::{MissileAdjustment, SmsgSpellGo, SmsgSpellGoFields, SpellMiss};
pub use self::cast_request::{CastMovementUpdate, CastTrajectory, CmsgCastSpell};
pub use self::cast_start::{SmsgSpellStart, SmsgSpellStartFields};
pub use self::chain_targets::SmsgSpellUpdateChainTargets;
pub use self::channel_start::MsgChannelStart;
pub use self::channel_update::MsgChannelUpdate;
pub use self::error::SpellCastError;
pub use self::ids::SpellId;
pub use self::missile_trajectory::{
    CmsgUpdateMissileTrajectory, CmsgUpdateMissileTrajectoryFields,
};
pub use self::notify_dest_loc_spell_cast::SmsgNotifyDestLocSpellCast;
pub use self::other_spell_failure::SmsgSpellFailedOther;
pub use self::pet_cast_failure::SmsgPetCastFailed;
pub use self::pet_cast_request::CmsgPetCastSpell;
pub use self::projectile_position::{CmsgUpdateProjectilePosition, SmsgSetProjectilePosition};
pub use self::resume_cast_bar::SmsgResumeCastBar;
pub use self::rune_cooldowns::RuneCooldowns;
pub use self::spell_click::CmsgSpellClick;
pub use self::spell_delayed::SmsgSpellDelayed;
pub use self::spell_failure::SmsgSpellFailure;
pub use self::targets::{SpellCastTargets, SpellTargetFlags, SpellTargetString, TargetLocation};

mod ammo;
mod cancel_channeling;
mod cancel_request;
mod cast_failure;
mod cast_go;
mod cast_request;
mod cast_start;
mod chain_targets;
mod channel_start;
mod channel_update;
mod error;
mod ids;
mod missile_trajectory;
mod notify_dest_loc_spell_cast;
mod other_spell_failure;
mod pet_cast_failure;
mod pet_cast_request;
mod projectile_position;
mod resume_cast_bar;
mod rune_cooldowns;
mod spell_click;
mod spell_delayed;
mod spell_failure;
mod targets;
