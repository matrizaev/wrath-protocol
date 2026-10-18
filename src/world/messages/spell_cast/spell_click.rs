//! Wire message `CMSG_SPELLCLICK` (C→S, opcode `0x03F8`).

use super::SpellCastError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client spell-click request (`CMSG_SPELLCLICK`, C→S).
///
/// Body: target GUID as one full little-endian u64 (8 bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSpellClick {
    target: Guid,
}

impl CmsgSpellClick {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x03F8;

    /// Constructs a spell-click body.
    ///
    /// # Errors
    /// This message has no coupled wire invariants and currently returns no errors.
    pub fn try_new(target: Guid) -> Result<Self, SpellCastError> {
        Ok(Self { target })
    }

    /// Returns target GUID.
    pub const fn target(self) -> Guid {
        self.target
    }

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let target = Guid::read_full(&mut reader)?;
        reader.finish()?;
        Self::try_new(target)
    }

    /// Returns exact body length, eight bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }

    /// Encodes complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }
}
