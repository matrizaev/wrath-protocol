//! Pet GUID list (`SMSG_PET_GUIDS`, opcode `0x04AA`).

use super::PetError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::codec::{ReadError, WriteError};
use crate::types::Guid;

/// Server message containing a u32 count followed by full u64 GUIDs.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetGuids {
    guids: Vec<Guid>,
}

impl SmsgPetGuids {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04AA;

    /// Creates a GUID list without dropping or normalizing entries.
    pub const fn new(guids: Vec<Guid>) -> Self {
        Self { guids }
    }

    /// Returns the owned GUID sequence.
    #[must_use]
    pub fn guids(&self) -> &[Guid] {
        &self.guids
    }

    /// Decodes a u32 count followed by exactly that many little-endian u64 GUIDs.
    ///
    /// Count feasibility is checked against remaining bytes before allocation.
    ///
    /// # Errors
    /// Returns typed truncation, length-overflow, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PetError> {
        let count = usize::try_from(reader.read_u32_le()?).map_err(|_| {
            PetError::Read(ReadError::LengthOverflow {
                field: "pet GUID count conversion",
            })
        })?;
        let guid_bytes = count
            .checked_mul(8)
            .ok_or(PetError::Read(ReadError::LengthOverflow {
                field: "pet GUID array byte length",
            }))?;
        reader.require_remaining(guid_bytes)?;

        let mut guids = Vec::new();
        guids
            .try_reserve_exact(count)
            .map_err(|source| PetError::Read(ReadError::Allocation { source }))?;
        for _ in 0..count {
            guids.push(Guid::new(reader.read_u64_le()?));
        }
        Ok(Self { guids })
    }

    /// Returns encoded body length after checking native count-width and size arithmetic.
    ///
    /// # Errors
    /// Returns typed length-overflow errors when count or byte length cannot be represented.
    pub fn encoded_body_len(&self) -> Result<usize, PetError> {
        self.checked_count()?;
        let guid_bytes =
            self.guids
                .len()
                .checked_mul(8)
                .ok_or(PetError::Write(WriteError::LengthOverflow {
                    field: "pet GUID array byte length",
                }))?;
        4_usize
            .checked_add(guid_bytes)
            .ok_or(PetError::Write(WriteError::LengthOverflow {
                field: "pet GUID body length",
            }))
    }

    /// Encodes u32 count followed by full little-endian u64 GUIDs.
    ///
    /// All size and count checks occur before output allocation.
    ///
    /// # Errors
    /// Returns typed count, size, or output-allocation errors. No partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let count = self.checked_count()?;
        let body_len = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u32_le(count)?;
        for guid in &self.guids {
            writer.write_u64_le(guid.value())?;
        }
        Ok(writer.finish())
    }

    fn checked_count(&self) -> Result<u32, PetError> {
        u32::try_from(self.guids.len()).map_err(|_| {
            PetError::Write(WriteError::LengthOverflow {
                field: "pet GUID count width",
            })
        })
    }
}
