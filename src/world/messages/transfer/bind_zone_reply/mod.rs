//! Wire message: `SMSG_BINDZONEREPLY` (S→C, opcode `0x0157`).

use super::TeleportError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// `SMSG_BINDZONEREPLY` (0157, S→C): two ordered raw u32 words,8 bytes.
/// Original reader establishes widths/order, not map/area semantic labels.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBindzonereply {
    first: u32,
    second: u32,
}
impl SmsgBindzonereply {
    /// Server opcode.
    pub const OPCODE: u16 = 0x0157;
    /// Retains uninterpreted words without content validation.
    pub const fn new(first: u32, second: u32) -> Self {
        Self { first, second }
    }
    /// First raw word.
    #[must_use]
    pub const fn first(&self) -> u32 {
        self.first
    }
    /// Second raw word.
    #[must_use]
    pub const fn second(&self) -> u32 {
        self.second
    }
    /// Decodes exactly one body; input unchanged on failure.
    /// # Errors
    /// Returns typed boundary failures, including missing second word.
    pub fn decode_body(input: &[u8]) -> Result<Self, TeleportError> {
        let mut r = Reader::new(input);
        let message = Self::decode_from_reader(&mut r)?;
        r.finish()?;
        Ok(message)
    }
    pub(crate) fn decode_from_reader(r: &mut Reader<'_>) -> Result<Self, TeleportError> {
        Ok(Self::new(r.read_u32_le()?, r.read_u32_le()?))
    }
    /// Exact body size excluding opcode/header.
    /// # Errors
    /// None; fixed8-byte representation.
    pub const fn encoded_body_len(&self) -> Result<usize, TeleportError> {
        Ok(8)
    }
    /// Encodes fresh output; no partial output on failure.
    /// # Errors
    /// Returns capacity/write failures.
    pub fn encode_body(&self) -> Result<Vec<u8>, TeleportError> {
        let mut w = Writer::with_capacity(8)?;
        w.write_u32_le(self.first)?;
        w.write_u32_le(self.second)?;
        Ok(w.finish())
    }
}
