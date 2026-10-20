//! Provisional stand-state message bodies owned by SPEC-043.

pub use self::error::SocialError;
pub use self::stand_state::{CmsgStandStateChange, SmsgStandStateUpdate};

mod error;
mod stand_state;
