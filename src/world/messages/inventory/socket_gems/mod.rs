//! Wire message `CMSG_SOCKET_GEMS` (C→S, opcode `0x0347`).

use super::InventoryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Applies three socket-gem GUID slots to an item (`CMSG_SOCKET_GEMS`, C→S).
///
/// Body is one full item GUID followed by exactly three full gem GUIDs. Native
/// UI may omit sending when no gems are selected; that application condition
/// does not change this fixed wire layout.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSocketGems {
    /// Full item GUID.
    pub item_guid: Guid,
    /// Three full gem GUID slots in wire order.
    pub gem_guids: [Guid; 3],
}

impl CmsgSocketGems {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x0347;

    /// Decodes one complete 32-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, InventoryError> {
        let mut reader = Reader::new(input);
        let value = Self {
            item_guid: Guid::new(reader.read_u64_le()?),
            gem_guids: [
                Guid::new(reader.read_u64_le()?),
                Guid::new(reader.read_u64_le()?),
                Guid::new(reader.read_u64_le()?),
            ],
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, InventoryError> {
        Ok(32)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, InventoryError> {
        let mut writer = Writer::with_capacity(32)?;
        writer.write_u64_le(self.item_guid.value())?;
        for gem_guid in self.gem_guids {
            writer.write_u64_le(gem_guid.value())?;
        }
        Ok(writer.finish())
    }
}
