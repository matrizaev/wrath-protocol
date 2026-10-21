use thiserror::Error;

use crate::codec::{ReadError, WriteError};
use crate::types::PrimitiveError;

/// Failure decoding, validating, or encoding a build-12340 mail body.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum MailError {
    /// Input truncation, missing NUL terminator, or forbidden trailing bytes.
    #[error("mail body read failed: {0}")]
    Read(#[from] ReadError),
    /// Output allocation or checked write failure.
    #[error("mail body write failed: {0}")]
    Write(#[from] WriteError),
    /// Protocol-string invariant or allocation failure.
    #[error("mail wire value failed: {0}")]
    Primitive(#[from] PrimitiveError),
    /// Count does not fit its native wire width.
    #[error("mail {field} count {count} does not fit u8")]
    CountOverflow {
        /// Count field whose wire-width conversion failed.
        field: &'static str,
        /// Collection length that could not be represented.
        count: usize,
    },
    /// Count does not fit a native u32 wire width.
    #[error("mail {field} count {count} does not fit u32")]
    CountU32Overflow {
        /// Count field whose wire-width conversion failed.
        field: &'static str,
        /// Collection length that could not be represented.
        count: usize,
    },
    /// Checked encoded-length arithmetic failed.
    #[error("mail length arithmetic overflowed for {field}")]
    LengthOverflow {
        /// Field or operation whose size arithmetic overflowed.
        field: &'static str,
    },
    /// Sender identity variant does not match native sender-type selector.
    #[error("mail sender identity does not match sender type {sender_type}")]
    SenderIdentityMismatch {
        /// Raw sender-type selector.
        sender_type: u8,
    },
    /// Result-tail variant does not match raw action/result selectors.
    #[error("mail result tail does not match action {action} and result {result}")]
    ResultTailMismatch {
        /// Raw mail-action selector.
        action: u32,
        /// Raw mail-result selector.
        result: u32,
    },
}
