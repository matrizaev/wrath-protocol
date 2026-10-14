use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure while validating, decoding, or encoding login realm-list packets.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum RealmListError {
    /// Shared bounded-reader failure.
    #[error("realm-list packet read failed: {0}")]
    Read(#[from] ReadError),
    /// Shared checked-writer failure.
    #[error("realm-list packet write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared wire primitive construction failed.
    #[error("realm-list wire primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Packet opcode differs from realm-list opcode `0x10`.
    #[error("unexpected realm-list opcode {actual:#04x}")]
    UnexpectedOpcode {
        /// Opcode byte found in the packet.
        actual: u8,
    },
    /// Advertised body is shorter than header, count, and footer minimum.
    #[error("realm-list body length {actual} is smaller than minimum {minimum}")]
    InvalidBodyLength {
        /// Advertised body length in bytes.
        actual: usize,
        /// Minimum valid body length.
        minimum: usize,
    },
    /// Realm name or address exceeds its native 255-byte field boundary.
    #[error("realm {field} has {actual} bytes; maximum is {maximum}")]
    RealmStringTooLong {
        /// Realm string field name.
        field: &'static str,
        /// Actual field length excluding its NUL terminator.
        actual: usize,
        /// Maximum field length excluding its NUL terminator.
        maximum: usize,
    },
    /// Realm count cannot be represented by the packet's u16 field.
    #[error("realm count {actual} exceeds maximum {maximum}")]
    TooManyRealms {
        /// Actual number of realms.
        actual: usize,
        /// Maximum representable realm count.
        maximum: usize,
    },
    /// Encoded realm-list body cannot fit its u16 size field.
    #[error("realm-list body length {actual} exceeds maximum {maximum}")]
    BodyTooLong {
        /// Computed body length in bytes.
        actual: usize,
        /// Maximum body length representable by the wire field.
        maximum: usize,
    },
    /// Caller-provided extra flags attempted to set derived `SPECIFY_BUILD` bit.
    #[error("extra realm flags {actual:#04x} include derived bit 0x04")]
    InvalidExtraFlags {
        /// Invalid raw extra flags.
        actual: u8,
    },
    /// Realm count cannot fit its minimum-size records in the bounded region.
    #[error(
        "realm count {count} needs at least {minimum_bytes} record bytes, but {remaining} remain"
    )]
    InfeasibleCount {
        /// Advertised realm count.
        count: usize,
        /// Minimum bytes required for all realm records.
        minimum_bytes: usize,
        /// Bytes available for realm records after header and count.
        remaining: usize,
    },
    /// Decoded realm storage could not be reserved.
    #[error("could not reserve decoded realm-list storage")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// Checked realm-list length arithmetic overflowed.
    #[error("realm-list length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
}
