//! Raid-difficulty updates in both directions.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client raid-difficulty request (`MSG_SET_RAID_DIFFICULTY`, C→S, opcode `0x04EB`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetRaidDifficulty {
    /// Raw difficulty word; application range checks are not codec validation.
    pub difficulty: u32,
}

impl CmsgSetRaidDifficulty {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x04EB;

    /// Decodes exactly one raw little-endian difficulty word.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = Self {
            difficulty: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact four-byte body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        4
    }

    /// Encodes the raw difficulty word.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.difficulty)?;
        Ok(writer.finish())
    }
}

/// Server raid-difficulty update (`MSG_SET_RAID_DIFFICULTY`, S→C, opcode `0x04EB`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSetRaidDifficulty {
    /// Raw difficulty word.
    pub difficulty: u32,
    /// Raw opaque word.
    pub unknown: u32,
    /// Raw group-state word, not reduced to a boolean.
    pub in_group: u32,
}

impl SmsgSetRaidDifficulty {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x04EB;

    /// Decodes exactly three raw little-endian words.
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
            difficulty: reader.read_u32_le()?,
            unknown: reader.read_u32_le()?,
            in_group: reader.read_u32_le()?,
        })
    }

    /// Returns exact twelve-byte body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        12
    }

    /// Encodes all three raw little-endian words.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.difficulty)?;
        writer.write_u32_le(self.unknown)?;
        writer.write_u32_le(self.in_group)?;
        Ok(writer.finish())
    }
}
