//! Build-12340 world authentication challenge/session and addon messages.
//!
//! These codecs validate wire structure only. They do not establish account
//! existence, identity, authorization, addon trust, or session state.

pub use self::addon_info::{AddonInfo, AddonKeyData, AddonRecord, BannedAddon};
pub use self::challenge::AuthChallenge;
pub use self::error::AuthenticationError;
pub use self::response::{AuthResponse, AuthResponseBody, AuthSuccess, AuthSystemErrorExtension};
pub use self::session::{AuthAddon, AuthSession, AuthSessionFields, PreparedAuthSessionBody};

mod addon_info;
mod challenge;
mod error;
mod response;
mod session;
