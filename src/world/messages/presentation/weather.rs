//! Wire message: `SMSG_WEATHER` (`0x02F4`), S→C.

use super::PresentationError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::F32Bits;

/// Weather update (`SMSG_WEATHER`, S→C, `0x02F4`).
///
/// Body is raw weather ID (`u32`), binary32 intensity, and abrupt-change byte.
/// Native client uses zero/nonzero semantics for the final byte; all values
/// and float encodings are retained without asset or gameplay validation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgWeather {
    /// Raw weather identifier.
    pub weather_id: u32,
    /// Raw IEEE-754 intensity bits.
    pub intensity: F32Bits,
    /// Raw abrupt-change byte; noncanonical values are preserved.
    pub abrupt: u8,
}

impl SmsgWeather {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02F4;

    /// Decodes exactly a `u32`, binary32 word, and `u8`.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PresentationError> {
        Ok(Self {
            weather_id: reader.read_u32_le()?,
            intensity: F32Bits::from_bits(reader.read_u32_le()?),
            abrupt: reader.read_u8()?,
        })
    }

    /// Returns exact nine-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(9)
    }

    /// Encodes all raw weather fields little-endian.
    ///
    /// # Errors
    /// Returns allocation or checked-writer errors without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.weather_id)?;
        writer.write_u32_le(self.intensity.bits())?;
        writer.write_u8(self.abrupt)?;
        Ok(writer.finish())
    }
}
