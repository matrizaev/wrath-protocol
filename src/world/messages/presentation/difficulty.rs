//! Wire messages: `CMSG_CHANGEPLAYER_DIFFICULTY` (`0x01FD`), both directions
//! of `MSG_SET_DUNGEON_DIFFICULTY` (`0x0329`), and
//! `SMSG_CHANGEPLAYER_DIFFICULTY_RESULT` (`0x020E`).

use super::PresentationError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client difficulty request (`CMSG_CHANGEPLAYER_DIFFICULTY`, C→S, `0x01FD`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgChangePlayerDifficulty {
    /// Raw difficulty word; values are not restricted to a gameplay catalog.
    pub difficulty: u32,
}

impl CmsgChangePlayerDifficulty {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x01FD;

    /// Decodes exactly one little-endian `u32` difficulty word.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let mut reader = Reader::new(input);
        let message = Self {
            difficulty: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact four-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(4)
    }

    /// Encodes the difficulty word little-endian.
    ///
    /// # Errors
    /// Returns allocation or checked-writer errors without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.difficulty)?;
        Ok(writer.finish())
    }
}

/// Client direction of `MSG_SET_DUNGEON_DIFFICULTY` (C→S, `0x0329`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetDungeonDifficulty {
    /// Raw difficulty word.
    pub difficulty: u32,
}

impl CmsgSetDungeonDifficulty {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0329;

    /// Decodes exactly one little-endian `u32` difficulty word.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let mut reader = Reader::new(input);
        let message = Self {
            difficulty: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact four-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(4)
    }

    /// Encodes the difficulty word little-endian.
    ///
    /// # Errors
    /// Returns allocation or checked-writer errors without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.difficulty)?;
        Ok(writer.finish())
    }
}

/// Server direction of `MSG_SET_DUNGEON_DIFFICULTY` (S→C, `0x0329`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgSetDungeonDifficulty {
    /// Raw difficulty word.
    pub difficulty: u32,
    /// Raw second word, whose application meaning is not interpreted here.
    pub unknown: u32,
    /// Raw 32-bit group indicator; noncanonical values are preserved.
    pub is_in_group: u32,
}

impl SmsgSetDungeonDifficulty {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0329;

    /// Decodes exactly three little-endian `u32` words.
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
            difficulty: reader.read_u32_le()?,
            unknown: reader.read_u32_le()?,
            is_in_group: reader.read_u32_le()?,
        })
    }

    /// Returns exact twelve-byte body length.
    ///
    /// # Errors
    /// This fixed-size observation cannot fail.
    pub const fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        Ok(12)
    }

    /// Encodes all three words little-endian.
    ///
    /// # Errors
    /// Returns allocation or checked-writer errors without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.difficulty)?;
        writer.write_u32_le(self.unknown)?;
        writer.write_u32_le(self.is_in_group)?;
        Ok(writer.finish())
    }
}

/// Layout-bearing selector and raw tail for `SMSG_CHANGEPLAYER_DIFFICULTY_RESULT`.
///
/// Selector 0 carries one `u8`; selectors 1, 6, and 8 carry one `u32`;
/// selectors 2–5, 7, and 9 carry no tail. Unrecognized selectors also carry no
/// tail in the reviewed native switch path and remain losslessly represented.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum PlayerDifficultyChangeResult {
    /// Result code 0, followed by a one-byte difficulty value.
    Code0 {
        /// Raw difficulty byte.
        difficulty: u8,
    },
    /// Result code 1, followed by a raw `u32` value.
    Code1 {
        /// Raw result-tail word.
        value: u32,
    },
    /// Result code 2, with no tail.
    Code2,
    /// Result code 3, with no tail.
    Code3,
    /// Result code 4, with no tail.
    Code4,
    /// Result code 5, with no tail.
    Code5,
    /// Result code 6, followed by a raw `u32` value.
    Code6 {
        /// Raw result-tail word.
        value: u32,
    },
    /// Result code 7, with no tail.
    Code7,
    /// Result code 8, followed by a raw `u32` value.
    Code8 {
        /// Raw result-tail word.
        value: u32,
    },
    /// Result code 9, with no tail.
    Code9,
    /// Unknown result selector; native switch performs no tail reads.
    Unknown(u32),
}

/// Server difficulty-change response (`SMSG_CHANGEPLAYER_DIFFICULTY_RESULT`,
/// S→C, `0x020E`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgChangePlayerDifficultyResult {
    /// Selector and selector-dependent tail.
    pub result: PlayerDifficultyChangeResult,
}

impl SmsgChangePlayerDifficultyResult {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x020E;

    /// Decodes selector and its native branch-specific tail.
    ///
    /// # Errors
    /// Returns truncation or trailing-byte errors. Unknown selectors are
    /// preserved and consume only their four-byte selector.
    pub fn decode_body(input: &[u8]) -> Result<Self, PresentationError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PresentationError> {
        let code = reader.read_u32_le()?;
        let result = match code {
            0 => PlayerDifficultyChangeResult::Code0 {
                difficulty: reader.read_u8()?,
            },
            1 => PlayerDifficultyChangeResult::Code1 {
                value: reader.read_u32_le()?,
            },
            2 => PlayerDifficultyChangeResult::Code2,
            3 => PlayerDifficultyChangeResult::Code3,
            4 => PlayerDifficultyChangeResult::Code4,
            5 => PlayerDifficultyChangeResult::Code5,
            6 => PlayerDifficultyChangeResult::Code6 {
                value: reader.read_u32_le()?,
            },
            7 => PlayerDifficultyChangeResult::Code7,
            8 => PlayerDifficultyChangeResult::Code8 {
                value: reader.read_u32_le()?,
            },
            9 => PlayerDifficultyChangeResult::Code9,
            value => PlayerDifficultyChangeResult::Unknown(value),
        };
        Ok(Self { result })
    }

    /// Returns the exact selector-specific body length.
    ///
    /// # Errors
    /// Returns a checked-size error if body-length arithmetic fails.
    pub fn encoded_body_len(&self) -> Result<usize, PresentationError> {
        let tail_len = match self.result {
            PlayerDifficultyChangeResult::Code0 { .. } => 1,
            PlayerDifficultyChangeResult::Code1 { .. }
            | PlayerDifficultyChangeResult::Code6 { .. }
            | PlayerDifficultyChangeResult::Code8 { .. } => 4,
            PlayerDifficultyChangeResult::Unknown(selector) if selector <= 9 => {
                return Err(PresentationError::KnownDifficultyResultAsUnknown { selector });
            }
            PlayerDifficultyChangeResult::Code2
            | PlayerDifficultyChangeResult::Code3
            | PlayerDifficultyChangeResult::Code4
            | PlayerDifficultyChangeResult::Code5
            | PlayerDifficultyChangeResult::Code7
            | PlayerDifficultyChangeResult::Code9
            | PlayerDifficultyChangeResult::Unknown(_) => 0,
        };
        4_usize
            .checked_add(tail_len)
            .ok_or(crate::types::PrimitiveError::LengthOverflow {
                field: "difficulty result body",
            })
            .map_err(PresentationError::from)
    }

    /// Encodes the selector and its coupled native tail.
    ///
    /// # Errors
    /// Returns allocation or checked-writer errors without exposing partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PresentationError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        let (code, tail) = match self.result {
            PlayerDifficultyChangeResult::Code0 { difficulty } => {
                writer.write_u32_le(0)?;
                writer.write_u8(difficulty)?;
                return Ok(writer.finish());
            }
            PlayerDifficultyChangeResult::Code1 { value } => (1, Some(value)),
            PlayerDifficultyChangeResult::Code2 => (2, None),
            PlayerDifficultyChangeResult::Code3 => (3, None),
            PlayerDifficultyChangeResult::Code4 => (4, None),
            PlayerDifficultyChangeResult::Code5 => (5, None),
            PlayerDifficultyChangeResult::Code6 { value } => (6, Some(value)),
            PlayerDifficultyChangeResult::Code7 => (7, None),
            PlayerDifficultyChangeResult::Code8 { value } => (8, Some(value)),
            PlayerDifficultyChangeResult::Code9 => (9, None),
            PlayerDifficultyChangeResult::Unknown(value) => (value, None),
        };
        writer.write_u32_le(code)?;
        if let Some(value) = tail {
            writer.write_u32_le(value)?;
        }
        Ok(writer.finish())
    }
}
