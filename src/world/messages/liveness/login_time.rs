//! Wire message: `SMSG_LOGIN_SETTIMESPEED` (S→C, opcode 0x0042).

use super::LivenessError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, PackedCalendarTime};

/// Packed time, speed bits and raw holiday-offset word, exactly 12 body bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLoginSettimespeed {
    /// Packed calendar word including unspecified and high bits.
    pub time: PackedCalendarTime,
    /// Exact IEEE-754 speed bits, in minutes per second.
    pub speed: F32Bits,
    /// Uninterpreted holiday-offset word.
    pub holiday_offset_bits: u32,
}

impl SmsgLoginSettimespeed {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0042;
    /// Decodes exactly three little-endian words, leaving input unchanged.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LivenessError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LivenessError> {
        Ok(Self {
            time: PackedCalendarTime::from_bits(reader.read_u32_le()?),
            speed: F32Bits::from_bits(reader.read_u32_le()?),
            holiday_offset_bits: reader.read_u32_le()?,
        })
    }

    /// Returns the exact body size (12).
    ///
    /// # Errors
    ///
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, LivenessError> {
        Ok(12)
    }
    /// Encodes all bits into privately reserved output.
    ///
    /// # Errors
    ///
    /// Returns a write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, LivenessError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u32_le(self.time.bits())?;
        writer.write_u32_le(self.speed.bits())?;
        writer.write_u32_le(self.holiday_offset_bits)?;
        Ok(writer.finish())
    }
}
