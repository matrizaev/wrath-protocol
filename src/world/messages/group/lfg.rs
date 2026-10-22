//! Looking-for-group party lock information request body.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Requests party lock information (`CMSG_LFD_PARTY_LOCK_INFO_REQUEST`,
/// C→S, opcode `0x0371`). Native sender emits opcode with an empty body.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLfdPartyLockInfoRequest;

impl CmsgLfdPartyLockInfoRequest {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0371;

    /// Decodes the exact empty request body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Returns exact zero-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes the empty request body.
    ///
    /// # Errors
    /// Returns an output-allocation error.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let writer = Writer::with_capacity(0)?;
        Ok(writer.finish())
    }
}
