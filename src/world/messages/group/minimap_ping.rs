//! Bidirectional minimap-ping bodies (`MSG_MINIMAP_PING`, `0x01D5`).

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};

/// Client ping request; carries two little-endian IEEE-754 `f32` values.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgMinimapPing {
    /// X coordinate, retained as raw IEEE-754 bits.
    pub position_x: F32Bits,
    /// Y coordinate, retained as raw IEEE-754 bits.
    pub position_y: F32Bits,
}

impl CmsgMinimapPing {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x01D5;

    /// Decodes exactly two little-endian IEEE-754 `f32` values.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self {
            position_x: F32Bits::from_bits(reader.read_u32_le()?),
            position_y: F32Bits::from_bits(reader.read_u32_le()?),
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact eight-byte body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        8
    }

    /// Encodes coordinate IEEE-754 bit patterns as little-endian words.
    ///
    /// # Errors
    /// Returns output-allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.position_x.bits())?;
        writer.write_u32_le(self.position_y.bits())?;
        Ok(writer.finish())
    }
}

/// Server minimap-ping notification; carries sender GUID followed by two floats.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMinimapPing {
    /// Full eight-byte sender GUID.
    pub sender: Guid,
    /// X coordinate, retained as raw IEEE-754 bits.
    pub position_x: F32Bits,
    /// Y coordinate, retained as raw IEEE-754 bits.
    pub position_y: F32Bits,
}

impl SmsgMinimapPing {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x01D5;

    /// Decodes full GUID followed by two little-endian IEEE-754 `f32` values.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GroupError> {
        Ok(Self {
            sender: Guid::read_full(reader)?,
            position_x: F32Bits::from_bits(reader.read_u32_le()?),
            position_y: F32Bits::from_bits(reader.read_u32_le()?),
        })
    }

    /// Returns exact sixteen-byte body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        16
    }

    /// Encodes full sender GUID followed by coordinate bit patterns.
    ///
    /// # Errors
    /// Returns output-allocation or write errors.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.sender.value())?;
        writer.write_u32_le(self.position_x.bits())?;
        writer.write_u32_le(self.position_y.bits())?;
        Ok(writer.finish())
    }
}
