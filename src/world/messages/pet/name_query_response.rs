//! Pet-name query response (`SMSG_PET_NAME_QUERY_RESPONSE`, opcode `0x0053`).

use std::num::NonZeroU8;

use super::{PetError, PetNameDeclinedNames};
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Server response containing pet number, name, timestamp, and optional declined names.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetNameQueryResponse {
    pet_number: u32,
    name: WireCString,
    timestamp: u32,
    declined_names: PetNameDeclinedNames,
}

impl SmsgPetNameQueryResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0053;

    /// Creates a pet-name query response without interpreting its raw values.
    pub const fn new(
        pet_number: u32,
        name: WireCString,
        timestamp: u32,
        declined_names: PetNameDeclinedNames,
    ) -> Self {
        Self {
            pet_number,
            name,
            timestamp,
            declined_names,
        }
    }

    /// Returns raw pet number.
    #[must_use]
    pub const fn pet_number(&self) -> u32 {
        self.pet_number
    }

    /// Returns the name byte string.
    #[must_use]
    pub const fn name(&self) -> &WireCString {
        &self.name
    }

    /// Returns raw pet-name timestamp.
    #[must_use]
    pub const fn timestamp(&self) -> u32 {
        self.timestamp
    }

    /// Returns conditional declined-name state.
    #[must_use]
    pub const fn declined_names(&self) -> &PetNameDeclinedNames {
        &self.declined_names
    }

    /// Decodes pet number, NUL-terminated name, timestamp, and conditional names.
    ///
    /// Any nonzero selector includes exactly five strings; selector and string
    /// bytes remain raw and need not be valid UTF-8.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, or owned-string allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PetError> {
        let pet_number = reader.read_u32_le()?;
        let name_bytes = reader.c_string()?;
        let timestamp = reader.read_u32_le()?;
        let marker = reader.read_u8()?;
        let declined_bytes = match NonZeroU8::new(marker) {
            None => None,
            Some(selector) => Some((
                selector,
                [
                    reader.c_string()?,
                    reader.c_string()?,
                    reader.c_string()?,
                    reader.c_string()?,
                    reader.c_string()?,
                ],
            )),
        };

        let name = WireCString::try_from_bytes(name_bytes)?;
        let declined_names = match declined_bytes {
            None => PetNameDeclinedNames::NotIncluded,
            Some((selector, [first, second, third, fourth, fifth])) => {
                PetNameDeclinedNames::Included {
                    selector,
                    names: [
                        WireCString::try_from_bytes(first)?,
                        WireCString::try_from_bytes(second)?,
                        WireCString::try_from_bytes(third)?,
                        WireCString::try_from_bytes(fourth)?,
                        WireCString::try_from_bytes(fifth)?,
                    ],
                }
            }
        };
        Ok(Self {
            pet_number,
            name,
            timestamp,
            declined_names,
        })
    }

    /// Returns exact encoded body length with checked terminator and suffix arithmetic.
    ///
    /// # Errors
    /// Returns typed string or body-length overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, PetError> {
        let mut length =
            9_usize
                .checked_add(self.name.encoded_nul_len()?)
                .ok_or(PetError::Write(WriteError::LengthOverflow {
                    field: "pet-name-query response body length",
                }))?;
        if let PetNameDeclinedNames::Included { names, .. } = &self.declined_names {
            for declined_name in names {
                length =
                    length
                        .checked_add(declined_name.encoded_nul_len()?)
                        .ok_or(PetError::Write(WriteError::LengthOverflow {
                            field: "pet-name-query declined names length",
                        }))?;
            }
        }
        Ok(length)
    }

    /// Encodes pet number, name, timestamp, selector, and optional five names.
    ///
    /// Length checks and output reservation complete before field writes.
    ///
    /// # Errors
    /// Returns typed primitive, length, or allocation errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let body_len = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u32_le(self.pet_number)?;
        self.name.write_terminated(&mut writer)?;
        writer.write_u32_le(self.timestamp)?;
        match &self.declined_names {
            PetNameDeclinedNames::NotIncluded => writer.write_u8(0)?,
            PetNameDeclinedNames::Included { selector, names } => {
                writer.write_u8(selector.get())?;
                for name in names {
                    name.write_terminated(&mut writer)?;
                }
            }
        }
        Ok(writer.finish())
    }
}
