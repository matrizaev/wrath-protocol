//! Pet-name query request (`CMSG_PET_NAME_QUERY`, opcode `0x0052`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client query carrying pet number and full pet GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetNameQuery {
    pet_number: u32,
    pet: Guid,
}

impl CmsgPetNameQuery {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x0052;

    /// Creates a query without interpreting pet number or GUID.
    pub const fn new(pet_number: u32, pet: Guid) -> Self {
        Self { pet_number, pet }
    }

    /// Returns raw pet number.
    #[must_use]
    pub const fn pet_number(&self) -> u32 {
        self.pet_number
    }

    /// Returns full pet GUID.
    pub const fn pet(&self) -> Guid {
        self.pet
    }

    /// Decodes one complete twelve-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let pet_number = reader.read_u32_le()?;
        let pet = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { pet_number, pet })
    }

    /// Returns exact fixed body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(12)
    }

    /// Encodes pet number and full little-endian u64 GUID without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u32_le(self.pet_number)?;
        writer.write_u64_le(self.pet.value())?;
        Ok(writer.finish())
    }
}
