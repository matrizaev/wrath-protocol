//! Pet-spell autocast request (`CMSG_PET_SPELL_AUTOCAST`, opcode `0x02F3`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client request carrying pet GUID, spell identifier, and one-byte boolean.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetSpellAutocast {
    pet: Guid,
    spell: u32,
    autocast_enabled: bool,
}

impl CmsgPetSpellAutocast {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x02F3;

    /// Creates an autocast update with raw spell identifier.
    pub const fn new(pet: Guid, spell: u32, autocast_enabled: bool) -> Self {
        Self {
            pet,
            spell,
            autocast_enabled,
        }
    }

    /// Returns the full pet GUID.
    pub const fn pet(&self) -> Guid {
        self.pet
    }

    /// Returns raw spell identifier.
    #[must_use]
    pub const fn spell(&self) -> u32 {
        self.spell
    }

    /// Returns the decoded autocast boolean.
    #[must_use]
    pub const fn autocast_enabled(&self) -> bool {
        self.autocast_enabled
    }

    /// Decodes one complete 13-byte body; boolean octet must be 0 or 1.
    ///
    /// # Errors
    /// Returns typed truncation, invalid-boolean, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let pet = Guid::new(reader.read_u64_le()?);
        let spell = reader.read_u32_le()?;
        let value = reader.read_u8()?;
        let autocast_enabled = match value {
            0 => false,
            1 => true,
            value => {
                return Err(PetError::InvalidBoolean {
                    field: "autocast_enabled",
                    value,
                });
            }
        };
        reader.finish()?;
        Ok(Self {
            pet,
            spell,
            autocast_enabled,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(13)
    }

    /// Encodes full GUID, raw spell identifier, and canonical boolean octet.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(13)?;
        writer.write_u64_le(self.pet.value())?;
        writer.write_u32_le(self.spell)?;
        writer.write_u8(u8::from(self.autocast_enabled))?;
        Ok(writer.finish())
    }
}
