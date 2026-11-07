//! Raid-instance group-only notification body.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server raid-group-only notice (`SMSG_RAID_GROUP_ONLY`, S→C, opcode `0x0286`).
/// Body contains raw little-endian homebind timer and reason words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRaidGroupOnly {
    /// Raw homebind timer in milliseconds.
    pub homebind_timer: u32,
    /// Raw reason word; values remain uninterpreted wire data.
    pub reason: u32,
}

impl SmsgRaidGroupOnly {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0286;

    /// Decodes exactly two little-endian u32 words.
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
            homebind_timer: reader.read_u32_le()?,
            reason: reader.read_u32_le()?,
        })
    }

    /// Returns exact eight-byte body length.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        8
    }

    /// Encodes both raw little-endian words.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.homebind_timer)?;
        writer.write_u32_le(self.reason)?;
        Ok(writer.finish())
    }
}
