//! Reviewed build-12340 movement-control and assigned metadata bodies.
//!
//! Covers all80 admitted SPEC-020 opcode rows /81 directions. Eighteen reviewed
//! catalog-only rows have no body codec. Typed opcode kinds select independently
//! reviewed identical field tables, not wire flag bits or a dynamic registry.
//! Framing remains separate: callers supply a kind after reading an opcode.
//! Each kind's `opcode()` supplies the outbound directional header value.
//! No client direction is inferred from a server MSG name.
//!
//! All MovementInfo-bearing messages reuse its validated conditional fields.
//! Counters, GUIDs and float words remain independent raw metadata; matching
//! flags/counters, eligibility, physical plausibility and authorization belong
//! to callers. Flag acknowledgement tails are float-valued slots, not Bool32.
//!
//! Complete body decoders reject truncation and trailing bytes. Input and
//! caller state remain unchanged on error; no partial message escapes.
//! Encoders reserve exact output capacity before writing and expose owned
//! bytes only on success. Framing, header crypto, eligibility and authorization
//! remain caller-owned. Native exact-EOF behavior is not established.
//!
//! ```
//! use wrath_protocol::types::Guid;
//! use wrath_protocol::world::messages::movement_control::CmsgSetActiveMover;
//!
//! let mover = CmsgSetActiveMover::try_new(Guid::new(0xA123_4567_89AB_CDEF))?;
//! assert_eq!(mover.encode_body()?, [0xEF, 0xCD, 0xAB, 0x89, 0x67, 0x45, 0x23, 0xA1]);
//! # Ok::<(), wrath_protocol::world::messages::movement_control::MovementControlError>(())
//! ```

pub use self::acknowledgements::{ClientCounterAck, ClientScalarAck};
pub use self::active_mover::CmsgSetActiveMover;
pub use self::auction_remove::CmsgAuctionRemoveItem;
pub use self::charm_port::CmsgMoveCharmPortCheat;
pub use self::client_kinds::{ClientCounterAckKind, ClientMovementKind, ClientScalarAckKind};
pub use self::collision_update::MsgMoveSetCollisionHgt;
pub use self::commands::{ServerCounterCommand, ServerRateCommand, SmsgForceRunSpeedChange};
pub use self::error::MovementControlError;
pub use self::glyph_remove::CmsgRemoveGlyph;
pub use self::knockback::{MsgMoveKnockBack, SmsgMoveKnockBack};
pub use self::metadata::{
    CmsgMoveSetRawPosition, CmsgMoveTimeSkipped, MsgMoveTimeSkipped, SmsgClientControlUpdate,
};
pub use self::pitch_ack::CmsgForcePitchRateChangeAck;
pub use self::quest_remove::CmsgQuestlogRemoveQuest;
pub use self::server_kinds::{
    ServerCounterKind, ServerMovementKind, ServerRateKind, ServerRateUpdateKind,
};
pub use self::transition::{
    SmsgMoveSetCanTransitionBetweenSwimAndFly, SmsgMoveUnsetCanTransitionBetweenSwimAndFly,
};
pub use self::updates::{ClientMovementEvent, ServerMovementUpdate, ServerRateUpdate};

mod acknowledgements;
mod active_mover;
mod auction_remove;
mod body;
mod charm_port;
mod client_kinds;
mod collision_update;
mod commands;
mod error;
mod glyph_remove;
mod knockback;
mod metadata;
mod pitch_ack;
mod quest_remove;
mod server_kinds;
mod transition;
mod updates;
