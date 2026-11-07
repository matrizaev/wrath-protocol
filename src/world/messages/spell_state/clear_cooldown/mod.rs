//! `SMSG_CLEAR_COOLDOWN` (S→C, opcode `0x01DE`).

use super::super::spell_cast::SpellId;
use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Clears one spell cooldown for a full-GUID target.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgClearCooldown {
    spell: SpellId,
    target: Guid,
}

impl SmsgClearCooldown {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01DE;

    /// Constructs notification.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(spell: SpellId, target: Guid) -> Result<Self, SpellStateError> {
        Ok(Self { spell, target })
    }

    /// Returns spell identifier.
    pub const fn spell(self) -> SpellId {
        self.spell
    }

    /// Returns full target GUID.
    pub const fn target(self) -> Guid {
        self.target
    }

    /// Decodes exact body: `u32 spell, u64 target GUID`.
    /// # Errors
    ///
    /// Returns an error if input is truncated, has trailing bytes, or violates the body layout.
    pub fn decode_body(input: &[u8]) -> Result<Self, SpellStateError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, SpellStateError> {
        let spell = SpellId::new(reader.read_u32_le()?);
        let target = Guid::read_full(reader)?;
        Self::try_new(spell, target)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(12)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.spell.value())?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }
}
