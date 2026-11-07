//! Pet mode state update (`SMSG_PET_MODE`, opcode `0x017A`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server update preserving every raw pet-state octet.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetMode {
    pet: Guid,
    react_state: u8,
    command_state: u8,
    unknown: u8,
    pet_enabled: u8,
}

impl SmsgPetMode {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x017A;

    /// Creates a pet mode update without catalog-value normalization.
    pub const fn new(
        pet: Guid,
        react_state: u8,
        command_state: u8,
        unknown: u8,
        pet_enabled: u8,
    ) -> Self {
        Self {
            pet,
            react_state,
            command_state,
            unknown,
            pet_enabled,
        }
    }

    /// Returns the full pet GUID.
    pub const fn pet(&self) -> Guid {
        self.pet
    }

    /// Returns raw reaction-state byte.
    #[must_use]
    pub const fn react_state(&self) -> u8 {
        self.react_state
    }

    /// Returns raw command-state byte.
    #[must_use]
    pub const fn command_state(&self) -> u8 {
        self.command_state
    }

    /// Returns raw unknown byte.
    #[must_use]
    pub const fn unknown(&self) -> u8 {
        self.unknown
    }

    /// Returns raw pet-enabled byte.
    #[must_use]
    pub const fn pet_enabled(&self) -> u8 {
        self.pet_enabled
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
        let react_state = reader.read_u8()?;
        let command_state = reader.read_u8()?;
        let unknown = reader.read_u8()?;
        let pet_enabled = reader.read_u8()?;
        Ok(Self {
            pet,
            react_state,
            command_state,
            unknown,
            pet_enabled,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(12)
    }

    /// Encodes the full GUID followed by four unchanged state octets.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u64_le(self.pet.value())?;
        writer.write_u8(self.react_state)?;
        writer.write_u8(self.command_state)?;
        writer.write_u8(self.unknown)?;
        writer.write_u8(self.pet_enabled)?;
        Ok(writer.finish())
    }
}
