//! Loot-method selection request body.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client loot-method request (`CMSG_LOOT_METHOD`, C→S, opcode `0x007A`).
///
/// Body contains raw method `u32`, full master GUID, and raw quality-threshold
/// `u32`. Numeric values remain uninterpreted wire data.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLootMethod {
    /// Raw little-endian loot-method word.
    pub method: u32,
    /// Full GUID of loot master.
    pub loot_master: Guid,
    /// Raw little-endian quality-threshold word.
    pub threshold: u32,
}

impl CmsgLootMethod {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x007A;

    /// Decodes the exact 16-byte request body.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self {
            method: reader.read_u32_le()?,
            loot_master: Guid::read_full(&mut reader)?,
            threshold: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        16
    }

    /// Encodes raw method, full GUID, and raw threshold.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.method)?;
        writer.write_u64_le(self.loot_master.value())?;
        writer.write_u32_le(self.threshold)?;
        Ok(writer.finish())
    }
}
