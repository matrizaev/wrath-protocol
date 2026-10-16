use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::{F32Bits, PrimitiveError};

/// Checked monster-move spline representation failures.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SplineError {
    /// Truncated or infeasible byte region.
    #[error(transparent)]
    Read(#[from] ReadError),
    /// Checked length or output failure.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// Primitive representation failure.
    #[error(transparent)]
    Primitive(#[from] PrimitiveError),
    /// Selected section does not match raw flags.
    #[error("spline flags {flags:#010x} disagree with {section}")]
    Presence {
        /// Complete raw flag word.
        flags: u32,
        /// Mismatched section.
        section: &'static str,
    },
    /// Path count cannot be represented by u32 or host size arithmetic.
    #[error("spline count/length overflow")]
    CountOverflow,
    /// Impossible byte count, checked before allocation.
    #[error("spline count {count} requires {needed} bytes, only {remaining} remain")]
    InfeasibleCount {
        /// Raw wire count.
        count: u32,
        /// Required bytes after count.
        needed: usize,
        /// Bytes remaining after count.
        remaining: usize,
    },
    /// Fallible vector reservation failure, distinct from malformed count.
    #[error("cannot allocate spline path")]
    Allocation(#[from] TryReserveError),
    /// Offset cannot be quantized into native signed component width.
    #[error("unencodable packed offset component {component}: {value:?}")]
    Offset {
        /// Axis name.
        component: &'static str,
        /// Original raw floating-point input.
        value: F32Bits,
    },
}
