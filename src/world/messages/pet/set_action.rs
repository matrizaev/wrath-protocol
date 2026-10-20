//! Pet action-bar update (`CMSG_PET_SET_ACTION`, opcode `0x0174`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// One slot/data pair in a pet action-bar update.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PetActionBarUpdate {
    slot: u32,
    data: u32,
}

impl PetActionBarUpdate {
    /// Creates a slot update while preserving packed data word unchanged.
    pub const fn new(slot: u32, data: u32) -> Self {
        Self { slot, data }
    }

    /// Returns raw slot index.
    #[must_use]
    pub const fn slot(&self) -> u32 {
        self.slot
    }

    /// Returns packed action data unchanged.
    #[must_use]
    pub const fn data(&self) -> u32 {
        self.data
    }
}

/// Client request with pet GUID and one required, optionally two ordered updates.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetSetAction {
    pet: Guid,
    first: PetActionBarUpdate,
    second: Option<PetActionBarUpdate>,
}

impl CmsgPetSetAction {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x0174;

    /// Creates an update containing one or two ordered slot/data pairs.
    pub const fn new(
        pet: Guid,
        first: PetActionBarUpdate,
        second: Option<PetActionBarUpdate>,
    ) -> Self {
        Self { pet, first, second }
    }

    /// Returns full pet GUID.
    pub const fn pet(&self) -> Guid {
        self.pet
    }

    /// Returns first wire-order update.
    pub const fn first(&self) -> PetActionBarUpdate {
        self.first
    }

    /// Returns optional second wire-order update.
    #[must_use]
    pub const fn second(&self) -> Option<PetActionBarUpdate> {
        self.second
    }

    /// Decodes one complete body containing 16 or 24 bytes.
    ///
    /// A partial optional pair is rejected as truncated input; bytes beyond the
    /// optional pair are rejected as trailing input.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let pet = Guid::new(reader.read_u64_le()?);
        let first = PetActionBarUpdate::new(reader.read_u32_le()?, reader.read_u32_le()?);
        let second = if reader.remaining()? == 0 {
            None
        } else {
            Some(PetActionBarUpdate::new(
                reader.read_u32_le()?,
                reader.read_u32_le()?,
            ))
        };
        reader.finish()?;
        Ok(Self { pet, first, second })
    }

    /// Returns exact body length: 16 bytes without second pair, 24 with it.
    ///
    /// # Errors
    /// This fixed-layout method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(if self.second.is_some() { 24 } else { 16 })
    }

    /// Encodes pet GUID, required pair, and optional second pair in wire order.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let body_len = if self.second.is_some() { 24 } else { 16 };
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u64_le(self.pet.value())?;
        writer.write_u32_le(self.first.slot)?;
        writer.write_u32_le(self.first.data)?;
        if let Some(second) = self.second {
            writer.write_u32_le(second.slot)?;
            writer.write_u32_le(second.data)?;
        }
        Ok(writer.finish())
    }
}
