//! `SMSG_PLAY_SPELL_VISUAL` (S→C, opcode `0x01F3`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Spell visual kit notification with full GUID and raw kit ID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPlaySpellVisual {
    unit: Guid,
    visual_kit: u32,
}

impl SmsgPlaySpellVisual {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01F3;

    /// Constructs visual notification.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(unit: Guid, visual_kit: u32) -> Result<Self, SpellStateError> {
        Ok(Self { unit, visual_kit })
    }

    /// Returns full unit GUID.
    pub const fn unit(self) -> Guid {
        self.unit
    }

    /// Returns raw visual-kit ID.
    #[must_use]
    pub const fn visual_kit(self) -> u32 {
        self.visual_kit
    }

    /// Decodes exact body: full GUID followed by u32 kit ID.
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
        let unit = Guid::read_full(reader)?;
        let visual_kit = reader.read_u32_le()?;
        Self::try_new(unit, visual_kit)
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
        writer.write_u64_le(self.unit.value())?;
        writer.write_u32_le(self.visual_kit)?;
        Ok(writer.finish())
    }
}
