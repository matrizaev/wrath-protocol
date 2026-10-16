use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Taxi/mount body failures. No partial output or caller-state mutation.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum TaxiError {
    /// Checked input boundary failure.
    #[error(transparent)]
    Read(#[from] ReadError),
    /// Checked output capacity/length failure.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// GUID encoding failure.
    #[error(transparent)]
    Primitive(#[from] PrimitiveError),
    /// Menu fields must be present exactly when display is nonzero.
    #[error("taxi display {display:#010x} has invalid menu presence {menu_present}")]
    MenuPresence {
        /// Original display word.
        display: u32,
        /// Whether GUID/node fields were supplied.
        menu_present: bool,
    },
    /// Count/size cannot be represented.
    #[error("taxi path length {count} cannot be represented")]
    PathLength {
        /// Requested number of nodes.
        count: usize,
    },
    /// Count cannot fit the remaining enclosing body.
    #[error("taxi node count {count} cannot fit {remaining} remaining bytes")]
    NodeCount {
        /// Declared node count.
        count: u32,
        /// Bytes available for nodes.
        remaining: usize,
    },
    /// Reservation failed after wire feasibility was checked.
    #[error("cannot allocate taxi nodes")]
    Allocation {
        /// Standard allocation failure.
        #[source]
        source: TryReserveError,
    },
}
