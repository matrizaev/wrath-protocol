use thiserror::Error;

/// A resource accounted for independently of native wire validity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Resource {
    /// Logical storage requested by a codec, including temporary buffers.
    AllocationBytes,
    /// Work units defined by the owning codec's documented cost model.
    WorkUnits,
    /// Concurrent nested codec entries below the top-level operation.
    NestingDepth,
}

/// Shared codec infrastructure failures.
///
/// Message, framing, compression, and crypto errors belong to their owning
/// modules and preserve this error as a typed source. Budget exhaustion does
/// not establish that input is malformed.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum CodecError {
    /// Checked size arithmetic could not represent its result.
    #[error("size arithmetic overflow while calculating {context}")]
    LengthOverflow {
        /// The calculation that failed; never an untrusted string.
        context: &'static str,
    },
    /// A caller-selected resource budget would be exceeded.
    #[error("{resource:?} budget exhausted: requested {requested}, remaining {remaining}")]
    BudgetExceeded {
        /// The exhausted resource.
        resource: Resource,
        /// The additional amount requested, not a native wire maximum.
        requested: usize,
        /// The amount available before the failed operation.
        remaining: usize,
    },
}
