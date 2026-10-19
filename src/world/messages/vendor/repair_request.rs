//! Wire message: `CMSG_REPAIR_ITEM` (C→S, opcode `0x02A8`).

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Item repair request (`CMSG_REPAIR_ITEM`, C→S, opcode `0x02A8`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgRepairItem {
    npc_guid: Guid,
    item_guid: Guid,
    from_guild_bank: u8,
}

impl CmsgRepairItem {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x02A8;

    /// Creates request while preserving raw guild-bank octet and both full GUIDs.
    pub const fn new(npc_guid: Guid, item_guid: Guid, from_guild_bank: u8) -> Self {
        Self {
            npc_guid,
            item_guid,
            from_guild_bank,
        }
    }

    /// Returns repair NPC's full GUID.
    pub const fn npc_guid(&self) -> Guid {
        self.npc_guid
    }

    /// Returns item GUID; zero represents repair-all requests.
    pub const fn item_guid(&self) -> Guid {
        self.item_guid
    }

    /// Returns raw guild-bank funding octet.
    #[must_use]
    pub const fn from_guild_bank(&self) -> u8 {
        self.from_guild_bank
    }

    /// Decodes one complete 17-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let npc_guid = Guid::read_full(&mut reader)?;
        let item_guid = Guid::read_full(&mut reader)?;
        let value = Self::new(npc_guid, item_guid, reader.read_u8()?);
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, VendorError> {
        Ok(17)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, VendorError> {
        let mut writer = Writer::with_capacity(17)?;
        writer.write_u64_le(self.npc_guid.value())?;
        writer.write_u64_le(self.item_guid.value())?;
        writer.write_u8(self.from_guild_bank)?;
        Ok(writer.finish())
    }
}
