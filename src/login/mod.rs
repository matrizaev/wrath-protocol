//! Login-family protocol messages and codecs.
//!
//! Implemented messages include all admitted login protocol-8 packet codecs,
//! message-specific framing, and static directional dispatch.

pub use self::framing::{
    ClientLoginMessage, LoginDirection, LoginFrameError, LoginPrefix, ServerLoginMessage,
    decode_client_packet, decode_client_prefix, decode_server_packet, decode_server_prefix,
};

pub mod framing;
pub mod messages;
