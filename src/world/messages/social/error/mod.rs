//! Typed failures for social and stand-state message bodies.

use std::collections::TryReserveError;

use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding or encoding a social message body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SocialError {
    /// Truncated input or forbidden trailing bytes.
    #[error("social body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked-size failure.
    #[error("social body write failed: {0}")]
    Write(#[from] WriteError),
    /// Shared wire-string or primitive construction failure.
    #[error("social wire primitive failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// A WHO count exceeds build-12340 native sender capacity.
    #[error("social count {count} for {field} exceeds native limit {maximum}")]
    InvalidCount {
        /// Counted wire field.
        field: &'static str,
        /// Supplied element count.
        count: usize,
        /// Native sender's maximum element count.
        maximum: usize,
    },
    /// A `CString` exceeds native receiver's bounded destination capacity.
    #[error("social string {field} has {length} bytes; native maximum is {maximum}")]
    InvalidStringLength {
        /// C-string field whose native destination capacity was exceeded.
        field: &'static str,
        /// Content length excluding terminator.
        length: usize,
        /// Maximum content bytes fitting before the required terminator.
        maximum: usize,
    },
    /// A friend-status code and its conditional payload do not match.
    #[error("friend status {status:#04x} does not match its payload")]
    InvalidFriendStatusPayload {
        /// Raw status octet.
        status: u8,
    },
    /// A successful declined-name result omitted its required GUID.
    #[error("successful declined-name result {result:#010x} is missing its GUID")]
    MissingDeclinedNamesGuid {
        /// Raw result u32.
        result: u32,
    },
    /// A contact relation's friend bit and optional friend data do not match.
    #[error("contact relation flags {flags:#010x} do not match friend data")]
    InvalidContactRelation {
        /// Raw relation bitmask.
        flags: u32,
    },
    /// A nonzero friend state omitted its native conditional details.
    #[error("friend state {status:#04x} does not match its details")]
    InvalidFriendState {
        /// Raw friend state octet.
        status: u8,
    },
    /// An account lookup listed accounts despite the zero-count not-found sentinel.
    #[error("SMSG_RWHOIS account list must be nonempty")]
    EmptyRWhoisAccounts,
    /// The account count collides with the native failure sentinel.
    #[error("SMSG_RWHOIS account count collides with failure sentinel 0xFFFF_FFFF")]
    ReservedRWhoisAccountCount,
    /// A counted social message could not reserve vector storage.
    #[error("could not reserve social message storage")]
    Allocation {
        /// Allocation failure returned by the standard library.
        #[source]
        source: TryReserveError,
    },
    /// A social message's encoded length arithmetic overflowed `usize`.
    #[error("social body length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose checked addition/multiplication overflowed.
        field: &'static str,
    },
    /// Complaint selector does not have an evidenced build-12340 tail.
    #[error("unsupported complaint selector {selector:#04x}")]
    UnsupportedComplaintSelector {
        /// Raw selector byte from the body.
        selector: u8,
    },
}
