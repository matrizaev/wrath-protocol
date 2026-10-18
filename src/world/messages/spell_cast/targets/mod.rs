//! Shared `SpellCastTargets` record used by native spell body codecs.

pub use self::location::TargetLocation;
pub use self::record::{SpellCastTargets, SpellTargetFlags};
pub use self::string::SpellTargetString;

mod location;
mod record;
mod string;
