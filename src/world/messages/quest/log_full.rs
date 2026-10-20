//! Quest-log-full notification (`SMSG_QUESTLOG_FULL`, opcode `0x0195`).

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Empty server quest-log-full notification.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestLogFull;

impl SmsgQuestLogFull {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0195;

    /// Creates the notification.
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
