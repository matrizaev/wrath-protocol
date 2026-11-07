//! Stable-service request and result bodies for build 12340.

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client request to stable active pet (`CMSG_STABLE_PET`, `0x0270`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgStablePet {
    stable_master: Guid,
}

impl CmsgStablePet {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0270;

    /// Creates stable request with full stable-master GUID.
    pub const fn new(stable_master: Guid) -> Self {
        Self { stable_master }
    }

    /// Returns stable-master GUID.
    pub const fn stable_master(&self) -> Guid {
        self.stable_master
    }

    /// Decodes one full little-endian GUID (8 bytes).
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let stable_master = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { stable_master })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(8)
    }

    /// Encodes the stable-master GUID unchanged.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.stable_master.value())?;
        Ok(writer.finish())
    }
}

/// Client request to buy one stable slot (`CMSG_BUY_STABLE_SLOT`, `0x0272`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBuyStableSlot {
    stable_master: Guid,
}

impl CmsgBuyStableSlot {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0272;

    /// Creates request for a stable master.
    pub const fn new(stable_master: Guid) -> Self {
        Self { stable_master }
    }

    /// Returns stable-master GUID.
    pub const fn stable_master(&self) -> Guid {
        self.stable_master
    }

    /// Decodes one full little-endian GUID (8 bytes).
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let stable_master = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { stable_master })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(8)
    }

    /// Encodes one full little-endian GUID.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.stable_master.value())?;
        Ok(writer.finish())
    }
}

/// Client request to remove a pet from stable (`CMSG_UNSTABLE_PET`, `0x0271`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgUnstablePet {
    stable_master: Guid,
    pet_number: u32,
}

impl CmsgUnstablePet {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0271;

    /// Creates request preserving stable-master GUID and pet number.
    pub const fn new(stable_master: Guid, pet_number: u32) -> Self {
        Self {
            stable_master,
            pet_number,
        }
    }

    /// Returns stable-master GUID.
    pub const fn stable_master(&self) -> Guid {
        self.stable_master
    }

    /// Returns raw pet-number word.
    #[must_use]
    pub const fn pet_number(&self) -> u32 {
        self.pet_number
    }

    /// Decodes full GUID followed by pet-number u32 (12 bytes total).
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let stable_master = Guid::new(reader.read_u64_le()?);
        let pet_number = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self {
            stable_master,
            pet_number,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(12)
    }

    /// Encodes full GUID followed by pet-number u32.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u64_le(self.stable_master.value())?;
        writer.write_u32_le(self.pet_number)?;
        Ok(writer.finish())
    }
}

/// Client request to exchange stable pet (`CMSG_STABLE_SWAP_PET`, `0x0275`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgStableSwapPet {
    stable_master: Guid,
    pet_number: u32,
}

impl CmsgStableSwapPet {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0275;

    /// Creates request preserving stable-master GUID and pet number.
    pub const fn new(stable_master: Guid, pet_number: u32) -> Self {
        Self {
            stable_master,
            pet_number,
        }
    }

    /// Returns stable-master GUID.
    pub const fn stable_master(&self) -> Guid {
        self.stable_master
    }

    /// Returns raw pet-number word.
    #[must_use]
    pub const fn pet_number(&self) -> u32 {
        self.pet_number
    }

    /// Decodes full GUID followed by pet-number u32 (12 bytes total).
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let stable_master = Guid::new(reader.read_u64_le()?);
        let pet_number = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self {
            stable_master,
            pet_number,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(12)
    }

    /// Encodes full GUID followed by pet-number u32.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u64_le(self.stable_master.value())?;
        writer.write_u32_le(self.pet_number)?;
        Ok(writer.finish())
    }
}

/// Server result code (`SMSG_STABLE_RESULT`, `0x0273`), preserved as raw u8.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgStableResult {
    result: u8,
}

impl SmsgStableResult {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0273;

    /// Creates result with unvalidated wire result octet.
    pub const fn new(result: u8) -> Self {
        Self { result }
    }

    /// Returns raw result octet.
    #[must_use]
    pub const fn result(&self) -> u8 {
        self.result
    }

    /// Decodes one raw result octet.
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
        let result = reader.read_u8()?;
        Ok(Self { result })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-width method cannot fail; result type follows body API convention.
    pub const fn encoded_body_len(&self) -> Result<usize, PetError> {
        Ok(1)
    }

    /// Encodes raw result octet.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.result)?;
        Ok(writer.finish())
    }
}
