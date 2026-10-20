//! Provisional client-presentation bodies owned by SPEC-057.

pub use self::audio::{SmsgPlayMusic, SmsgPlaySound};
pub use self::cinematic::{
    CmsgCompleteCinematic, CmsgNextCinematicCamera, CmsgOpeningCinematic, SmsgTriggerCinematic,
};
pub use self::error::PresentationError;

mod audio;
mod cinematic;
mod error;
