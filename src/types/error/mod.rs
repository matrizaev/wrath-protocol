use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};

/// Failure while constructing a shared protocol wire primitive.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum PrimitiveError {
    /// Shared bounded-reader failure while decoding a primitive.
    #[error("wire primitive read failed: {0}")]
    Read(#[from] ReadError),
    /// Shared checked-writer failure while encoding a primitive.
    #[error("wire primitive write failed: {0}")]
    Write(#[from] WriteError),
    /// A byte string contains NUL before its wire terminator.
    #[error("interior NUL byte at offset {offset}")]
    InteriorNul {
        /// Position of the NUL byte inside the value bytes.
        offset: usize,
    },
    /// A checked primitive length calculation overflowed.
    #[error("wire primitive length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
    /// Owned primitive storage could not be reserved.
    #[error("could not reserve wire primitive storage")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
}
