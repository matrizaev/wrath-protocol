//! Wire message: `SMSG_SUMMON_CANCEL` (`0x0424`), S→C.

use super::PresentationError;
use crate::codec::reader::Reader;

/// Notifies the client to cancel the pending summon presentation
/// (`SMSG_SUMMON_CANCEL`, S→C, `0x0424`). Its active native handler performs
/// the cancel event without reading body fields.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSummonCancel;

impl SmsgSummonCancel {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0424;

    /// Decodes only an empty complete body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input. This is local
    /// complete-body API policy, not a claim about native frame-boundary rules.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader);
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
    }

    /// Returns exact zero-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(0)
    }

    /// Encodes an empty body.
    ///
    /// # Errors
    /// This empty-body operation cannot fail.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        Ok(Vec::new())
    }
}
