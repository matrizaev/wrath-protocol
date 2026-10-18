//! Wire message: `CMSG_GOSSIP_HELLO` (C→S, opcode `0x017B`).

use super::GossipError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client gossip-open request.
///
/// Body layout: one full little-endian u64 GUID (8 bytes). GUID bits remain
/// raw; interaction eligibility belongs to the caller.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGossipHello {
    guid: Guid,
}

impl CmsgGossipHello {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x017B;

    /// Constructs a request with one full GUID.
    pub const fn new(guid: Guid) -> Self {
        Self { guid }
    }

    /// Returns the raw full GUID.
    pub const fn guid(self) -> Guid {
        self.guid
    }

    /// Decodes exactly one complete eight-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GossipError> {
        let mut reader = Reader::new(input);
        let guid = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self::new(guid))
    }

    /// Returns the exact body length, eight bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, GossipError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.guid.value())?;
        Ok(writer.finish())
    }
}
