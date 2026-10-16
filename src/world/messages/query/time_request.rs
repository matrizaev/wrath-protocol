//! `CMSG_QUERY_TIME` (C→S, opcode 0x01CE): empty body.

use super::QueryError;
use crate::codec::reader::Reader;

/// Empty query for server time. No clock policy is imposed.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQueryTime;

impl CmsgQueryTime {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x01CE;

    /// Constructs query.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes complete empty body.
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
