//! Wire message: `SMSG_LOOT_REMOVED` (S→C, opcode `0x0162`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Notification that one loot slot was removed (`SMSG_LOOT_REMOVED`, S→C, opcode `0x0162`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLootRemoved {
    /// Raw loot-slot octet.
    pub slot: u8,
}

impl SmsgLootRemoved {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0162;

    /// Decodes one complete one-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LootError> {
        Ok(Self {
            slot: reader.read_u8()?,
        })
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
        writer.write_u8(self.slot)?;
        Ok(writer.finish())
    }
}
