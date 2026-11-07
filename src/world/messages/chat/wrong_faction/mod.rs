//! Wrong-faction chat notice (`SMSG_CHAT_WRONG_FACTION`, opcode `0x0219`).

use super::ChatError;
use crate::codec::reader::Reader;

/// Empty server notice indicating chat could not cross faction boundary.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgChatWrongFaction;

impl SmsgChatWrongFaction {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0219;

    /// Decodes the native empty body.
    ///
    /// Native `OnPlayerEvent` dispatch performs its error action without reading
    /// body fields; `AzerothCore`'s `SendWrongFactionNotice` sends zero bytes.
    ///
    /// # Errors
    /// Returns an error if input contains any bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ChatError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Decodes the empty message without consuming shared-reader bytes.
    pub(crate) fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
    }

    /// Empty body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes the empty body.
    ///
    /// # Errors
    /// This operation has no error path because it writes no bytes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ChatError> {
        Ok(Vec::new())
    }
}
