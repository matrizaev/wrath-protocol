//! Group-leader designation request and notification bodies.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Client group-leader request (`CMSG_GROUP_SET_LEADER`, C→S, opcode `0x0078`).
/// The body is one full little-endian GUID.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGroupSetLeader {
    /// Full GUID selected by the client.
    pub leader: Guid,
}

impl CmsgGroupSetLeader {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0078;

    /// Decodes exactly one full GUID.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self {
            leader: Guid::read_full(&mut reader)?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact eight-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }

    /// Encodes one full GUID in little-endian byte order.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.leader.value())?;
        Ok(writer.finish())
    }
}

/// Server group-leader notification (`SMSG_GROUP_SET_LEADER`, S→C,
/// opcode `0x0079`). Native receiver reads one NUL-terminated name.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGroupSetLeader {
    /// Raw leader-name bytes, excluding wire terminator.
    pub name: WireCString,
}

impl SmsgGroupSetLeader {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0079;

    /// Decodes one raw NUL-terminated name from complete body.
    ///
    /// # Errors
    /// Returns missing-terminator, trailing-byte, or allocation errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        let name_bytes = WireCString::read_terminated_bytes(reader)?;
        Ok(Self {
            name: WireCString::try_from_bytes(name_bytes)?,
        })
    }

    /// Returns checked name length including its wire NUL.
    ///
    /// # Errors
    /// Returns a checked-length overflow or output-size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, GroupError> {
        Ok(self.name.encoded_nul_len()?)
    }

    /// Encodes the raw NUL-terminated name.
    ///
    /// # Errors
    /// Returns checked-size, allocation, or write errors without exposing
    /// partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.name.write_terminated(&mut writer)?;
        Ok(writer.finish())
    }
}
