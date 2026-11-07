//! `SMSG_GMRESPONSE_DB_ERROR` (S→C, opcode `0x04EE`).

use crate::codec::reader::Reader;
use crate::world::messages::gamemaster::GameMasterError;

/// Empty server notification that ticket-response storage failed.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGmResponseDbError;

impl SmsgGmResponseDbError {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04EE;

    /// Decodes exactly one empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameMasterError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader);
        reader.finish()?;
        Ok(message)
    }

    pub(crate) const fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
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
