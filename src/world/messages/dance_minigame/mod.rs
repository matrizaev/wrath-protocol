//! Native dance, minigame, and lottery message bodies owned by SPEC-061.
//!
//! Thirteen directions have typed codecs. Ten catalog rows remain codec-free;
//! this family does not interpret dance/minigame rules or claim native EOF policy.

pub use self::dance_invalidation::SmsgInvalidateDance;
pub use self::dance_learned_moves::SmsgLearnedDanceMoves;
pub use self::dance_notification::{DanceNotification, SmsgNotifyDance};
pub use self::dance_play_request::CmsgPlayDance;
pub use self::dance_play_update::SmsgPlayDance;
pub use self::dance_query_request::CmsgDanceQuery;
pub use self::dance_query_response::{DanceMove, DanceQueryResponse, SmsgDanceQueryResponse};
pub use self::dance_stop_request::CmsgStopDance;
pub use self::dance_stop_update::SmsgStopDance;
pub use self::dance_sync::CmsgSyncDance;
pub use self::error::DanceMinigameError;
pub use self::minigame_move::CmsgMinigameMove;
pub use self::minigame_setup::{MinigameType, SmsgMinigameSetup};
pub use self::minigame_state::SmsgMinigameState;

mod dance_invalidation;
mod dance_learned_moves;
mod dance_notification;
mod dance_play_request;
mod dance_play_update;
mod dance_query_request;
mod dance_query_response;
mod dance_stop_request;
mod dance_stop_update;
mod dance_sync;
mod error;
mod minigame_move;
mod minigame_setup;
mod minigame_state;
