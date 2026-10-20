//! Pet aura-cancel request (`CMSG_PET_CANCEL_AURA`, opcode `0x026B`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client request with pet GUID and raw spell identifier.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetCancelAura {
    pet: Guid,
    spell: u32,
}

impl CmsgPetCancelAura {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x026B;

    /// Creates a request with full GUID and raw spell identifier.
    pub const fn new(pet: Guid, spell: u32) -> Self {
        Self { pet, spell }
    }

    /// Returns the full pet GUID.
    pub const fn pet(&self) -> Guid {
        self.pet
    }

    /// Returns the raw spell identifier.
    #[must_use]
    pub const fn spell(&self) -> u32 {
        self.spell
    }

    /// Decodes one complete 12-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let pet = Guid::new(reader.read_u64_le()?);
        let spell = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self { pet, spell })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(12)
    }

    /// Encodes full GUID and raw spell identifier as little-endian words.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u64_le(self.pet.value())?;
        writer.write_u32_le(self.spell)?;
        Ok(writer.finish())
    }
}
