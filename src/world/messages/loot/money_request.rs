//! Wire message: `CMSG_LOOT_MONEY` (C→S, opcode `0x015E`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Empty client request to loot money.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLootMoney;

impl CmsgLootMoney {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x015E;

    /// Decodes an empty complete body.
    ///
    /// # Errors
    /// Returns trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, LootError> {
        Reader::new(input).finish()?;
        Ok(Self)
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
