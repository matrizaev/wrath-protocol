//! Wire message: `CMSG_AUTOSTORE_LOOT_ITEM` (C→S, opcode `0x0108`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Request to store one loot slot (`CMSG_AUTOSTORE_LOOT_ITEM`, C→S, opcode `0x0108`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAutostoreLootItem {
    /// Raw loot-slot octet.
    pub item_slot: u8,
}

impl CmsgAutostoreLootItem {
    /// Client-to-server opcode.
    pub const OPCODE: u16 = 0x0108;

    /// Decodes one complete one-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let value = Self {
            item_slot: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, LootError> {
        Ok(1)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.item_slot)?;
        Ok(writer.finish())
    }
}
