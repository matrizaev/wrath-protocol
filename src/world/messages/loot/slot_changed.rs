//! Wire message: `SMSG_LOOT_SLOT_CHANGED` (S→C, opcode `0x04FD`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Native loot-slot update with five uninterpreted u32 values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLootSlotChanged {
    /// Full loot-source GUID.
    pub source: Guid,
    /// Raw slot byte.
    pub slot: u8,
    /// Five raw little-endian words in native wire order.
    pub values: [u32; 5],
}

impl SmsgLootSlotChanged {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04FD;

    /// Decodes one complete 29-byte body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LootError> {
        let source = Guid::read_full(reader)?;
        let slot = reader.read_u8()?;
        let mut values = [0; 5];
        for value in &mut values {
            *value = reader.read_u32_le()?;
        }
        Ok(Self {
            source,
            slot,
            values,
        })
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        29
    }

    /// Encodes fields in native reader order.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.source.value())?;
        writer.write_u8(self.slot)?;
        for value in self.values {
            writer.write_u32_le(value)?;
        }
        Ok(writer.finish())
    }
}
