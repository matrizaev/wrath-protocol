//! Wire message: `SMSG_LFG_TELEPORT_DENIED` (S→C, opcode `0x0200`).

use super::TeleportError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// `SMSG_LFG_TELEPORT_DENIED` (0200, S→C): full-width raw u32 error,4 bytes.
/// Error catalog does not select a suffix; unknown values are preserved.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLfgTeleportDenied {
    error: u32,
}
impl SmsgLfgTeleportDenied {
    /// Server opcode.
    pub const OPCODE: u16 = 0x0200;
    /// Retains raw error metadata, without catalog/eligibility filtering.
    pub const fn new(error: u32) -> Self {
        Self { error }
    }
    /// Raw full-width error word.
    #[must_use]
    pub const fn error(&self) -> u32 {
        self.error
    }
    /// Decodes exactly one body; caller input unchanged on failure.
    /// # Errors
    /// Returns boundary failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        let mut r = Reader::new(input);
        let message = Self::decode_from_reader(&mut r)?;
        r.finish()?;
        Ok(message)
    }
    pub(crate) fn decode_from_reader(r: &mut Reader<'_>) -> Result<Self, TeleportError> {
        Ok(Self::new(r.read_u32_le()?))
    }
    /// Exact body size excluding opcode/header.
    /// # Errors
    /// None; fixed4-byte representation.
    pub const fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(4)
    }
    /// Encodes fresh output; failure exposes no partial bytes.
    /// # Errors
    /// Returns capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(4)?;
        w.write_u32_le(self.error)?;
        Ok(w.finish())
    }
}
