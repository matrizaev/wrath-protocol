//! Turn, pitch and facing events, with identical C→S and S→C body contracts.

use super::{Body, PlayerMovementError};
use crate::types::Guid;
use crate::world::movement::info::MovementInfo;

/// `MSG_MOVE_START_TURN_LEFT` (0x00BC), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStartTurnLeft(Body);
impl MsgMoveStartTurnLeft {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00BC;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00BC;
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

/// `MSG_MOVE_START_TURN_RIGHT` (0x00BD), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStartTurnRight(Body);
impl MsgMoveStartTurnRight {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00BD;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00BD;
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

/// `MSG_MOVE_STOP_TURN` (0x00BE), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStopTurn(Body);
impl MsgMoveStopTurn {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00BE;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00BE;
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

/// `MSG_MOVE_START_PITCH_UP` (0x00BF), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStartPitchUp(Body);
impl MsgMoveStartPitchUp {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00BF;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00BF;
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

/// `MSG_MOVE_START_PITCH_DOWN` (0x00C0), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStartPitchDown(Body);
impl MsgMoveStartPitchDown {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00C0;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00C0;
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

/// `MSG_MOVE_STOP_PITCH` (0x00C1), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStopPitch(Body);
impl MsgMoveStopPitch {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00C1;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00C1;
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

/// `MSG_MOVE_SET_FACING` (0x00DA), both directions; no extra orientation word.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveSetFacing(Body);
impl MsgMoveSetFacing {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00DA;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00DA;
    /// Constructs GUID plus validated movement without normalization.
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

/// `MSG_MOVE_SET_PITCH` (0x00DB), both directions; masks alone select pitch.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveSetPitch(Body);
impl MsgMoveSetPitch {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00DB;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00DB;
    /// Constructs GUID plus validated movement without forcing pitch presence.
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
