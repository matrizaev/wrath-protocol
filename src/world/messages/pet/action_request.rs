//! Pet action request (`CMSG_PET_ACTION`, opcode `0x0175`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Packed pet command/action-state word, preserving all raw bits.
///
/// The low 24 bits carry action value; high 8 bits carry action-state value.
/// This view does not validate either catalog or treat state bits as exclusive flags.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct PetAction(u32);

impl PetAction {
    /// Creates a packed action from its unchanged wire word.
    pub const fn new(raw_bits: u32) -> Self {
        Self(raw_bits)
    }

    /// Returns the complete unmodified action word.
    #[must_use]
    pub const fn raw_bits(self) -> u32 {
        self.0
    }

    /// Returns low 24 action bits without catalog validation.
    #[must_use]
    pub const fn action_id(self) -> u32 {
        self.0 & 0x00FF_FFFF
    }

    /// Returns high-byte state bits without enum validation.
    #[must_use]
    pub const fn state_bits(self) -> u32 {
        self.0 >> 24
    }
}

/// Client request with pet GUID, packed action word, and target GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetAction {
    pet: Guid,
    data: PetAction,
    target: Guid,
}

impl CmsgPetAction {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0175;

    /// Creates a pet action request, preserving packed action word unchanged.
    pub const fn new(pet: Guid, data: PetAction, target: Guid) -> Self {
        Self { pet, data, target }
    }

    /// Returns the full pet GUID.
    pub const fn pet(&self) -> Guid {
        self.pet
    }

    /// Returns packed action word with raw and bit-field views.
    pub const fn data(&self) -> PetAction {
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
        let data = PetAction::new(reader.read_u32_le()?);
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
        writer.write_u32_le(self.data.raw_bits())?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }
}
