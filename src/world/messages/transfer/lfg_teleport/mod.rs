//! Wire message: `CMSG_LFG_TELEPORT` (C→S, opcode `0x0370`).

use super::TeleportError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// `CMSG_LFG_TELEPORT` (0370, C→S): one raw control octet.
/// No selected suffix or closed enum; caller interprets in/out policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLfgTeleport {
    control: u8,
}
impl CmsgLfgTeleport {
    /// Client opcode.
    pub const OPCODE: u32 = 0x0370;
    /// Retains every bit of the raw control octet.
    pub const fn new(control: u8) -> Self {
        Self { control }
    }
    /// Raw control, without server-specific bool conversion.
    #[must_use]
    pub const fn control(&self) -> u8 {
        self.control
    }
    /// Decodes exactly one body; input unchanged on failure.
    /// # Errors
    /// Returns truncation or trailing-byte failures.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        let mut r = Reader::new(input);
        let v = Self::new(r.read_u8()?);
        r.finish()?;
        Ok(v)
    }
    /// Exact body size excluding opcode/header.
    /// # Errors
    /// None; fixed one-byte representation.
    pub const fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(1)
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(1)?;
        w.write_u8(self.control)?;
        Ok(w.finish())
    }
}
