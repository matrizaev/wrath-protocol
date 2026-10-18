//! Wire message: `CMSG_HEARTH_AND_RESURRECT` (C→S, opcode `0x049C`).

use super::DeathError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Hearth-and-resurrect request (`CMSG_HEARTH_AND_RESURRECT`, C→S); body is empty.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgHearthAndResurrect;

impl CmsgHearthAndResurrect {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x049C;

    /// Constructs the empty request.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes an empty complete body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, DeathError> {
        Reader::new(input).finish()?;
        Ok(Self::new())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This empty body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, DeathError> {
        Ok(0)
    }

    /// Encodes an empty body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, DeathError> {
        Ok(Writer::with_capacity(0)?.finish())
    }
}
