//! Wire messages: `SMSG_GAMETIME_UPDATE` (`0x0043`),
//! `SMSG_GAMETIME_SET` (`0x0045`), `SMSG_GAMESPEED_SET` (`0x0047`),
//! `SMSG_SERVERTIME` (`0x0049`), and `SMSG_PLAY_TIME_WARNING` (`0x02F5`),
//! all S→C.

use super::PresentationError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::F32Bits;

/// Server game-time synchronization (`SMSG_GAMETIME_UPDATE`, S→C, `0x0043`).
///
/// Body contains two little-endian `u32` words: encoded game time and timezone
/// hours. Values remain raw; this codec does not interpret calendar policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGameTimeUpdate {
    /// Encoded game-time word, preserved without calendar conversion.
    pub encoded_time: u32,
    /// Raw timezone-hours word.
    pub timezone_hours: u32,
}

impl SmsgGameTimeUpdate {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0043;

    /// Decodes exactly two little-endian `u32` words.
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
            encoded_time: reader.read_u32_le()?,
            timezone_hours: reader.read_u32_le()?,
        })
    }

    /// Returns exact eight-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(8)
    }

    /// Encodes both words little-endian into a complete owned body.
    ///
    /// # Errors
    /// Returns allocation or checked-writer errors without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.encoded_time)?;
        writer.write_u32_le(self.timezone_hours)?;
        Ok(writer.finish())
    }
}

/// Server game-time replacement (`SMSG_GAMETIME_SET`, S→C, `0x0045`).
///
/// Body contains two little-endian `u32` words: encoded game time and timezone
/// hours. Values remain raw; this codec does not interpret calendar policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGameTimeSet {
    /// Encoded game-time word, preserved without calendar conversion.
    pub encoded_time: u32,
    /// Raw timezone-hours word.
    pub timezone_hours: u32,
}

impl SmsgGameTimeSet {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0045;

    /// Decodes exactly two little-endian `u32` words.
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
            encoded_time: reader.read_u32_le()?,
            timezone_hours: reader.read_u32_le()?,
        })
    }

    /// Returns exact eight-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(8)
    }

    /// Encodes both words little-endian into a complete owned body.
    ///
    /// # Errors
    /// Returns allocation or checked-writer errors without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.encoded_time)?;
        writer.write_u32_le(self.timezone_hours)?;
        Ok(writer.finish())
    }
}

/// Server game-speed update (`SMSG_GAMESPEED_SET`, S→C, `0x0047`).
///
/// Body is one IEEE-754 binary32 word. Raw bits preserve signed zero and
/// non-finite encodings.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGameSpeedSet {
    /// Raw binary32 minutes-per-second bits.
    pub minutes_per_second: F32Bits,
}

impl SmsgGameSpeedSet {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0047;

    /// Decodes exactly one little-endian IEEE-754 binary32 word.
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
            minutes_per_second: F32Bits::from_bits(reader.read_u32_le()?),
        })
    }

    /// Returns exact four-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(4)
    }

    /// Encodes the raw binary32 word little-endian.
    ///
    /// # Errors
    /// Returns allocation or checked-writer errors without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.minutes_per_second.bits())?;
        Ok(writer.finish())
    }
}

/// Server time query response (`SMSG_SERVERTIME`, S→C, `0x0049`).
///
/// Body contains encoded game time and a second raw tick word, each little-endian
/// `u32`. No host-clock conversion is performed.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgServerTime {
    /// Encoded server-time word, preserved without calendar conversion.
    pub encoded_time: u32,
    /// Raw second word reported by the server.
    pub last_tick: u32,
}

impl SmsgServerTime {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0049;

    /// Decodes exactly two little-endian `u32` words.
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
            encoded_time: reader.read_u32_le()?,
            last_tick: reader.read_u32_le()?,
        })
    }

    /// Returns exact eight-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(8)
    }

    /// Encodes both words little-endian into a complete owned body.
    ///
    /// # Errors
    /// Returns allocation or checked-writer errors without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.encoded_time)?;
        writer.write_u32_le(self.last_tick)?;
        Ok(writer.finish())
    }
}

/// Play-time threshold notification (`SMSG_PLAY_TIME_WARNING`, S→C, `0x02F5`).
///
/// Native handler reads a raw 32-bit flag mask followed by signed seconds.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgPlayTimeWarning {
    /// Raw flag bits; combinations and unrecognized bits are preserved.
    pub flags: u32,
    /// Signed seconds word as consumed by the native display handler.
    pub seconds: i32,
}

impl SmsgPlayTimeWarning {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x02F5;

    /// Decodes a raw `u32` flag mask and signed little-endian `i32` seconds.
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
            flags: reader.read_u32_le()?,
            seconds: reader.read_i32_le()?,
        })
    }

    /// Returns exact eight-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(8)
    }

    /// Encodes both words little-endian without normalizing flags or seconds.
    ///
    /// # Errors
    /// Returns allocation or checked-writer errors without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.flags)?;
        writer.write_i32_le(self.seconds)?;
        Ok(writer.finish())
    }
}
