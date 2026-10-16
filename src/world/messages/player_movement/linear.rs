//! Forward/strafe, jump and run/walk events; identical reviewed C→S/S→C bodies.

use super::{Body, PlayerMovementError};
use crate::types::Guid;
use crate::world::movement::info::MovementInfo;

/// `MSG_MOVE_START_FORWARD` (0x00B5), packed mover GUID then movement information.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStartForward(Body);
impl MsgMoveStartForward {
    /// Client-originated opcode (u32 header field).
    pub const OPCODE: u32 = 0x00B5;
    /// Server-originated opcode (u16 header field).
    pub const SERVER_OPCODE: u16 = 0x00B5;
    /// Constructs from validated movement, without gameplay checks.
    /// # Errors
    /// Currently infallible: all GUIDs and validated records are representable.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID, not transport GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement state.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly one body in either reviewed direction.
    /// # Errors
    /// Returns typed GUID, nested movement or complete-boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size, excluding opcode/header.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh owned bytes; failure exposes no partial output.
    /// # Errors
    /// Returns typed reservation or writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}

/// `MSG_MOVE_STOP` (0x00B7), packed mover GUID then movement information.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStop(Body);
impl MsgMoveStop {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00B7;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00B7;
    /// Constructs independent GUID and validated movement state.
    /// # Errors
    /// Currently infallible; no motion-state policy is imposed.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement state.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly one body in either direction.
    /// # Errors
    /// Returns typed GUID, nested movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh owned bytes, never partial caller output.
    /// # Errors
    /// Returns typed reservation or writing failure.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}

/// `MSG_MOVE_START_STRAFE_LEFT` (0x00B8), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStartStrafeLeft(Body);
impl MsgMoveStartStrafeLeft {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00B8;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00B8;
    /// Constructs GUID plus validated state without motion policy.
    /// # Errors
    /// Currently infallible.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement state.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly packed GUID plus movement record.
    /// # Errors
    /// Returns typed GUID, nested movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes into fresh owned bytes.
    /// # Errors
    /// Returns typed reservation or writing failure; no partial output escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}

/// `MSG_MOVE_START_STRAFE_RIGHT` (0x00B9), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStartStrafeRight(Body);
impl MsgMoveStartStrafeRight {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00B9;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00B9;
    /// Constructs GUID plus validated state without motion policy.
    /// # Errors
    /// Currently infallible.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement state.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly packed GUID plus movement record.
    /// # Errors
    /// Returns typed GUID, nested movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh owned bytes.
    /// # Errors
    /// Returns typed reservation or writing failure, without partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}

/// `MSG_MOVE_STOP_STRAFE` (0x00BA), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveStopStrafe(Body);
impl MsgMoveStopStrafe {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00BA;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00BA;
    /// Constructs GUID plus validated state without motion policy.
    /// # Errors
    /// Currently infallible.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement state.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly packed GUID plus movement record.
    /// # Errors
    /// Returns typed GUID, nested movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh owned bytes.
    /// # Errors
    /// Returns typed reservation or writing failure, without partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}

/// `MSG_MOVE_JUMP` (0x00BB), both directions; flags select jump data, not opcode.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveJump(Body);
impl MsgMoveJump {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00BB;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00BB;
    /// Constructs GUID plus validated state without forcing FALLING.
    /// # Errors
    /// Currently infallible.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement state.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly packed GUID plus movement record.
    /// # Errors
    /// Returns typed GUID, nested movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh owned bytes.
    /// # Errors
    /// Returns typed reservation or writing failure, without partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}

/// `MSG_MOVE_SET_RUN_MODE` (0x00C2), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveSetRunMode(Body);
impl MsgMoveSetRunMode {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00C2;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00C2;
    /// Constructs GUID plus validated state without flag normalization.
    /// # Errors
    /// Currently infallible.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement state.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly packed GUID plus movement record.
    /// # Errors
    /// Returns typed GUID, nested movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh owned bytes.
    /// # Errors
    /// Returns typed reservation or writing failure, without partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}

/// `MSG_MOVE_SET_WALK_MODE` (0x00C3), both directions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct MsgMoveSetWalkMode(Body);
impl MsgMoveSetWalkMode {
    /// Client-originated opcode.
    pub const OPCODE: u32 = 0x00C3;
    /// Server-originated opcode.
    pub const SERVER_OPCODE: u16 = 0x00C3;
    /// Constructs GUID plus validated state without flag normalization.
    /// # Errors
    /// Currently infallible.
    pub const fn try_new(guid: Guid, info: MovementInfo) -> Result<Self, PlayerMovementError> {
        Ok(Self(Body::new(guid, info)))
    }
    /// Mover GUID.
    pub const fn guid(&self) -> Guid {
        self.0.guid
    }
    /// Borrows validated movement state.
    #[must_use]
    pub const fn info(&self) -> &MovementInfo {
        &self.0.info
    }
    /// Decodes exactly packed GUID plus movement record.
    /// # Errors
    /// Returns typed GUID, nested movement or boundary failure.
    pub fn decode_body(input: &[u8]) -> Result<Self, PlayerMovementError> {
        Body::decode(input, Self::OPCODE).map(Self)
    }
    /// Exact canonical body size.
    /// # Errors
    /// Returns checked length overflow.
    pub fn encoded_body_len(&self) -> Result<usize, PlayerMovementError> {
        self.0.len()
    }
    /// Encodes fresh owned bytes.
    /// # Errors
    /// Returns typed reservation or writing failure, without partial output.
    pub fn encode_body(&self) -> Result<Vec<u8>, PlayerMovementError> {
        self.0.encode(Self::OPCODE)
    }
}
