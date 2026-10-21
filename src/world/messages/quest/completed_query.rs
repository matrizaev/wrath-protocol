//! Completed-quests query (`CMSG_QUERY_QUESTS_COMPLETED`, opcode `0x0500`).

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Empty client request for its completed-quest list.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgQueryQuestsCompleted;

impl CmsgQueryQuestsCompleted {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0500;

    /// Creates the request.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes a complete empty body.
    ///
    /// # Errors
    /// Returns a typed trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let reader = Reader::new(input);
        reader.finish()?;
        Ok(Self)
    }

    /// Returns exact empty-body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, QuestError> {
        Ok(0)
    }

    /// Encodes an empty body without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        let writer = Writer::with_capacity(0)?;
        Ok(writer.finish())
    }
}
