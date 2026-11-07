//! Native server swim/fly transition commands; neither has an apply-byte tail.

use super::MovementControlError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// `SMSG_MOVE_SET_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY` (0x033E), S→C.
///
/// Packed mover GUID then u32 counter: 5–13 canonical body bytes. No movement
/// record, boolean or float follows. Counter matching is caller policy.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMoveSetCanTransitionBetweenSwimAndFly {
    guid: Guid,
    counter: u32,
}

impl SmsgMoveSetCanTransitionBetweenSwimAndFly {
    /// Server-originated opcode.
    pub const OPCODE: u16 = 0x033E;

    /// Constructs independent mover/counter metadata without eligibility checks.
    /// # Errors
    /// Currently infallible: all GUID and counter bits are representable.
    pub const fn try_new(guid: Guid, counter: u32) -> Result<Self, MovementControlError> {
        Ok(Self { guid, counter })
    }

    /// Mover GUID, not transport GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Raw server command counter.
    #[must_use]
    pub const fn counter(&self) -> u32 {
        self.counter
    }

    /// Decodes exactly one body; failure changes no caller state.
    /// # Errors
    /// Returns typed packed-GUID, truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(
        reader: &mut Reader<'_>,
    ) -> Result<Self, MovementControlError> {
        Self::try_new(Guid::read_packed(reader)?, reader.read_u32_le()?)
    }

    /// Exact canonical body length, excluding opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        Ok(self.guid.encoded_packed_len().checked_add(4).ok_or(
            crate::codec::WriteError::LengthOverflow {
                field: "swim/fly transition command",
            },
        )?)
    }

    /// Encodes fresh owned bytes with canonical GUID packing.
    /// # Errors
    /// Returns typed reservation/write failure; no partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.counter)?;
        Ok(writer.finish())
    }
}

/// `SMSG_MOVE_UNSET_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY` (0x033F), S→C.
///
/// Packed mover GUID then u32 counter: 5–13 canonical body bytes. Disabling
/// transition is selected by opcode, not by an appended boolean.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMoveUnsetCanTransitionBetweenSwimAndFly {
    guid: Guid,
    counter: u32,
}

impl SmsgMoveUnsetCanTransitionBetweenSwimAndFly {
    /// Server-originated opcode.
    pub const OPCODE: u16 = 0x033F;

    /// Constructs without counter matching or authorization policy.
    /// # Errors
    /// Currently infallible: all GUID and counter bits are representable.
    pub const fn try_new(guid: Guid, counter: u32) -> Result<Self, MovementControlError> {
        Ok(Self { guid, counter })
    }

    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Raw server command counter.
    #[must_use]
    pub const fn counter(&self) -> u32 {
        self.counter
    }

    /// Decodes exactly one body; failure changes no caller state.
    /// # Errors
    /// Returns typed packed-GUID, truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, MovementControlError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(
        reader: &mut Reader<'_>,
    ) -> Result<Self, MovementControlError> {
        Self::try_new(Guid::read_packed(reader)?, reader.read_u32_le()?)
    }

    /// Exact canonical body length, excluding opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, MovementControlError> {
        Ok(self.guid.encoded_packed_len().checked_add(4).ok_or(
            crate::codec::WriteError::LengthOverflow {
                field: "swim/fly transition command",
            },
        )?)
    }

    /// Encodes fresh owned bytes with canonical GUID packing.
    /// # Errors
    /// Returns typed reservation/write failure; no partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, MovementControlError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.guid.write_packed(&mut writer)?;
        writer.write_u32_le(self.counter)?;
        Ok(writer.finish())
    }
}
