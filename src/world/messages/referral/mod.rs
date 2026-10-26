//! Refer-a-friend expiry, level-grant, and failure bodies owned by SPEC-060.

pub use self::error::ReferralError;
pub use self::expiry::SmsgReferAFriendExpired;
pub use self::failure::{ReferAFriendFailureCode, SmsgReferAFriendFailure};
pub use self::level_grant::{CmsgAcceptLevelGrant, CmsgGrantLevel, SmsgProposeLevelGrant};

mod error;
mod expiry;
mod failure;
mod level_grant;
