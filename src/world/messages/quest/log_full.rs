//! Quest-log-full notification (`SMSG_QUESTLOG_FULL`, opcode `0x0195`).

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server notification that quest log has no free slot.
///
/// The wire body is empty. Native and wowdecomp handlers display the error
/// without reading body fields; `AzerothCore` sends a zero-field packet and the
/// pinned `wow_messages` declaration is empty. Native trailing-byte behavior is
/// not established; this decoder rejects suffix bytes under the complete-body
/// API contract.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQuestLogFull;

impl SmsgQuestLogFull {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0195;

    /// Creates a quest-log-full notification.
    pub const fn new() -> Self {
        Self
    }

    /// Decodes one complete empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, QuestError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader);
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes the empty body.
    ///
    /// # Errors
    /// Returns an output-allocation error.
    pub fn encode_body(&self) -> Result<Vec<u8>, QuestError> {
        Ok(Writer::with_capacity(0)?.finish())
    }
}
