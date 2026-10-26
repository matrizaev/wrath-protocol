//! `CMSG_MINIGAME_MOVE` (C→S, opcode `0x02F8`).

use super::DanceMinigameError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client minigame move with uninterpreted raw move and parameter values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgMinigameMove {
    /// Full mover GUID.
    pub guid: Guid,
    /// Raw move selector byte.
    pub move_type: u8,
    /// Signed parameter preserving its exact 32-bit representation.
    pub parameter: i32,
}

impl CmsgMinigameMove {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x02F8;

    /// Decodes full GUID, one raw move byte, and signed parameter.
    ///
    /// # Errors
    /// Returns a typed error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, DanceMinigameError> {
        let mut reader = Reader::new(input);
        let value = Self {
            guid: Guid::read_full(&mut reader)?,
            move_type: reader.read_u8()?,
            parameter: reader.read_i32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        13
    }

    /// Encodes the fixed thirteen-byte body.
    ///
    /// # Errors
    /// Returns a typed error if output allocation or writing fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, DanceMinigameError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.guid.value())?;
        writer.write_u8(self.move_type)?;
        writer.write_i32_le(self.parameter)?;
        Ok(writer.finish())
    }
}
