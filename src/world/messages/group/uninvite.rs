//! Group-uninvite request bodies.

use super::GroupError;
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Client GUID-based uninvite request (`CMSG_GROUP_UNINVITE_GUID`, C→S,
/// opcode `0x0076`). Native body is a full GUID followed by a NUL-terminated
/// target name.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGroupUninviteGuid {
    /// Full target GUID.
    pub target: Guid,
    /// Raw target-name bytes, excluding wire terminator.
    pub name: WireCString,
}

impl CmsgGroupUninviteGuid {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0076;

    /// Decodes a full GUID and raw NUL-terminated name from complete body.
    ///
    /// # Errors
    /// Returns truncation, missing-terminator, trailing-byte, or allocation
    /// errors. No arbitrary string cap or UTF-8 requirement is imposed.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let target = Guid::read_full(&mut reader)?;
        let name_bytes = WireCString::read_terminated_bytes(&mut reader)?;
        let message = Self {
            target,
            name: WireCString::try_from_bytes(name_bytes)?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns checked body length: eight GUID bytes and terminated name.
    ///
    /// # Errors
    /// Returns a checked-length overflow or output-size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, GroupError> {
        Ok(8_usize
            .checked_add(self.name.encoded_nul_len()?)
            .ok_or(WriteError::LengthOverflow {
                field: "CMSG_GROUP_UNINVITE_GUID body",
            })?)
    }

    /// Encodes full little-endian GUID followed by raw terminated name.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or write errors without exposing
    /// partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.target.value())?;
        self.name.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}
