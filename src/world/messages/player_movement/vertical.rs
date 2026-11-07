//! Swim, ascent/descent, fall and heartbeat bodies; transition update is S→C only.

use super::{Body, PlayerMovementError};
use crate::codec::reader::Reader;
use crate::types::Guid;
use crate::world::movement::info::MovementInfo;

/// `MSG_MOVE_FALL_LAND` (0x00C9), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveFallLand(Body);
impl MsgMoveFallLand {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00C9;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00C9;
    /// Constructs GUID plus validated movement without fall policy.
    /// # Errors
    /// Currently infallible.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly packed GUID then movement record.
    /// # Errors
    /// Returns typed GUID, movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size, without opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns typed reservation or writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}

/// `MSG_MOVE_START_SWIM` (0x00CA), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStartSwim(Body);
impl MsgMoveStartSwim {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00CA;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00CA;
    /// Constructs GUID plus validated movement without forcing swim flags.
    /// # Errors
    /// Currently infallible.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly packed GUID then movement record.
    /// # Errors
    /// Returns typed GUID, movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size, without opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns typed reservation or writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}

/// `MSG_MOVE_STOP_SWIM` (0x00CB), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStopSwim(Body);
impl MsgMoveStopSwim {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00CB;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00CB;
    /// Constructs GUID plus validated movement without motion policy.
    /// # Errors
    /// Currently infallible.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly packed GUID then movement record.
    /// # Errors
    /// Returns typed GUID, movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size, without opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns typed reservation or writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}

/// `MSG_MOVE_HEARTBEAT` (0x00EE), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveHeartbeat(Body);
impl MsgMoveHeartbeat {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00EE;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00EE;
    /// Constructs GUID plus validated movement; no timestamp plausibility check.
    /// # Errors
    /// Currently infallible.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly packed GUID then movement record.
    /// # Errors
    /// Returns typed GUID, movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size, without opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns typed reservation or writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}

/// `MSG_MOVE_START_ASCEND` (0x0359), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStartAscend(Body);
impl MsgMoveStartAscend {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x0359;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x0359;
    /// Constructs GUID plus validated movement without motion policy.
    /// # Errors
    /// Currently infallible.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly packed GUID then movement record.
    /// # Errors
    /// Returns typed GUID, movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size, without opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns typed reservation or writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}

/// `MSG_MOVE_STOP_ASCEND` (0x035A), both directions, also used to stop descent.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStopAscend(Body);
impl MsgMoveStopAscend {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x035A;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x035A;
    /// Constructs GUID plus validated movement without motion policy.
    /// # Errors
    /// Currently infallible.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly packed GUID then movement record.
    /// # Errors
    /// Returns typed GUID, movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size, without opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns typed reservation or writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}

/// `MSG_MOVE_START_DESCEND` (0x03A7), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStartDescend(Body);
impl MsgMoveStartDescend {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x03A7;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x03A7;
    /// Constructs GUID plus validated movement without motion policy.
    /// # Errors
    /// Currently infallible.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly packed GUID then movement record.
    /// # Errors
    /// Returns typed GUID, movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size, without opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns typed reservation or writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}

/// `MSG_MOVE_UPDATE_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY` (0x034A), S→C only.
/// Extra movement mask bit 0x4000 carries state; there is no separate boolean.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgMoveUpdateCanTransitionBetweenSwimAndFly(Body);
impl SmsgMoveUpdateCanTransitionBetweenSwimAndFly {
    /// Server-originated opcode. No client-originated contract is admitted.
    pub const OPCODE: u16 = 0x034A;
    /// Constructs GUID plus validated movement without changing extra mask bits.
    /// # Errors
    /// Currently infallible.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly packed GUID then movement record.
    /// # Errors
    /// Returns typed GUID, movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, u32::from(Self::OPCODE)).map(Self)
    }
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, u32::from(Self::OPCODE))?;
        Self::try_new(body.guid, body.info)
    }
    /// Exact canonical body size, without opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh output; no partial bytes escape on failure.
    /// # Errors
    /// Returns typed reservation or writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(u32::from(Self::OPCODE))
    }
}
