//! `CMD_REALM_LIST_Client` (C→S, opcode `0x10`).

use super::{REALM_LIST_OPCODE, RealmListError};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client-to-server request containing one preserved reserved u32 word.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgRealmListRequest {
    reserved: u32,
}

impl CmsgRealmListRequest {
    /// Creates a request while preserving its raw reserved word.
    pub const fn new(reserved: u32) -> Self {
        Self { reserved }
    }

    /// Decodes exactly one complete realm-list request packet.
    ///
    /// Packet layout: opcode `0x10`, followed by a little-endian u32 reserved
    /// word. The word is retained without requiring a particular value.
    ///
    /// # Errors
    ///
    /// Returns typed errors for a wrong opcode, truncation, or trailing bytes.
    pub fn decode_packet(input: &[u8]) -> Result<Self, RealmListError> {
        let mut packet = Reader::new(input);
        let opcode = packet.read_u8()?;
        if opcode != REALM_LIST_OPCODE {
            return Err(RealmListError::UnexpectedOpcode { actual: opcode });
        }
        let reserved = packet.read_u32_le()?;
        packet.finish()?;
        Ok(Self { reserved })
    }

    /// Encodes this request as a newly allocated complete packet.
    ///
    /// # Errors
    ///
    /// Returns typed errors if output reservation or checked writing fails.
    pub fn encode_packet(&self) -> Result<Vec<u8>, RealmListError> {
        let mut packet = Writer::with_capacity(5)?;
        packet.write_u8(REALM_LIST_OPCODE)?;
        packet.write_u32_le(self.reserved)?;
        Ok(packet.finish())
    }

    /// Returns the exact complete packet length, including opcode.
    #[must_use]
    pub const fn encoded_packet_len(&self) -> usize {
        5
    }

    /// Returns the client realm-list opcode `0x10`.
    #[must_use]
    pub const fn opcode(&self) -> u8 {
        REALM_LIST_OPCODE
    }

    /// Returns the preserved request word.
    #[must_use]
    pub const fn reserved(&self) -> u32 {
        self.reserved
    }
}
