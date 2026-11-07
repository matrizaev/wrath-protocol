//! Wire message: `SMSG_WORLD_STATE_UI_TIMER_UPDATE` (S→C, opcode 0x04F7).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// UI time represented by one little-endian u32 (4 body bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgWorldStateUiTimerUpdate {
    /// Raw UI timer word; clock interpretation belongs to caller.
    pub time: u32,
}

impl SmsgWorldStateUiTimerUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04F7;
    /// Decodes exactly one u32 without modifying input.
    ///
    /// # Errors
    ///
    /// Returns read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, QueryError> {
        Ok(Self {
            time: reader.read_u32_le()?,
        })
    }
    /// Returns exact body length (4).
    ///
    /// # Errors
    ///
    /// Cannot fail for this fixed-size body.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(4)
    }
    /// Encodes time into privately reserved output; errors expose no partial output.
    ///
    /// # Errors
    ///
    /// Returns write error if reservation or writing fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.time)?;
        Ok(writer.finish())
    }
}
