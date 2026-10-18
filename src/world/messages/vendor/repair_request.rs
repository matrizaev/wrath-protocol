//! Wire message: `CMSG_REPAIR_ITEM` (C→S, opcode `0x02A8`).

use super::VendorError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Item repair request (`CMSG_REPAIR_ITEM`, C→S, opcode `0x02A8`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgRepairItem {
    /// Full repair NPC GUID.
    pub npc_guid: Guid,
    /// Full item GUID; zero is preserved for repair-all requests.
    pub item_guid: Guid,
    /// Whether repair cost comes from guild-bank funds.
    pub from_guild_bank: bool,
}

impl CmsgRepairItem {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x02A8;

    /// Decodes one complete 17-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, VendorError> {
        let mut reader = Reader::new(input);
        let npc_guid = Guid::read_full(&mut reader)?;
        let item_guid = Guid::read_full(&mut reader)?;
        let raw_from_guild_bank = reader.read_u8()?;
        let from_guild_bank = match raw_from_guild_bank {
            0 => false,
            1 => true,
            value => {
                return Err(VendorError::InvalidBoolean {
                    field: "from_guild_bank",
                    value,
                });
            }
        };
        let value = Self {
            npc_guid,
            item_guid,
            from_guild_bank,
        };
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
        writer.write_u8(u8::from(self.from_guild_bank))?;
        Ok(writer.finish())
    }
}
