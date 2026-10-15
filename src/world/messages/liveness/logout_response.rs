//! Wire message: `SMSG_LOGOUT_RESPONSE` (S→C, opcode 0x004C).

use super::{LivenessError, LogoutResult};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Logout result u32 followed unconditionally by raw instant u8 (5 bytes).
///
/// Result and instant are independent. Neither unknown results nor noncanonical
/// instant octets change layout or get normalized.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLogoutResponse {
    result: LogoutResult,
    instant: u8,
}

impl SmsgLogoutResponse {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x004C;
    /// Constructs independent raw result and instant fields.
    ///
    /// # Errors
    ///
    /// Currently infallible: every result/instant pair is representable.
    pub const fn try_new(result: LogoutResult, instant: u8) -> Result<Self, LivenessError> {
        Ok(Self { result, instant })
    }
    /// Returns the lossless result word.
    pub const fn result(&self) -> LogoutResult {
        self.result
    }
    /// Returns the exact instant octet; does not normalize nonzero values.
    #[must_use]
    pub const fn instant(&self) -> u8 {
        self.instant
    }
    /// Decodes exactly five bytes, leaving input unchanged.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LivenessError> {
        let mut reader = Reader::new(input);
        let value = Self {
            result: LogoutResult::new(reader.read_u32_le()?),
            instant: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }
    /// Returns the exact body size (5), for every result.
    ///
    /// # Errors
    ///
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, LivenessError> {
        Ok(5)
    }
    /// Encodes both fields into privately reserved output.
    ///
    /// # Errors
    ///
    /// Returns a write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, LivenessError> {
        let mut writer = Writer::with_capacity(5)?;
        writer.write_u32_le(self.result.value())?;
        writer.write_u8(self.instant)?;
        Ok(writer.finish())
    }
}
