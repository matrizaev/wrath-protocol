//! Wire message: `CMSG_PET_LEARN_TALENT` (C→S, opcode `0x047A`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client request to learn one pet talent rank (`CMSG_PET_LEARN_TALENT`, `0x047A`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetLearnTalent {
    pet: Guid,
    talent: u32,
    rank: u32,
}

impl CmsgPetLearnTalent {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x047A;

    /// Creates a request with raw talent and rank words.
    pub const fn new(pet: Guid, talent: u32, rank: u32) -> Self {
        Self { pet, talent, rank }
    }

    /// Returns pet GUID.
    pub const fn pet(&self) -> Guid {
        self.pet
    }

    /// Returns raw talent identifier.
    #[must_use]
    pub const fn talent(&self) -> u32 {
        self.talent
    }

    /// Returns raw requested rank.
    #[must_use]
    pub const fn rank(&self) -> u32 {
        self.rank
    }

    /// Decodes full GUID, talent u32, and rank u32 (16 bytes total).
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let pet = Guid::new(reader.read_u64_le()?);
        let talent = reader.read_u32_le()?;
        let rank = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self { pet, talent, rank })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(16)
    }

    /// Encodes full GUID, talent, and rank as little-endian words.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(16)?;
        writer.write_u64_le(self.pet.value())?;
        writer.write_u32_le(self.talent)?;
        writer.write_u32_le(self.rank)?;
        Ok(writer.finish())
    }
}
