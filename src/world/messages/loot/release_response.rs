//! Wire message: `SMSG_LOOT_RELEASE_RESPONSE` (S→C, opcode `0x0161`).

use super::LootError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Loot-release response (`SMSG_LOOT_RELEASE_RESPONSE`, S→C, opcode `0x0161`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLootReleaseResponse {
    /// Full target GUID.
    pub guid: Guid,
    /// Raw response octet; client branches on zero/nonzero.
    pub result: u8,
}

impl SmsgLootReleaseResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0161;

    /// Decodes one complete 9-byte body.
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
            guid: Guid::read_full(reader)?,
            result: reader.read_u8()?,
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, LootError> {
        Ok(9)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, LootError> {
        let mut writer = Writer::with_capacity(9)?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u8(self.result)?;
        Ok(writer.finish())
    }
}
