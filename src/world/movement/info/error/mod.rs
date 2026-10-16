use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Shared movement construction and byte-codec failures.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum MovementInfoError {
    /// A selected field is missing or an unselected field is present.
    #[error(
        "movement field {field} presence {present} disagrees with flags {flags:#010x}/{extra_flags:#06x}; expected {expected}"
    )]
    ConditionalField {
        /// Conditional field name.
        field: &'static str,
        /// Raw primary mask.
        flags: u32,
        /// Raw extra mask.
        extra_flags: u16,
        /// Presence required by the masks.
        expected: bool,
        /// Supplied presence.
        present: bool,
    },
    /// Truncated or trailing input.
    #[error(transparent)]
    Read(#[from] ReadError),
    /// Output capacity or size failure.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// Packed GUID or vector byte failure.
    #[error(transparent)]
    Primitive(#[from] PrimitiveError),
}
