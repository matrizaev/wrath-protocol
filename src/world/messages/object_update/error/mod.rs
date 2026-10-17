use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;
use crate::world::movement::info::MovementInfoError;
use crate::world::update::fields::UpdateFieldError;

/// Failure while decoding or encoding object-update message bodies.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ObjectUpdateError {
    /// Truncated input, forbidden trailing bytes, or shared reader failure.
    #[error("object-update body read failed: {0}")]
    Read(#[from] ReadError),
    /// Checked output size, capacity, or buffer allocation failed.
    #[error("object-update body write failed: {0}")]
    Write(#[from] WriteError),
    /// Packed or full GUID/vector primitive failed.
    #[error("object-update primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Nested shared `MovementInfo` record failed.
    #[error("object-update MovementInfo failed: {0}")]
    MovementInfo(#[from] MovementInfoError),
    /// Sparse raw update-field record failed.
    #[error("object-update values failed: {0}")]
    UpdateFields(#[from] UpdateFieldError),
    /// A wire-controlled collection could not reserve storage.
    #[error("could not reserve object-update storage")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// An update selector has no sizeable build-12340 body layout.
    #[error("unsupported object-update selector {value:#04x}")]
    UnknownUpdateType {
        /// Raw selector byte from the packet.
        value: u8,
    },
    /// Selector 4 is only valid as the first counted record.
    #[error("OUT_OF_RANGE_OBJECTS selector is only valid as first record, found at index {index}")]
    OutOfRangeNotFirst {
        /// Zero-based record position containing the forbidden selector.
        index: usize,
    },
    /// A conditionally selected record was inconsistent with its flags.
    #[error(
        "object-update field {field} presence {present} disagrees with flags {flags:#010x}; expected {expected}"
    )]
    ConditionalField {
        /// Conditional field or record body name.
        field: &'static str,
        /// Raw selector/update flags relevant to this condition.
        flags: u32,
        /// Presence required by the flags.
        expected: bool,
        /// Supplied field presence.
        present: bool,
    },
    /// Create-record primary body disagrees with native flag precedence.
    #[error("create movement body is {actual}, expected {expected} for flags {flags:#06x}")]
    InvalidUpdateBody {
        /// Raw create-record `UpdateFlag` word.
        flags: u16,
        /// Body kind required by native precedence.
        expected: &'static str,
        /// Supplied body kind.
        actual: &'static str,
    },
    /// Create-object spline facing variant disagrees with native selector priority.
    #[error("create-spline facing is {actual}, expected {expected} for flags {flags:#010x}")]
    SplineFacing {
        /// Raw create-spline flags.
        flags: u32,
        /// Facing variant selected by native precedence.
        expected: &'static str,
        /// Supplied facing variant.
        actual: &'static str,
    },
}
