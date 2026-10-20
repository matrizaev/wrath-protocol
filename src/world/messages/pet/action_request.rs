//! Pet action request (`CMSG_PET_ACTION`, opcode `0x0175`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client request with pet GUID, packed action word, and target GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetAction {
    pet: Guid,
    data: u32,
    target: Guid,
}

impl CmsgPetAction {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x0175;

    /// Creates a pet action request, preserving packed action word unchanged.
    pub const fn new(pet: Guid, data: u32, target: Guid) -> Self {
        Self { pet, data, target }
    }

    /// Returns the full pet GUID.
    pub const fn pet(&self) -> Guid {
        self.pet
    }

    /// Returns the packed action word unchanged.
    #[must_use]
    pub const fn data(&self) -> u32 {
        self.data
    }

    /// Returns the full target GUID.
    pub const fn target(&self) -> Guid {
        self.target
    }

    /// Decodes one complete 20-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let pet = Guid::new(reader.read_u64_le()?);
        let data = reader.read_u32_le()?;
        let target = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { pet, data, target })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(20)
    }

    /// Encodes pet GUID, raw action word, and target GUID in wire order.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(20)?;
        writer.write_u64_le(self.pet.value())?;
        writer.write_u32_le(self.data)?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }
}
