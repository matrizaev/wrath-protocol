//! `SMSG_QUERY_TIME_RESPONSE` (S→C, opcode 0x01CF): two LE u32 words.

use super::QueryError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server time and time until daily reset; both raw u32 words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgQueryTimeResponse {
    server_time: u32,
    time_until_daily_reset: u32,
}

impl SmsgQueryTimeResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01CF;

    /// Constructs response; all u32 representations are valid wire values.
    ///
    /// # Errors
    ///
    /// Infallible.
    pub const fn try_new(
        server_time: u32,
        time_until_daily_reset: u32,
    ) -> Result<Self, QueryError> {
        Ok(Self {
            server_time,
            time_until_daily_reset,
        })
    }

    /// Returns raw server-time word.
    #[must_use]
    pub const fn server_time(&self) -> u32 {
        self.server_time
    }

    /// Returns raw daily-reset interval word.
    #[must_use]
    pub const fn time_until_daily_reset(&self) -> u32 {
        self.time_until_daily_reset
    }

    /// Decodes exactly eight body bytes without changing input.
    ///
    /// # Errors
    ///
    /// Rejects truncation and trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, QueryError> {
        let mut reader = Reader::new(input);
        let response = Self {
            server_time: reader.read_u32_le()?,
            time_until_daily_reset: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(response)
    }

    /// Returns exact body length, eight.
    ///
    /// # Errors
    ///
    /// Infallible.
    pub const fn encoded_body_len(&self) -> Result<usize, QueryError> {
        Ok(8)
    }

    /// Encodes privately allocated body; failures expose no partial output.
    ///
    /// # Errors
    ///
    /// Returns write error on allocation/write failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, QueryError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u32_le(self.server_time)?;
        writer.write_u32_le(self.time_until_daily_reset)?;
        Ok(writer.finish())
    }
}
