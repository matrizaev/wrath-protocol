//! Group-disband request body.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client group-disband request (`CMSG_GROUP_DISBAND`, C→S, opcode `0x007B`).
/// Native sender writes only the opcode.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGroupDisband;

impl CmsgGroupDisband {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x007B;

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
