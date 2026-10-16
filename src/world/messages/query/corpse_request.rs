//! `MSG_CORPSE_QUERY_Client` (C→S, opcode 0x0216): empty body.

use super::QueryError;
use crate::codec::reader::Reader;

/// Empty corpse-location request, independent of the server reply layout.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgCorpseQueryClient;

impl MsgCorpseQueryClient {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0216;

    /// Constructs request.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes complete empty body without changing caller state.
    ///
    /// # Errors
    ///
    /// Rejects trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Returns exact body length, zero.
    ///
    /// # Errors
    ///
    /// Infallible.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(0)
    }

    /// Encodes empty body without state changes.
    ///
    /// # Errors
    ///
    /// Infallible.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        Ok(Vec::new())
    }
}
