//! Ready-check messages in both directions.

use super::GroupError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Client ready-check message (`MSG_RAID_READY_CHECK`, C→S, opcode `0x0322`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum CmsgRaidReadyCheck {
    /// Start/request a ready check; native client sends an empty body.
    Request,
    /// Optional response byte accepted by `AzerothCore` and declared by `wow_messages`.
    Answer {
        /// Raw response state byte.
        state: u8,
    },
}

impl CmsgRaidReadyCheck {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0322;

    /// Decodes an empty request or one-byte response.
    ///
    /// # Errors
    /// Returns a trailing-byte error when body has more than one byte.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let message = if reader.remaining()? == 0 {
            Self::Request
        } else {
            Self::Answer {
                state: reader.read_u8()?,
            }
        };
        reader.finish()?;
        Ok(message)
    }

    /// Returns exact body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        match self {
            Self::Request => 0,
            Self::Answer { .. } => 1,
        }
    }

    /// Encodes request or raw response byte.
    ///
    /// # Errors
    /// Returns an output-allocation or write error.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        if let Self::Answer { state } = self {
            writer.write_u8(state)?;
        }
        Ok(writer.finish())
    }
}

/// Server ready-check message (`MSG_RAID_READY_CHECK`, S→C, opcode `0x0322`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRaidReadyCheck {
    /// Full eight-byte initiator GUID.
    pub initiator: Guid,
}

impl SmsgRaidReadyCheck {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x0322;

    /// Decodes the native full initiator GUID. The `wow_messages` 9-byte
    /// optional GUID+state candidate conflicts with the native reader and
    /// matching server writer; this codec rejects it as trailing data.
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
            initiator: Guid::read_full(reader)?,
        })
    }

    /// Returns exact eight-byte body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        8
    }

    /// Encodes the full initiator GUID.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.initiator.value())?;
        Ok(writer.finish())
    }
}

/// Server ready-check answer (`MSG_RAID_READY_CHECK_CONFIRM`, S→C, opcode `0x03AE`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRaidReadyCheckConfirm {
    /// Full eight-byte player GUID.
    pub player: Guid,
    /// Optional raw ready-state byte; native receiver accepts absent state.
    pub state: Option<u8>,
}

impl SmsgRaidReadyCheckConfirm {
    /// Server-to-client opcode. Native C→S candidate is reviewed catalog-only;
    /// client answers use opcode `0x0322`, with no `0x03AE` body claim.
    pub const OPCODE: u16 = 0x03AE;

    /// Decodes player GUID and optional raw state byte.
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
        let player = Guid::read_full(reader)?;
        let state = if reader.remaining()? == 0 {
            None
        } else {
            Some(reader.read_u8()?)
        };
        Ok(Self { player, state })
    }

    /// Returns exact body length including optional state.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        match self.state {
            Some(_) => 9,
            None => 8,
        }
    }

    /// Encodes player GUID and optional raw state byte.
    ///
    /// # Errors
    /// Returns an output-allocation or write error without exposing partial output.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u64_le(self.player.value())?;
        if let Some(state) = self.state {
            writer.write_u8(state)?;
        }
        Ok(writer.finish())
    }
}

/// Client ready-check-finished notification (`MSG_RAID_READY_CHECK_FINISHED`, C→S,
/// opcode `0x03C6`). Native client sends opcode only.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgRaidReadyCheckFinished;

impl CmsgRaidReadyCheckFinished {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x03C6;

    /// Decodes the native empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let reader = Reader::new(input);
        reader.finish()?;
        Ok(Self)
    }

    /// Returns exact empty-body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        0
    }

    /// Encodes an empty body.
    ///
    /// # Errors
    /// Returns an output-allocation error.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        Ok(Writer::with_capacity(0)?.finish())
    }
}

/// Server ready-check-finished notification (`MSG_RAID_READY_CHECK_FINISHED`,
/// S→C, opcode `0x03C6`). Native registers the receive route; wowdecomp's
/// handler performs the ready-check completion action without reading body
/// fields, and pinned `AzerothCore` broadcasts an empty body. Native trailing-byte
/// and EOF behavior remain untraced.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgRaidReadyCheckFinished;

impl SmsgRaidReadyCheckFinished {
    /// Server-to-client opcode.
    pub const OPCODE: u16 = 0x03C6;

    /// Decodes one complete empty body.
    ///
    /// # Errors
    /// Returns a trailing-byte error for nonempty input. Native client suffix
    /// handling is not established by the available disassembly.
    pub fn decode_body(input: &[u8]) -> Result<Self, GroupError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader);
        reader.finish()?;
        Ok(value)
    }

    pub(crate) const fn decode_from_reader(_reader: &mut Reader<'_>) -> Self {
        Self
    }

    /// Returns exact empty-body length.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        0
    }

    /// Encodes an empty server body.
    ///
    /// # Errors
    /// Returns an output-allocation error.
    pub fn encode_body(self) -> Result<Vec<u8>, GroupError> {
        Ok(Writer::with_capacity(0)?.finish())
    }
}
