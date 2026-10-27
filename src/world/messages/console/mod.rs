//! Build-12340 console/developer message bodies admitted by SPEC-062.

pub use self::error::ConsoleError;
pub use self::force_action_show::SmsgForceActionShow;
pub use self::god_mode::SmsgGodmode;

mod error;
mod force_action_show;
mod god_mode;
