//! Pet stop-attack request (`CMSG_PET_STOP_ATTACK`, opcode `0x02EA`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client request carrying the full pet GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetStopAttack {
    pet: Guid,
}

impl CmsgPetStopAttack {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x02EA;

    /// Creates a stop-attack request for the full GUID.
    pub const fn new(pet: Guid) -> Self {
        Self { pet }
    }

    /// Returns the full pet GUID.
    pub const fn pet(&self) -> Guid {
        self.pet
    }

    /// Decodes one complete eight-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let pet = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { pet })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(8)
    }

    /// Encodes the full little-endian u64 GUID without a frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.pet.value())?;
        Ok(writer.finish())
    }
}
