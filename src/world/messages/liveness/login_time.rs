//! Wire message: `SMSG_LOGIN_SETTIMESPEED` (S→C, opcode 0x0042).

use super::LivenessError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, PackedCalendarTime};

/// Packed time, speed bits and raw holiday-offset word, exactly 12 body bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLoginSettimespeed {
    time: PackedCalendarTime,
    speed: F32Bits,
    holiday_offset_bits: u32,
}

impl SmsgLoginSettimespeed {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0042;
    /// Constructs lossless words without calendar, timezone or speed policy.
    ///
    /// # Errors
    ///
    /// Currently infallible: all raw words, including nonfinite speeds, are valid.
    pub const fn try_new(
        time: PackedCalendarTime,
        speed: F32Bits,
        holiday_offset_bits: u32,
    ) -> Result<Self, LivenessError> {
        Ok(Self {
            time,
            speed,
            holiday_offset_bits,
        })
    }
    /// Returns the packed calendar word including unspecified and high bits.
    pub const fn time(&self) -> PackedCalendarTime {
        self.time
    }
    /// Returns the speed's exact IEEE-754 bits, in minutes per second.
    pub const fn speed(&self) -> F32Bits {
        self.speed
    }
    /// Returns the uninterpreted holiday-offset word.
    #[must_use]
    pub const fn holiday_offset_bits(&self) -> u32 {
        self.holiday_offset_bits
    }
    /// Decodes exactly three little-endian words, leaving input unchanged.
    ///
    /// # Errors
    ///
    /// Returns a read error for truncation or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LivenessError> {
        let mut reader = Reader::new(input);
        let value = Self {
            time: PackedCalendarTime::from_bits(reader.read_u32_le()?),
            speed: F32Bits::from_bits(reader.read_u32_le()?),
            holiday_offset_bits: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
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
