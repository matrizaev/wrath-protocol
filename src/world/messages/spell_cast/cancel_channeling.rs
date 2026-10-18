//! Wire message `CMSG_CANCEL_CHANNELLING` (C→S, opcode `0x013B`).

use super::{SpellCastError, SpellId};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client channel-cancellation request (`CMSG_CANCEL_CHANNELLING`, C→S).
///
/// Body: raw spell ID u32 little-endian (4 bytes). Native sender writes no
/// cast counter; gameplay meaning remains caller-owned.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCancelChanneling {
    spell_id: SpellId,
}

impl CmsgCancelChanneling {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x013B;

    /// Constructs a channel-cancellation body.
    ///
    /// # Errors
    /// This message has no coupled wire invariants and currently returns no errors.
    pub fn try_new(spell_id: SpellId) -> Result<Self, SpellCastError> {
        Ok(Self { spell_id })
    }

    /// Returns raw spell identifier.
    pub const fn spell_id(self) -> SpellId {
        self.spell_id
    }

    /// Decodes one complete four-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellCastError> {
        let mut reader = Reader::new(input);
        let spell_id = SpellId::new(reader.read_u32_le()?);
        reader.finish()?;
        Self::try_new(spell_id)
    }

    /// Returns exact body length, four bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellCastError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.spell_id.value())?;
        Ok(writer.finish())
    }
}
