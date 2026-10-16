use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;
use crate::world::movement::info::MovementInfoError;
use crate::world::movement::spline::SplineError;

/// Monster/spline body errors; failed complete operations expose no partial output.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum MonsterMovementError {
    /// Checked input boundary failure.
    #[error(transparent)]
    Read(#[from] ReadError),
    /// Checked output capacity/length failure.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// GUID or vector representation failure.
    #[error(transparent)]
    Primitive(#[from] PrimitiveError),
    /// Invalid nested movement information in `CMSG_MOVE_SPLINE_DONE`.
    #[error("invalid movement information in CMSG_MOVE_SPLINE_DONE")]
    Movement(#[from] MovementInfoError),
    /// Invalid nested spline representation, count, or capacity.
    #[error(transparent)]
    Spline(#[from] SplineError),
    /// Unknown layout-discriminating selector; never guessed as NORMAL.
    #[error("unsupported monster move selector {selector:#04x}")]
    Selector {
        /// Raw offending octet.
        selector: u8,
    },
}
