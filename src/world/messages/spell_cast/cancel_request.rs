//! Wire message `CMSG_CANCEL_CAST` (C→S, opcode `0x012F`).

use super::{SpellCastError, SpellId};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client cast-cancellation request (`CMSG_CANCEL_CAST`, C→S, opcode `0x012F`).
///
/// Body: raw cancel counter u8, then raw spell ID u32 little-endian (5 bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCancelCast {
    cancel_count: u8,
    spell_id: SpellId,
}

impl CmsgCancelCast {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x012F;

    /// Constructs a request without interpreting the counter or spell ID.
    ///
    /// # Errors
    /// This message has no coupled wire invariants and currently returns no errors.
    pub fn try_new(cancel_count: u8, spell_id: SpellId) -> Result<Self, SpellCastError> {
        Ok(Self {
            cancel_count,
            spell_id,
        })
    }

    /// Returns the raw cast-cancellation counter.
    #[must_use]
    pub const fn cancel_count(self) -> u8 {
        self.cancel_count
    }

    /// Returns the raw spell identifier.
    pub const fn spell_id(self) -> SpellId {
        self.spell_id
    }

    /// Decodes exactly one complete five-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let cancel_count = reader.read_u8()?;
        let spell_id = SpellId::new(reader.read_u32_le()?);
        reader.finish()?;
        Self::try_new(cancel_count, spell_id)
    }

    /// Returns the exact body length, five bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        5
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u8(self.cancel_count)?;
        writer.write_u32_le(self.spell_id.value())?;
        Ok(writer.finish())
    }
}
