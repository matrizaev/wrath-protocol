//! Wire message: `CMSG_GOSSIP_SELECT_OPTION` (C→S, opcode `0x017C`).

use super::GossipError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Selects a gossip option, with an optional NUL-terminated code string.
///
/// Body layout is a full 64-bit GUID, menu ID, option ID, then either no bytes
/// or one `CString` consuming the complete remainder. No application menu limits
/// are imposed by this codec.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGossipSelectOption {
    /// Full GUID of the gossip source.
    pub guid: Guid,
    /// Server-provided menu identifier.
    pub menu_id: u32,
    /// Selected option identifier.
    pub gossip_list_id: u32,
    /// Optional code entered for a coded option.
    pub code: Option<WireCString>,
}

impl CmsgGossipSelectOption {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x017C;

    const FIXED_LEN: usize = 16;

    /// Decodes one complete selection request.
    ///
    /// # Errors
    /// Returns truncation, malformed `CString`, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GossipError> {
        let mut reader = Reader::new(input);
        let guid = Guid::read_full(&mut reader)?;
        let menu_id = reader.read_u32_le()?;
        let gossip_list_id = reader.read_u32_le()?;
        let code = if reader.remaining()? == 0 {
            None
        } else {
            let bytes = WireCString::read_terminated_bytes(&mut reader)?;
            Some(WireCString::try_from_bytes(bytes)?)
        };
        reader.finish()?;
        Ok(Self {
            guid,
            menu_id,
            gossip_list_id,
            code,
        })
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// Returns a checked length-overflow error.
    pub fn encoded_body_len(&self) -> Result<usize, GossipError> {
        match &self.code {
            Some(code) => Self::FIXED_LEN.checked_add(code.encoded_nul_len()?).ok_or(
                GossipError::LengthOverflow {
                    field: "gossip selection code",
                },
            ),
            None => Ok(Self::FIXED_LEN),
        }
    }

    /// Encodes body without opcode or frame header.
    ///
    /// Failure exposes no partial output buffer.
    ///
    /// # Errors
    /// Returns a checked size or output-allocation error.
    pub fn encode_body(&self) -> Result<Vec<u8>, GossipError> {
        let body_len = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u32_le(self.menu_id)?;
        writer.write_u32_le(self.gossip_list_id)?;
        if let Some(code) = &self.code {
            code.write_terminated(&mut writer)?;
        }
        Ok(writer.finish())
    }
}
