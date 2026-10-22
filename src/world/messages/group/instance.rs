//! Group-owned instance lockout request bodies.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client request to reset instances (`CMSG_RESET_INSTANCES`, C→S, opcode
/// `0x031D`). Native sender emits opcode with an empty body.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgResetInstances;

impl CmsgResetInstances {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x031D;

    /// Decodes the exact empty request body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        Reader::new(input).finish()?;
        Ok(Self)
    }

    /// Returns exact zero-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        0
    }

    /// Encodes the empty request body.
    ///
    /// # Errors
    /// Returns an output-allocation error.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let writer = Writer::with_capacity(0)?;
        Ok(writer.finish())
    }
}

/// Client instance-lock response (`CMSG_INSTANCE_LOCK_RESPONSE`, C→S,
/// opcode `0x013F`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgInstanceLockResponse {
    /// Raw acceptance byte; native sender emits zero or one.
    pub accept: u8,
}

impl CmsgInstanceLockResponse {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x013F;

    /// Decodes exactly one raw acceptance byte.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self {
            accept: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact one-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        1
    }

    /// Encodes the raw acceptance byte.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u8(self.accept)?;
        Ok(writer.finish())
    }
}

/// Client saved-instance-extension request (`CMSG_SET_SAVED_INSTANCE_EXTEND`,
/// C→S, opcode `0x0292`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetSavedInstanceExtend {
    /// Raw map identifier.
    pub map_id: u32,
    /// Raw raid-difficulty word.
    pub difficulty: u32,
    /// Raw extension toggle byte; native sender emits zero or one.
    pub toggle_extend: u8,
}

impl CmsgSetSavedInstanceExtend {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0292;

    /// Decodes two raw little-endian words and one raw byte.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self {
            map_id: reader.read_u32_le()?,
            difficulty: reader.read_u32_le()?,
            toggle_extend: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact nine-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        9
    }

    /// Encodes raw words and toggle byte.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.map_id)?;
        writer.write_u32_le(self.difficulty)?;
        writer.write_u8(self.toggle_extend)?;
        Ok(writer.finish())
    }
}
