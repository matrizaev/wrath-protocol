//! Build-12340 player movement bodies, without opcode or frame headers.
//!
//! Each admitted body is a packed mover GUID followed by shared `MovementInfo`.
//! Both directions have this layout for the 23 ordinary movement events;
//! swim/fly transition update (0x034A) is server-originated only.
//! Length is 31–97 bytes: GUID mask plus selected octets (1–9), then the
//! mask-selected movement record (30–88). No counter, speed or extra tail.
//! Unknown movement bits, float payloads and zero GUIDs are preserved as values;
//! packed GUIDs accept selected zero octets and encode canonically.
//!
//! Complete decoding rejects truncation/trailing bytes. Failures leave input
//! unchanged and return no partial message. Encoding reserves fresh output and
//! exposes it only on success; no caller buffer or crypto state is modified.
//! Movement flags need not match opcode names: simulation, authorization,
//! anti-cheat, timestamp plausibility and position policy belong to callers.
//! Native exact-EOF rejection is not established by the inspected receiver.
//!
//! ```
//! use wrath_protocol::types::Guid;
//! use wrath_protocol::world::movement::info::MovementInfo;
//! use wrath_protocol::world::messages::player_movement::MsgMoveHeartbeat;
//! let info = MovementInfo::decode(&[0; 30])?;
//! let heartbeat = MsgMoveHeartbeat::try_new(Guid::new(0), info)?;
//! assert_eq!(heartbeat.encode_body()?, [0; 31]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

pub use self::angular::{
    MsgMoveSetFacing, MsgMoveSetPitch, MsgMoveStartPitchDown, MsgMoveStartPitchUp,
    MsgMoveStartTurnLeft, MsgMoveStartTurnRight, MsgMoveStopPitch, MsgMoveStopTurn,
};
pub use self::error::PlayerMovementError;
pub use self::linear::{
    MsgMoveJump, MsgMoveSetRunMode, MsgMoveSetWalkMode, MsgMoveStartForward,
    MsgMoveStartStrafeLeft, MsgMoveStartStrafeRight, MsgMoveStop, MsgMoveStopStrafe,
};
pub use self::vertical::{
    MsgMoveFallLand, MsgMoveHeartbeat, MsgMoveStartAscend, MsgMoveStartDescend, MsgMoveStartSwim,
    MsgMoveStopAscend, MsgMoveStopSwim, SmsgMoveUpdateCanTransitionBetweenSwimAndFly,
};
use crate::codec::WriteError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;
use crate::world::movement::info::MovementInfo;

mod angular;
mod error;
mod linear;
mod vertical;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Body {
    guid: Guid,
    info: MovementInfo,
}

impl Body {
    const fn new(guid: Guid, info: MovementInfo) -> Self {
        Self { guid, info }
    }

    fn decode(input: &[u8], opcode: u32) -> Result<Self, PlayerMovementError> {
        let mut reader = Reader::new(input);
        let body = Self::decode_from_reader(&mut reader, opcode)?;
        reader.finish()?;
        Ok(body)
    }

    fn decode_from_reader(
        reader: &mut Reader<'_>,
        opcode: u32,
    ) -> Result<Self, PlayerMovementError> {
        let guid = Guid::read_packed(reader)?;
        let info = MovementInfo::read(reader)
            .map_err(|source| PlayerMovementError::Movement { opcode, source })?;
        Ok(Self { guid, info })
    }

    fn len(&self) -> Result<usize, PlayerMovementError> {
        Ok(self
            .guid
            .encoded_packed_len()
            .checked_add(self.info.encoded_len())
            .ok_or(WriteError::LengthOverflow {
                field: "player movement body",
            })?)
    }

    fn encode(&self, opcode: u32) -> Result<Vec<u8>, PlayerMovementError> {
        let mut writer = Writer::with_capacity(self.len()?)?;
        self.guid.write_packed(&mut writer)?;
        self.info
            .write(&mut writer)
            .map_err(|source| PlayerMovementError::Movement { opcode, source })?;
        Ok(writer.finish())
    }
}

impl MsgMoveStartForward {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStop {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStartStrafeLeft {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStartStrafeRight {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStopStrafe {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveJump {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveSetRunMode {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveSetWalkMode {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStartTurnLeft {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStartTurnRight {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStopTurn {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStartPitchUp {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStartPitchDown {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStopPitch {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveSetFacing {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveSetPitch {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveFallLand {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStartSwim {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStopSwim {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveHeartbeat {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStartAscend {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStopAscend {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}

impl MsgMoveStartDescend {
    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, PlayerMovementError> {
        let body = Body::decode_from_reader(reader, Self::OPCODE)?;
        Self::try_new(body.guid, body.info)
    }
}
