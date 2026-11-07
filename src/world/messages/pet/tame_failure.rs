//! Wire message: `SMSG_PET_TAME_FAILURE` (S→C, opcode `0x0173`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server notification that pet taming failed (`SMSG_PET_TAME_FAILURE`, `0x0173`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetTameFailure {
    reason: u8,
}

impl SmsgPetTameFailure {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0173;

    /// Creates a failure notification preserving raw reason octet.
    pub const fn new(reason: u8) -> Self {
        Self { reason }
    }

    /// Returns raw reason octet without catalog validation.
    #[must_use]
    pub const fn reason(&self) -> u8 {
        self.reason
    }

    /// Decodes one raw reason octet.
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
        let reason = reader.read_u8()?;
        Ok(Self { reason })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(1)
    }

    /// Encodes raw reason octet.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.reason)?;
        Ok(writer.finish())
    }
}
