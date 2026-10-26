//! `CMSG_GMTICKET_DELETETICKET` (C→S, opcode `0x0217`).

use crate::codec::reader::Reader;
use crate::world::messages::gamemaster::GameMasterError;

/// Empty request to delete the caller's game-master ticket.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGmTicketDeleteTicket;

impl CmsgGmTicketDeleteTicket {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0217;

    /// Decodes exactly one empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte failure for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, GameMasterError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Returns exact body length, always zero.
    ///
    /// # Errors
    /// The constant length cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, GameMasterError> {
        Ok(0)
    }

    /// Encodes the empty body without allocation.
    ///
    /// # Errors
    /// This operation has no failure case.
    pub fn encode_body(&self) -> Result<Vec<u8>, GameMasterError> {
        Ok(Vec::new())
    }
}
