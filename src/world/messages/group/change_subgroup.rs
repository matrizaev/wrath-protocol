//! Raid subgroup-change and subgroup-swap request bodies.

use super::GroupError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Client raid subgroup-change request (`CMSG_GROUP_CHANGE_SUB_GROUP`, C→S,
/// opcode `0x027E`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGroupChangeSubGroup {
    /// Raw target-name bytes, excluding wire terminator.
    pub name: WireCString,
    /// Raw subgroup number; application range checks are not wire validation.
    pub subgroup: u8,
}

impl CmsgGroupChangeSubGroup {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x027E;

    /// Decodes a NUL-terminated name and raw subgroup byte.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, trailing-byte, or allocation
    /// errors. No arbitrary name cap or subgroup policy is imposed.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let name_bytes = WireCString::read_terminated_bytes(&mut reader)?;
        let message = Self {
            name: WireCString::try_from_bytes(name_bytes)?,
            subgroup: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns checked body length: terminated name plus one subgroup byte.
    ///
    /// # Errors
    /// Returns checked-length overflow or output-size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, GroupError> {
        Ok(self
            .name
            .encoded_nul_len()?
            .checked_add(1)
            .ok_or(WriteError::LengthOverflow {
                field: "CMSG_GROUP_CHANGE_SUB_GROUP body",
            })?)
    }

    /// Encodes raw name and subgroup byte.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or write errors without exposing
    /// partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.name.write_terminated(&mut writer)?;
        writer.write_u8(self.subgroup)?;
        Ok(writer.finish())
    }
}

/// Client raid subgroup-swap request (`CMSG_GROUP_SWAP_SUB_GROUP`, C→S,
/// opcode `0x0280`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGroupSwapSubGroup {
    /// Raw first member name, excluding wire terminator.
    pub name: WireCString,
    /// Raw second member name, excluding wire terminator.
    pub swap_with_name: WireCString,
}

impl CmsgGroupSwapSubGroup {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0280;

    /// Decodes two raw NUL-terminated names from the complete body.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, trailing-byte, or allocation
    /// errors. No arbitrary name cap or UTF-8 requirement is imposed.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let name_bytes = WireCString::read_terminated_bytes(&mut reader)?;
        let swap_name_bytes = WireCString::read_terminated_bytes(&mut reader)?;
        let message = Self {
            name: WireCString::try_from_bytes(name_bytes)?,
            swap_with_name: WireCString::try_from_bytes(swap_name_bytes)?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns checked body length including both NUL terminators.
    ///
    /// # Errors
    /// Returns checked-length overflow or output-size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, GroupError> {
        Ok(self
            .name
            .encoded_nul_len()?
            .checked_add(self.swap_with_name.encoded_nul_len()?)
            .ok_or(WriteError::LengthOverflow {
                field: "CMSG_GROUP_SWAP_SUB_GROUP body",
            })?)
    }

    /// Encodes both raw NUL-terminated names in wire order.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or write errors without exposing
    /// partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.name.write_terminated(&mut writer)?;
        self.swap_with_name.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}
