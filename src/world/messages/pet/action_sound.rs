//! Pet action-sound notification (`SMSG_PET_ACTION_SOUND`, opcode `0x0324`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server notification with full pet GUID and raw talk-reason word.
///
/// Unknown reason values are preserved. Native branches on this word, while
/// wowm names only values 0 and 1; neither application behavior nor enum
/// membership narrows wire decoding.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetActionSound {
    pet: Guid,
    reason: u32,
}

impl SmsgPetActionSound {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0324;

    /// Creates a notification preserving raw talk-reason word.
    pub const fn new(pet: Guid, reason: u32) -> Self {
        Self { pet, reason }
    }

    /// Returns the complete pet GUID.
    pub const fn pet(&self) -> Guid {
        self.pet
    }

    /// Returns raw talk-reason word.
    #[must_use]
    pub const fn reason(&self) -> u32 {
        self.reason
    }

    /// Decodes one complete 12-byte body.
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
        let pet = Guid::new(reader.read_u64_le()?);
        let reason = reader.read_u32_le()?;
        Ok(Self { pet, reason })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(12)
    }

    /// Encodes full GUID and raw reason as little-endian words without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u64_le(self.pet.value())?;
        writer.write_u32_le(self.reason)?;
        Ok(writer.finish())
    }
}
