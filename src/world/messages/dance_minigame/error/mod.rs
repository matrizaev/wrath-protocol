use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding, validating, sizing, or encoding a dance/minigame body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum DanceMinigameError {
    /// Input was truncated or had trailing bytes.
    #[error("dance/minigame body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output size calculation or reservation failed.
    #[error("dance/minigame body write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared GUID or raw-string handling failed.
    #[error("dance/minigame wire primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// A counted move array could not reserve storage after feasibility checks.
    #[error("could not reserve dance move records")]
    Allocation {
        /// Standard-library reservation failure.
        #[source]
        source: TryReserveError,
    },
    /// A selector has no evidenced body layout.
    #[error("unsupported {selector} layout selector {value:#04x}")]
    UnsupportedLayout {
        /// Name of the selector field.
        selector: &'static str,
        /// Original raw selector value.
        value: u8,
    },
    /// State selector and optional setup byte disagree.
    #[error(
        "minigame setup state {state} requires state-2 value presence {required}, got {present}"
    )]
    SetupTailMismatch {
        /// Raw state selector.
        state: u8,
        /// Whether state 2 requires a tail byte.
        required: bool,
        /// Whether the constructed message has a tail byte.
        present: bool,
    },
    /// Notification flags and selected branch disagree.
    #[error(
        "dance notification flags {flags:#010x} select error branch {required}, got dance branch {dance_branch}"
    )]
    NotificationBranchMismatch {
        /// Raw flags word.
        flags: u32,
        /// Whether bit 3 selects error form.
        required: bool,
        /// Whether supplied form is normal dance form.
        dance_branch: bool,
    },
    /// Dance response high-bit selector and selected branch disagree.
    #[error("dance response id {dance_id:#010x} does not match selected branch")]
    ResponseBranchMismatch {
        /// Raw dance ID supplied to the constructor.
        dance_id: u32,
    },
    /// Count of dance moves cannot fit its u32 wire field.
    #[error("dance move count {count} exceeds u32 wire width")]
    MoveCountOverflow {
        /// Supplied move count.
        count: usize,
    },
    /// Encoded body size arithmetic overflowed.
    #[error("dance/minigame body length overflow for {field}")]
    LengthOverflow {
        /// Field or operation whose size calculation overflowed.
        field: &'static str,
    },
}
