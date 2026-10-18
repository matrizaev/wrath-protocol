//! `CMSG_CANCEL_AURA` (C→S, opcode `0x0136`).

use super::super::spell_cast::SpellId;
use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client request to cancel aura for spell ID (`CMSG_CANCEL_AURA`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCancelAura {
    spell: SpellId,
}

impl CmsgCancelAura {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0136;

    /// Constructs request without spell-catalog validation.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(spell: SpellId) -> Result<Self, SpellStateError> {
        Ok(Self { spell })
    }

    /// Returns spell identifier.
    pub const fn spell(self) -> SpellId {
        self.spell
    }

    /// Decodes exact four-byte spell ID body.
    /// # Errors
    ///
    /// Returns an error if input is truncated, has trailing bytes, or violates the body layout.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let spell = SpellId::new(reader.read_u32_le()?);
        reader.finish()?;
        Self::try_new(spell)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(4)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.spell.value())?;
        Ok(writer.finish())
    }
}
