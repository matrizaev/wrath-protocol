//! Pet-name validation result (`SMSG_PET_NAME_INVALID`, opcode `0x0178`).

use std::num::NonZeroU8;

use super::{PetError, PetNameDeclinedNames};
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Server response containing raw reason, name, and optional declined names.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPetNameInvalid {
    reason: u32,
    name: WireCString,
    declined_names: PetNameDeclinedNames,
}

impl SmsgPetNameInvalid {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0178;

    /// Creates a pet-name response without validating reason catalog values.
    pub const fn new(reason: u32, name: WireCString, declined_names: PetNameDeclinedNames) -> Self {
        Self {
            reason,
            name,
            declined_names,
        }
    }

    /// Returns the raw reason word.
    #[must_use]
    pub const fn reason(&self) -> u32 {
        self.reason
    }

    /// Returns the name byte string.
    #[must_use]
    pub const fn name(&self) -> &WireCString {
        &self.name
    }

    /// Returns the conditional declined-name state.
    #[must_use]
    pub const fn declined_names(&self) -> &PetNameDeclinedNames {
        &self.declined_names
    }

    /// Decodes raw u32 reason, NUL-terminated name, selector byte, and optional five names.
    ///
    /// Native client treats any nonzero selector as included; marker and string
    /// bytes are preserved without catalog or UTF-8 validation.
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
        let reason = reader.read_u32_le()?;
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
            reason,
            name,
            declined_names,
        })
    }

    /// Returns exact encoded body length with checked NUL terminators and suffixes.
    ///
    /// # Errors
    /// Returns typed string or body-length overflow errors.
    pub fn encoded_body_len(&self) -> Result<usize, PetError> {
        let mut length = 4_usize
            .checked_add(self.name.encoded_nul_len()?)
            .and_then(|length| length.checked_add(1))
            .ok_or(PetError::Write(WriteError::LengthOverflow {
                field: "pet-name-invalid body length",
            }))?;
        if let PetNameDeclinedNames::Included { names, .. } = &self.declined_names {
            for name in names {
                length = length
                    .checked_add(name.encoded_nul_len()?)
                    .ok_or(PetError::Write(WriteError::LengthOverflow {
                        field: "pet-name-invalid declined names length",
                    }))?;
            }
        }
        Ok(length)
    }

    /// Encodes raw reason, name, selector, and optional declined-name strings.
    ///
    /// Length arithmetic and capacity reservation complete before field writes.
    ///
    /// # Errors
    /// Returns typed primitive, length, or allocation errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PetError> {
        let body_len = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u32_le(self.reason)?;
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
