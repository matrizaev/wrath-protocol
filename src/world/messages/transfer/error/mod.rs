use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;
use crate::world::movement::info::MovementInfoError;

/// Transfer/teleport body failures; no partial caller output or state mutation.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum TeleportError {
    /// Checked input boundary failure.
    #[error(transparent)]
    Read(#[from] ReadError),
    /// Checked output capacity/length failure.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// GUID, vector or raw wire-string failure.
    #[error(transparent)]
    Primitive(#[from] PrimitiveError),
    /// Invalid nested movement in a server teleport body.
    #[error("invalid teleport movement information")]
    Movement(#[from] MovementInfoError),
    /// Abort argument presence does not match the reason-selected layout.
    #[error("transfer abort reason {reason:#04x} has invalid argument presence {argument_present}")]
    AbortArgument {
        /// Original reason selector.
        reason: u8,
        /// Whether an argument was supplied.
        argument_present: bool,
    },
}
