//! Build-12340 transfer, teleport and bind bodies, separate from framing/crypto.
//!
//! Complete decoders reject trailing bytes. Returned failures leave caller input
//! and state untouched; encoders expose no partial output. Raw IDs, float words
//! and metadata establish wire representation, not permissions or eligibility.
//! No transfer/session state machine or application coordinate validation.
//!
//! ```
//! use wrath_protocol::world::messages::transfer::{TransferPending, TransferTransport};
//! let message = TransferPending::new(1, Some(TransferTransport::new(7, 0)));
//! let body = message.encode_body()?;
//! assert_eq!(body.len(), 12); // No presence byte precedes the two transport words.
//! assert_eq!(TransferPending::decode_body(&body)?, message);
//! # Ok::<(), wrath_protocol::world::messages::transfer::TeleportError>(())
//! ```

pub use self::aborted::{TransferAbortReason, TransferAborted};
pub use self::bind_point_update::SmsgBindpointupdate;
pub use self::bind_zone_reply::SmsgBindzonereply;
pub use self::binder_activate::CmsgBinderActivate;
pub use self::binder_confirm::SmsgBinderConfirm;
pub use self::error::TeleportError;
pub use self::lfg_teleport::CmsgLfgTeleport;
pub use self::lfg_teleport_denied::SmsgLfgTeleportDenied;
pub use self::new_world::NewWorld;
pub use self::pending::{TransferPending, TransferTransport};
pub use self::player_bound::SmsgPlayerbound;
pub use self::teleport::MsgMoveTeleportServer;
pub use self::teleport_ack_client::MsgMoveTeleportAckClient;
pub use self::teleport_ack_server::MsgMoveTeleportAckServer;
pub use self::teleport_cheat::MsgMoveTeleportCheatClient;
pub use self::teleport_to_unit::CmsgTeleportToUnit;
pub use self::world_teleport::CmsgWorldTeleport;
pub use self::worldport_ack::MsgMoveWorldportAck;

mod aborted;
mod bind_point_update;
mod bind_zone_reply;
mod binder_activate;
mod binder_confirm;
mod error;
mod lfg_teleport;
mod lfg_teleport_denied;
mod new_world;
mod pending;
mod player_bound;
mod teleport;
mod teleport_ack_client;
mod teleport_ack_server;
mod teleport_cheat;
mod teleport_to_unit;
mod world_teleport;
mod worldport_ack;
