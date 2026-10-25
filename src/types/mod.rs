//! Shared fixed-target metadata and lossless wire primitives.
//!
//! Public decoders borrow immutable complete inputs and return no partially
//! constructed value on failure. Encoders expose only completed owned buffers
//! or fixed-size byte arrays; no caller buffer is partially written.
//!
//! These constants identify the only supported native client. They are not a
//! version negotiation API or evidence that message codecs are implemented.

pub use self::calendar::{
    CalendarEventId, CalendarInstanceId, CalendarInviteId, CalendarMapId, PackedCalendarTime,
};
pub use self::error::PrimitiveError;
pub use self::float::F32Bits;
pub use self::guid::Guid;
pub use self::packed::{PackedRotation, PackedVector3};
pub use self::string::{WireCString, WireSizedNul};
pub use self::u48::U48;
pub use self::vector::{Vector2, Vector3, Vector4};

mod calendar;
mod error;
mod float;
mod guid;
mod packed;
mod string;
mod u48;
mod vector;

/// The only supported unmodified World of Warcraft client build.
pub const CLIENT_BUILD: u16 = 12_340;

/// The supported client version's major, minor, and patch bytes.
pub const CLIENT_VERSION: [u8; 3] = [3, 3, 5];

/// The login protocol version used by the supported client.
pub const LOGIN_PROTOCOL_VERSION: u8 = 8;
