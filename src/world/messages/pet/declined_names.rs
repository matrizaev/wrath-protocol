//! Shared conditional declined-pet-name wire representation.

use std::num::NonZeroU8;

use crate::types::WireCString;

/// Conditional declined-name tail; nonzero selector values are preserved.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum PetNameDeclinedNames {
    /// No declined names follow the selector byte.
    NotIncluded,
    /// Five NUL-terminated names follow a nonzero selector byte.
    Included {
        /// Raw nonzero selector byte from the wire.
        selector: NonZeroU8,
        /// Five declined-name byte strings in wire order.
        names: [WireCString; 5],
    },
}
