//! Complete typed login message payloads and packet codecs.

pub use self::result::{LoginFailure, LoginResult, LoginResultError};

/// Client-to-server logon and reconnect challenge requests.
pub mod challenge_request;
/// Server-to-client logon challenge replies and security extensions.
pub mod logon_challenge_reply;
/// Lossless login result and failure values shared by login reply codecs.
pub mod result;
