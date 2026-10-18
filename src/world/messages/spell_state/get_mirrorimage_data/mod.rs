//! `CMSG_GET_MIRRORIMAGE_DATA` (C→S, opcode `0x0401`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Requests mirror-image appearance data for a full-GUID target.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGetMirrorimageData {
    target: Guid,
}

impl CmsgGetMirrorimageData {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0401;

    /// Constructs request.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(target: Guid) -> Result<Self, SpellStateError> {
        Ok(Self { target })
    }

    /// Returns requested target GUID.
    pub const fn target(self) -> Guid {
        self.target
    }

    /// Decodes exact eight-byte body.
    /// # Errors
    ///
    /// Returns an error if input is truncated, has trailing bytes, or violates the body layout.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let target = Guid::read_full(&mut reader)?;
        reader.finish()?;
        Self::try_new(target)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(8)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }
}
