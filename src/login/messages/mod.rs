//! Complete typed login message payloads and packet codecs.

pub use self::result::{LoginFailure, LoginResult, LoginResultError};

/// Client proofs, server proof results, and security-proof values.
pub mod logon_proof;
/// Client survey-result packet and binary report.
pub mod survey;

/// Client-to-server logon and reconnect challenge requests.
pub mod challenge_request;
/// Server-to-client logon challenge replies and security extensions.
pub mod logon_challenge_reply;
/// Server reconnect replies and client reconnect proofs.
pub mod reconnect;
/// Lossless login result and failure values shared by login reply codecs.
pub mod result;
