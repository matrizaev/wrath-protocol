//! Wire message: `SMSG_LOOT_MONEY_NOTIFY` (S→C, opcode `0x0163`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Loot-money notification, retaining raw one-byte chat flag.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLootMoneyNotify {
    /// Raw little-endian amount word.
    pub amount: u32,
    /// Raw byte; native reads without validating boolean canonicality.
    pub alone: u8,
}

impl SmsgLootMoneyNotify {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0163;

    /// Decodes one complete five-byte body.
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
        Ok(Self {
            amount: reader.read_u32_le()?,
            alone: reader.read_u8()?,
        })
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        5
    }

    /// Encodes amount and raw flag byte.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.amount)?;
        writer.write_u8(self.alone)?;
        Ok(writer.finish())
    }
}
