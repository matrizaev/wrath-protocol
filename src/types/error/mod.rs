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
    /// A value exceeds its native wire width.
    #[error("{field} value {actual} exceeds maximum {maximum}")]
    WidthOverflow {
        /// Field whose native width was exceeded.
        field: &'static str,
        /// Supplied value.
        actual: u64,
        /// Largest representable value.
        maximum: u64,
    },
    /// One packed component is outside its signed wire range.
    #[error("{component} component {actual} is outside {min}..={max}")]
    ComponentOutOfRange {
        /// Component name.
        component: &'static str,
        /// Supplied signed component.
        actual: i16,
        /// Smallest representable component.
        min: i16,
        /// Largest representable component.
        max: i16,
    },
    /// A sized-NUL string declared an empty span, which cannot contain its NUL.
    #[error("sized-NUL string length {actual} cannot contain a terminator")]
    InvalidSizedNulLength {
        /// Declared byte count, including terminator.
        actual: u32,
    },
    /// A counted-NUL string's final declared byte was not NUL.
    #[error("invalid sized-NUL terminator at byte {offset}: found {actual:#04x}")]
    InvalidTerminator {
        /// Offset of the required terminator.
        offset: usize,
        /// Actual final byte.
        actual: u8,
    },
    /// Owned primitive storage could not be reserved.
    #[error("could not reserve wire primitive storage")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
}
