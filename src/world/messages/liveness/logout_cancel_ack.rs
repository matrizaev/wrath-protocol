//! Wire message: `SMSG_LOGOUT_CANCEL_ACK` (S→C, opcode 0x004F).

use super::LivenessError;
use crate::codec::reader::Reader;

/// Empty logout-cancel acknowledgement.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLogoutCancelAck;

impl SmsgLogoutCancelAck {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x004F;
    /// Constructs the empty message.
    pub const fn new() -> Self {
        Self
    }
    /// Decodes an exactly empty body without modifying input.
    ///
    /// # Errors
    ///
    /// Returns a read error if any trailing bytes exist.
    pub fn decode_body(input: &[u8]) -> Result<Self, LivenessError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader);
        reader.finish()?;
        Ok(value)
    }

    pub(crate) const fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
    }

    /// Returns the exact body size (0).
    ///
    /// # Errors
    ///
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, LivenessError> {
        Ok(0)
    }
    /// Returns empty owned output; no allocation or external state changes.
    ///
    /// # Errors
    ///
    /// This empty-body operation cannot fail.
    pub fn encode_body(&self) -> Result<Vec<u8>, LivenessError> {
        Ok(Vec::new())
    }
}
