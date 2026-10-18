//! Build-12340 monster paths, spline completion and server spline notifications.
//!
//! Owned body codecs exclude framing and crypto. Complete decoding rejects
//! trailing bytes; failed operations leave caller input/state untouched and
//! expose no partial output. Valid wire data does not prove route feasibility,
//! ownership, authorization, physical plausibility or spline execution policy.
//!
//! ```
//! use wrath_protocol::types::{F32Bits, Guid, Vector3};
//! use wrath_protocol::world::messages::monster_movement::{SmsgMonsterMove, MonsterMoveMode};
//!
//! let stop = SmsgMonsterMove::new(Guid::new(0), 0x5a,
//!     Vector3::new([1.0_f32, 2.0, 3.0].map(|n| F32Bits::from_bits(n.to_bits()))),
//!     0x1122_3344, MonsterMoveMode::Stop);
//! let body = stop.encode_body()?;
//! assert_eq!(body.len(), 19); // STOP has no flags, duration or path tail.
//! assert_eq!(SmsgMonsterMove::decode_body(&body)?, stop);
//! # Ok::<(), wrath_protocol::world::messages::monster_movement::MonsterMovementError>(())
//! ```

pub use self::done::CmsgMoveSplineDone;
pub use self::error::MonsterMovementError;
pub use self::kinds::{SplineRateKind, SplineStateKind};
pub use self::monster::{MonsterMoveMode, SmsgMonsterMove, SmsgMonsterMoveTransport};
pub use self::notifications::{SmsgFlightSplineSync, SplineRate, SplineState};

mod done;
mod error;
mod kinds;
mod monster;
mod notifications;
