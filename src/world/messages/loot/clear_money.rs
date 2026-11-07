//! Wire message: `SMSG_LOOT_CLEAR_MONEY` (S→C, opcode `0x0165`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Empty server notification that clears loot-window money.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLootClearMoney;

impl SmsgLootClearMoney {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0165;

    /// Decodes an empty complete body.
    ///
    /// # Errors
    /// Returns trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader);
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
    }

    /// Returns exact empty-body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes the empty body.
    ///
    /// # Errors
    /// Returns output-allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let writer = Writer::with_capacity(0)?;
        Ok(writer.finish())
    }
}
