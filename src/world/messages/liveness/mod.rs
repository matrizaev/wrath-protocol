//! Build-12340 world login/logout and liveness bodies.
//!
//! All scalar words are little-endian. CmsgPing and time-sync response contain two
//! independent u32 words (8 bytes); pong, time-sync request and trigger-movie
//! contain one (4 bytes). Login time/speed contains packed time, raw float bits
//! and a holiday-offset word (12 bytes). Logout response always contains a raw
//! result u32 and instant u8 (5 bytes), regardless of their values. Remaining
//! admitted messages have exactly empty bodies. BOOTME has a reviewed
//! catalog-only disposition, not an admitted body codec.
//!
//! Complete decoders reject truncation and trailing bytes without modifying
//! input or returning partial messages. Encoders reserve exact fixed capacity
//! and expose owned output only on success; no external writer or cipher state
//! changes. Native permissive readers do not establish native EOF rejection.
//! Counter matching, clock arithmetic, logout policy and content lookup belong
//! to callers. Framing and encryption remain separate.
//!
//! ```
//! use wrath_protocol::world::messages::liveness::CmsgPing;
//!
//! let request = CmsgPing {
//!     sequence: 0x1122_3344,
//!     latency_ms: 0x5566_7788,
//! };
//! let body = request.encode_body()?;
//! assert_eq!(body, [0x44, 0x33, 0x22, 0x11, 0x88, 0x77, 0x66, 0x55]);
//! assert_eq!(CmsgPing::decode_body(&body)?, request);
//! # Ok::<(), wrath_protocol::world::messages::liveness::LivenessError>(())
//! ```

pub use self::error::LivenessError;
pub use self::keep_alive::CmsgKeepAlive;
pub use self::login_time::SmsgLoginSettimespeed;
pub use self::logout_cancel::CmsgLogoutCancel;
pub use self::logout_cancel_ack::SmsgLogoutCancelAck;
pub use self::logout_complete::SmsgLogoutComplete;
pub use self::logout_request::CmsgLogoutRequest;
pub use self::logout_response::SmsgLogoutResponse;
pub use self::logout_result::LogoutResult;
pub use self::movie_complete::CmsgCompleteMovie;
pub use self::ping::CmsgPing;
pub use self::player_logout::CmsgPlayerLogout;
pub use self::pong::SmsgPong;
pub use self::time_sync_request::SmsgTimeSyncRequest;
pub use self::time_sync_response::CmsgTimeSyncResponse;
pub use self::trigger_movie::SmsgTriggerMovie;

mod error;
mod keep_alive;
mod login_time;
mod logout_cancel;
mod logout_cancel_ack;
mod logout_complete;
mod logout_request;
mod logout_response;
mod logout_result;
mod movie_complete;
mod ping;
mod player_logout;
mod pong;
mod time_sync_request;
mod time_sync_response;
mod trigger_movie;
