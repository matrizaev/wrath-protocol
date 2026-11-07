//! Wire message: `SMSG_DEATH_RELEASE_LOC` (S→C, opcode `0x0378`).

use super::DeathError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Vector3};

/// Death-release location (`SMSG_DEATH_RELEASE_LOC`, S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgDeathReleaseLoc {
    /// Raw map word; preserves sentinels such as `u32::MAX`.
    pub map: u32,
    /// Three raw IEEE-754 words in x/y/z order.
    pub position: Vector3,
}

impl SmsgDeathReleaseLoc {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0378;

    /// Decodes one complete 16-byte body.
    ///
    /// Map is preserved as raw u32; coordinates preserve all float bits,
    /// including NaN payloads and signed zero.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, DeathError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, DeathError> {
        Ok(Self {
            map: reader.read_u32_le()?,
            position: Vector3::new([
                F32Bits::from_bits(reader.read_u32_le()?),
                F32Bits::from_bits(reader.read_u32_le()?),
                F32Bits::from_bits(reader.read_u32_le()?),
            ]),
        })
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// This fixed-size body length cannot fail.
    #[must_use = "the encoded body length result must be handled"]
    pub const fn encoded_body_len(&self) -> Result<usize, DeathError> {
        Ok(16)
    }

    /// Encodes the body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output-allocation errors; no partial buffer escapes on failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, DeathError> {
        let mut writer = Writer::with_capacity(16)?;
        writer.write_u32_le(self.map)?;
        writer.write_bytes(&self.position.encode_le())?;
        Ok(writer.finish())
    }
}
