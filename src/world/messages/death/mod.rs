//! Build-12340 death, corpse-reclaim, and resurrection message bodies.

pub use self::corpse_not_in_instance::SmsgCorpseNotInInstance;
pub use self::corpse_reclaim_delay::SmsgCorpseReclaimDelay;
pub use self::error::DeathError;
pub use self::forced_update::SmsgForcedDeathUpdate;
pub use self::hearth_and_resurrect::CmsgHearthAndResurrect;
pub use self::player_bind_error::SmsgPlayerBindError;
pub use self::pre_resurrect::SmsgPreResurrect;
pub use self::reclaim_corpse::CmsgReclaimCorpse;
pub use self::release_location::SmsgDeathReleaseLoc;
pub use self::resurrect_failed::SmsgResurrectFailed;
pub use self::resurrect_request::SmsgResurrectRequest;
pub use self::resurrect_response::CmsgResurrectResponse;
pub use self::self_res::CmsgSelfRes;
pub use self::spirit_healer_activate::CmsgSpiritHealerActivate;
pub use self::spirit_healer_confirm::SmsgSpiritHealerConfirm;

mod corpse_not_in_instance;
mod corpse_reclaim_delay;
mod error;
mod forced_update;
mod hearth_and_resurrect;
mod player_bind_error;
mod pre_resurrect;
mod reclaim_corpse;
mod release_location;
mod resurrect_failed;
mod resurrect_request;
mod resurrect_response;
mod self_res;
mod spirit_healer_activate;
mod spirit_healer_confirm;
