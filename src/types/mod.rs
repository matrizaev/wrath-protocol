//! Shared fixed-target metadata; wire primitives are added by their owning specs.
//!
//! These constants identify the only supported native client. They are not a
//! version negotiation API or evidence that message codecs are implemented.

pub use self::error::PrimitiveError;
pub use self::float::F32Bits;
pub use self::string::WireCString;

mod error;
mod float;
mod string;

/// The only supported unmodified World of Warcraft client build.
pub const CLIENT_BUILD: u16 = 12_340;

/// The supported client version's major, minor, and patch bytes.
pub const CLIENT_VERSION: [u8; 3] = [3, 3, 5];

/// The login protocol version used by the supported client.
pub const LOGIN_PROTOCOL_VERSION: u8 = 8;
