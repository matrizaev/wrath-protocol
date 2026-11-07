//! `SMSG_TOTEM_CREATED` (S→C, opcode `0x0413`).

use super::super::spell_cast::SpellId;
use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Totem-created body from `AzerothCore` writer and pinned declaration.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgTotemCreated {
    slot: u8,
    totem: Guid,
    duration: u32,
    spell: SpellId,
}

impl SmsgTotemCreated {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0413;

    /// Constructs body without gameplay-range validation.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(
        slot: u8,
        totem: Guid,
        duration: u32,
        spell: SpellId,
    ) -> Result<Self, SpellStateError> {
        Ok(Self {
            slot,
            totem,
            duration,
            spell,
        })
    }

    /// Returns raw totem slot.
    #[must_use]
    pub const fn slot(self) -> u8 {
        self.slot
    }

    /// Returns full totem GUID.
    pub const fn totem(self) -> Guid {
        self.totem
    }

    /// Returns raw duration word.
    #[must_use]
    pub const fn duration(self) -> u32 {
        self.duration
    }

    /// Returns spell identifier.
    pub const fn spell(self) -> SpellId {
        self.spell
    }

    /// Decodes exact 17-byte body.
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
        let slot = reader.read_u8()?;
        let totem = Guid::read_full(reader)?;
        let duration = reader.read_u32_le()?;
        let spell = SpellId::new(reader.read_u32_le()?);
        Self::try_new(slot, totem, duration, spell)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(17)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.slot)?;
        writer.write_u64_le(self.totem.value())?;
        writer.write_u32_le(self.duration)?;
        writer.write_u32_le(self.spell.value())?;
        Ok(writer.finish())
    }
}
