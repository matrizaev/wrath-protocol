//! Build-12340 world authentication challenge/session and addon messages.
//!
//! These codecs validate wire structure only. They do not establish account
//! existence, identity, authorization, addon trust, or session state.

pub use self::addon_info::{AddonKeyData, AddonRecord, BannedAddon, SmsgAddonInfo};
pub use self::challenge::SmsgAuthChallenge;
pub use self::error::AuthenticationError;
pub use self::response::{
    AuthResponseBody, AuthSuccess, AuthSystemErrorExtension, SmsgAuthResponse,
};
pub use self::session::{AuthAddon, AuthSessionFields, CmsgAuthSession, PreparedAuthSessionBody};

mod addon_info;
mod challenge;
mod error;
mod response;
mod session;
