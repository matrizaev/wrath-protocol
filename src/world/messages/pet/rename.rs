//! Pet rename request (`CMSG_PET_RENAME`, opcode `0x0177`).

use std::num::NonZeroU8;

use super::{PetError, PetNameDeclinedNames};
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Client request with full pet GUID, raw name bytes, and conditional declined names.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPetRename {
    pet: Guid,
    name: WireCString,
    declined_names: PetNameDeclinedNames,
}

impl CmsgPetRename {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0177;

    /// Creates a rename request without name encoding or marker normalization.
    pub const fn new(pet: Guid, name: WireCString, declined_names: PetNameDeclinedNames) -> Self {
        Self {
            pet,
            name,
            declined_names,
        }
    }

    /// Returns the full pet GUID.
    pub const fn pet(&self) -> Guid {
        self.pet
    }

    /// Returns raw name bytes.
    #[must_use]
    pub const fn name(&self) -> &WireCString {
        &self.name
    }

    /// Returns conditional declined-name state.
    #[must_use]
    pub const fn declined_names(&self) -> &PetNameDeclinedNames {
        &self.declined_names
    }

    /// Decodes full GUID, NUL-terminated name, marker, and optional five names.
    ///
    /// Any nonzero marker includes exactly five names; raw marker and string
    /// bytes are preserved without UTF-8 or application-name validation.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, or owned-string allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PetError> {
        let mut reader = Reader::new(input);
        let pet = Guid::new(reader.read_u64_le()?);
        let name_bytes = reader.c_string()?;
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
        reader.finish()?;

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
            pet,
            name,
            declined_names,
        })
    }

    /// Returns exact body length with checked NUL terminators and suffix arithmetic.
    ///
    /// # Errors
    /// Returns typed string or body-length overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, PetError> {
        let mut length =
            9_usize
                .checked_add(self.name.encoded_nul_len()?)
                .ok_or(PetError::Write(WriteError::LengthOverflow {
                    field: "pet-rename body length",
                }))?;
        if let PetNameDeclinedNames::Included { names, .. } = &self.declined_names {
            for declined_name in names {
                length =
                    length
                        .checked_add(declined_name.encoded_nul_len()?)
                        .ok_or(PetError::Write(WriteError::LengthOverflow {
                            field: "pet-rename declined names length",
                        }))?;
            }
        }
        Ok(length)
    }

    /// Encodes GUID, name, selector, and optional declined-name `CStrings`.
    ///
    /// Size checks and output reservation complete before writes.
    ///
    /// # Errors
    /// Returns typed primitive, length, or allocation errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let body_len = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u64_le(self.pet.value())?;
        self.name.write_terminated(&mut writer)?;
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
