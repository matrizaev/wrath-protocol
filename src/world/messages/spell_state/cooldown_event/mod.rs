//! `SMSG_COOLDOWN_EVENT` (S→C, opcode `0x0135`).

use super::super::spell_cast::SpellId;
use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Spell cooldown activation (`SMSG_COOLDOWN_EVENT`, S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCooldownEvent {
    spell: SpellId,
    guid: Guid,
}

impl SmsgCooldownEvent {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0135;

    /// Constructs body from raw spell ID and full GUID.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(spell: SpellId, guid: Guid) -> Result<Self, SpellStateError> {
        Ok(Self { spell, guid })
    }

    /// Returns spell identifier.
    pub const fn spell(self) -> SpellId {
        self.spell
    }

    /// Returns full GUID.
    pub const fn guid(self) -> Guid {
        self.guid
    }

    /// Decodes exact body: `u32 spell, u64 GUID`.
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
        let guid = Guid::read_full(reader)?;
        Self::try_new(spell, guid)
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
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
