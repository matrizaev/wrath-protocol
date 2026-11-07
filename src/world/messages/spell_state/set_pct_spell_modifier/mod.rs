//! `SMSG_SET_PCT_SPELL_MODIFIER` (S→C, opcode `0x0267`).

use super::SpellStateError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Raw percent spell-modifier effect, operation and value fields.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSetPctSpellModifier {
    effect: u8,
    operation: u8,
    value: u32,
}

impl SmsgSetPctSpellModifier {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0267;

    /// Constructs packet preserving unrecognized effect and operation bytes.
    ///
    /// # Errors
    ///
    /// This constructor preserves the supplied wire values and has no failure cases.
    pub fn try_new(effect: u8, operation: u8, value: u32) -> Result<Self, SpellStateError> {
        Ok(Self {
            effect,
            operation,
            value,
        })
    }

    /// Returns raw effect byte.
    #[must_use]
    pub const fn effect(self) -> u8 {
        self.effect
    }

    /// Returns raw operation byte.
    #[must_use]
    pub const fn operation(self) -> u8 {
        self.operation
    }

    /// Returns raw value word.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.value
    }

    /// Decodes exact six-byte body.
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
        let effect = reader.read_u8()?;
        let operation = reader.read_u8()?;
        let value = reader.read_u32_le()?;
        Self::try_new(effect, operation, value)
    }

    /// Returns fixed body length.
    /// # Errors
    ///
    /// The fixed wire length is representable; this method currently returns `Ok`.
    pub fn encoded_body_len(&self) -> Result<usize, SpellStateError> {
        Ok(6)
    }

    /// Encodes body without framing.
    /// # Errors
    ///
    /// Returns an error if encoded size arithmetic overflows or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, SpellStateError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.effect)?;
        writer.write_u8(self.operation)?;
        writer.write_u32_le(self.value)?;
        Ok(writer.finish())
    }
}
