//! `CMSG_GMRESPONSE_RESOLVE` (C→S, opcode `0x04F0`).

use crate::codec::reader::Reader;
use crate::world::messages::gamemaster::GameMasterError;

/// Empty request marking the current ticket response resolved.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGmResponseResolve;

impl CmsgGmResponseResolve {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x04F0;

    /// Decodes exactly one empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameMasterError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Returns exact empty-body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes the empty body without allocation.
    ///
    /// # Errors
    /// This operation has no failure case.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameMasterError> {
        Ok(Vec::new())
    }
}
