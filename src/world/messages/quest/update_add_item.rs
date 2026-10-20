//! Quest item progress notification (`SMSG_QUESTUPDATE_ADD_ITEM`, opcode `0x019A`).

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Empty server quest-item progress notification.
///
/// The pinned `AzerothCore` 3.3.5 writer sends an empty body and comments that
/// item ID/count payload is not required by the client. The pinned wowm
/// declaration conflicts by specifying two `u32` fields; the empty layout is
/// provisional, selected from `AzerothCore` because reviewed native evidence
/// establishes no receiver for this opcode.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestUpdateAddItem;

impl SmsgQuestUpdateAddItem {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x019A;

    /// Creates an empty quest-item progress notification.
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
