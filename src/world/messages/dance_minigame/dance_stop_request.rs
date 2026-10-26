//! `CMSG_STOP_DANCE` (C→S, opcode `0x044E`).

use super::DanceMinigameError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Raw client stop-dance octet; native sender currently writes zero.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgStopDance {
    /// Preserved wire byte.
    pub value: u8,
}

impl CmsgStopDance {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x044E;
    /// Decodes exactly one raw byte.
    ///
    /// # Errors
    /// Returns a typed error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, DanceMinigameError> {
        let mut reader = Reader::new(input);
        let value = Self {
            value: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }
    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        1
    }
    /// Encodes the preserved byte.
    ///
    /// # Errors
    /// Returns a typed error if output allocation or writing fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, DanceMinigameError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.value)?;
        Ok(writer.finish())
    }
}
