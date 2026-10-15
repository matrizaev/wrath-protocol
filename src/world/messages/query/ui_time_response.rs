//! Wire message: `SMSG_WORLD_STATE_UI_TIMER_UPDATE` (S→C, opcode 0x04F7).

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// UI time represented by one little-endian u32 (4 body bytes).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgWorldStateUiTimerUpdate {
    time: u32,
}

impl SmsgWorldStateUiTimerUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04F7;
    /// Constructs response. All u32 time words are representable.
    ///
    /// # Errors
    ///
    /// Currently infallible.
    pub const fn try_new(time: u32) -> Result<Self, QueryError> {
        Ok(Self { time })
    }
    /// Returns raw time word; clock interpretation belongs to caller.
    #[must_use]
    pub const fn time(&self) -> u32 {
        self.time
    }
    /// Decodes exactly one u32 without modifying input.
    ///
    /// # Errors
    ///
    /// Returns read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let value = Self {
            time: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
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
