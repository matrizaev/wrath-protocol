//! Pet learned/unlearned spell notifications (`0x0499` and `0x049A`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server notification that pet spell was learned.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetLearnedSpell {
    spell: u32,
}

impl SmsgPetLearnedSpell {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0499;

    /// Creates a learned-spell notification with raw spell identifier.
    pub const fn new(spell: u32) -> Self {
        Self { spell }
    }

    /// Returns raw spell identifier.
    #[must_use]
    pub const fn spell(&self) -> u32 {
        self.spell
    }

    /// Decodes one complete four-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PetError> {
        let spell = reader.read_u32_le()?;
        Ok(Self { spell })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(4)
    }

    /// Encodes the raw spell identifier as little-endian u32 without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.spell)?;
        Ok(writer.finish())
    }
}

/// Server notification that pet spell was unlearned.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetUnlearnedSpell {
    spell: u32,
}

impl SmsgPetUnlearnedSpell {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x049A;

    /// Creates an unlearned-spell notification with raw spell identifier.
    pub const fn new(spell: u32) -> Self {
        Self { spell }
    }

    /// Returns raw spell identifier.
    #[must_use]
    pub const fn spell(&self) -> u32 {
        self.spell
    }

    /// Decodes one complete four-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PetError> {
        let spell = reader.read_u32_le()?;
        Ok(Self { spell })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(4)
    }

    /// Encodes the raw spell identifier as little-endian u32 without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.spell)?;
        Ok(writer.finish())
    }
}
