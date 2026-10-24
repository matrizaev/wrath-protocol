//! Client requests and the empty client halves of shared `PvP` opcodes.

use super::BattlegroundError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

fn decode_empty(input: &[u8]) -> Result<(), BattlegroundError> {
    Reader::new(input).finish()?;
    Ok(())
}

fn encode_empty() -> Result<Vec<u8>, BattlegroundError> {
    Ok(Writer::with_capacity(0)?.finish())
}

/// Eight-byte opaque queue selector shared by battlefield status and requests.
///
/// Native client reads/writes this as one `u64`; its field-bit interpretation
/// is not part of this codec's public contract.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct BattlefieldQueueData(u64);

impl BattlefieldQueueData {
    /// Decodes the exact eight-byte descriptor.
    ///
    /// # Errors
    ///
    /// Returns a typed read error for truncation or trailing bytes.
    pub fn decode(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self(reader.read_u64_le()?);
        reader.finish()?;
        Ok(value)
    }

    /// Encodes eight bytes in native field order.
    ///
    /// # Errors
    ///
    /// Returns a typed output allocation or size error.
    pub fn encode(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(8)?;
        self.write(&mut writer)?;
        Ok(writer.finish())
    }

    /// Returns encoded descriptor length, always eight.
    #[must_use]
    pub const fn encoded_len(self) -> usize {
        8
    }

    /// Wraps the exact raw queue selector without interpreting bits.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the exact raw queue selector.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }

    pub(super) fn read(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Ok(Self(reader.read_u64_le()?))
    }

    pub(super) fn write(self, writer: &mut Writer) -> Result<(), BattlegroundError> {
        writer.write_u64_le(self.0)?;
        Ok(())
    }

    pub(super) const fn is_zero(self) -> bool {
        self.0 == 0
    }
}

/// `CMSG_BATTLEFIELD_LIST` (C→S, opcode `0x023C`), six-byte request.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBattlefieldList {
    /// Battleground type identifier.
    pub battleground_type: u32,
    /// Raw request location selector.
    pub location: u8,
    /// Raw experience-gain selector.
    pub can_gain_exp: u8,
}

impl CmsgBattlefieldList {
    /// Decodes the exact six-byte request.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            battleground_type: reader.read_u32_le()?,
            location: reader.read_u8()?,
            can_gain_exp: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Encodes the request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.battleground_type)?;
        writer.write_u8(self.location)?;
        writer.write_u8(self.can_gain_exp)?;
        Ok(writer.finish())
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(6)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x023C;
}

/// `CMSG_TOGGLE_PVP` (C→S, opcode `0x0253`).
///
/// Native client has both a zero-byte toggle sender and a one-byte setter.
/// The optional octet is retained raw; only body lengths zero and one are valid.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgTogglePvp {
    /// Optional raw enable-PvP octet.
    pub enable_pvp: Option<u8>,
}

impl CmsgTogglePvp {
    /// Decodes either native body form: empty toggle or one raw octet.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let enable_pvp = match input.len() {
            0 => None,
            1 => input.first().copied(),
            _ => {
                return Err(BattlegroundError::BodyLength {
                    field: "CMSG_TOGGLE_PVP",
                    actual: input.len(),
                    expected: "zero or one byte",
                });
            }
        };
        Ok(Self { enable_pvp })
    }

    /// Encodes the zero- or one-byte native form.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        if let Some(value) = self.enable_pvp {
            writer.write_u8(value)?;
        }
        Ok(writer.finish())
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// The optional octet gives a fixed representable length.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(usize::from(self.enable_pvp.is_some()))
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x0253;
}

/// `CMSG_BATTLEFIELD_STATUS` (C→S, opcode `0x02D3`), empty refresh request.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBattlefieldStatus;

impl CmsgBattlefieldStatus {
    /// Decodes the exact empty request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Encodes the empty request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] if output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        encode_empty()
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// The empty body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(0)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x02D3;
}

/// `CMSG_BATTLEFIELD_PORT` (C→S, opcode `0x02D5`), nine-byte action request.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBattlefieldPort {
    /// Eight-byte queue descriptor.
    pub queue_data: BattlefieldQueueData,
    /// Raw enter/leave action byte.
    pub action: u8,
}

impl CmsgBattlefieldPort {
    /// Decodes the exact nine-byte request.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            queue_data: BattlefieldQueueData::read(&mut reader)?,
            action: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Encodes the request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.queue_data.write(&mut writer)?;
        writer.write_u8(self.action)?;
        Ok(writer.finish())
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(9)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x02D5;
}

/// `MSG_INSPECT_HONOR_STATS` (C→S, opcode `0x02D6`), full target GUID request.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgInspectHonorStats {
    /// Target player's complete GUID.
    pub target: Guid,
}

impl CmsgInspectHonorStats {
    /// Decodes the exact eight-byte request.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let target = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { target })
    }

    /// Encodes the request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.target.value())?;
        Ok(writer.finish())
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(8)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x02D6;
}

/// `CMSG_BATTLEMASTER_HELLO` (C→S, opcode `0x02D7`), full NPC GUID.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBattlemasterHello {
    /// Battlemaster's complete GUID.
    pub battlemaster: Guid,
}

impl CmsgBattlemasterHello {
    /// Decodes the exact eight-byte request.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let battlemaster = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { battlemaster })
    }

    /// Encodes the request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.battlemaster.value())?;
        Ok(writer.finish())
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(8)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x02D7;
}

/// Client half of `MSG_PVP_LOG_DATA` (C→S, opcode `0x02E0`), empty request.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgPvpLogData;

impl CmsgPvpLogData {
    /// Decodes the exact empty request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Encodes the empty request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] if output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        encode_empty()
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// The empty body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(0)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x02E0;
}

/// `CMSG_LEAVE_BATTLEFIELD` (C→S, opcode `0x02E1`), raw queue descriptor.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLeaveBattlefield {
    /// Eight-byte queue descriptor retained from battlefield status.
    pub queue_data: BattlefieldQueueData,
}

impl CmsgLeaveBattlefield {
    /// Decodes the exact eight-byte request.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let queue_data = BattlefieldQueueData::read(&mut reader)?;
        reader.finish()?;
        Ok(Self { queue_data })
    }

    /// Encodes the request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        self.queue_data.write(&mut writer)?;
        Ok(writer.finish())
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(8)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x02E1;
}

/// `CMSG_AREA_SPIRIT_HEALER_QUEUE` (C→S, opcode `0x02E3`), full healer GUID.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgAreaSpiritHealerQueue {
    /// Area spirit healer's complete GUID.
    pub healer: Guid,
}

impl CmsgAreaSpiritHealerQueue {
    /// Decodes the exact eight-byte request.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let healer = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { healer })
    }

    /// Encodes the request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.healer.value())?;
        Ok(writer.finish())
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(8)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x02E3;
}

/// Client half of `MSG_BATTLEGROUND_PLAYER_POSITIONS` (C→S, opcode `0x02E9`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBattlegroundPlayerPositions;

impl CmsgBattlegroundPlayerPositions {
    /// Decodes the exact empty request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Encodes the empty request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] if output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        encode_empty()
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// The empty body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(0)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x02E9;
}

/// `CMSG_BATTLEMASTER_JOIN` (C→S, opcode `0x02EE`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBattlemasterJoin {
    /// Battlemaster's complete GUID.
    pub battlemaster: Guid,
    /// Battleground type identifier.
    pub battleground_type: u32,
    /// Client instance identifier, zero when no list instance is selected.
    pub instance_id: u32,
    /// Raw group-join selector.
    pub join_as_group: u8,
}

impl CmsgBattlemasterJoin {
    /// Decodes the exact 17-byte request.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            battlemaster: Guid::new(reader.read_u64_le()?),
            battleground_type: reader.read_u32_le()?,
            instance_id: reader.read_u32_le()?,
            join_as_group: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Encodes the request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.battlemaster.value())?;
        writer.write_u32_le(self.battleground_type)?;
        writer.write_u32_le(self.instance_id)?;
        writer.write_u8(self.join_as_group)?;
        Ok(writer.finish())
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(17)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x02EE;
}

/// `CMSG_BATTLEMASTER_JOIN_ARENA` (C→S, opcode `0x0358`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBattlemasterJoinArena {
    /// Battlemaster's complete GUID.
    pub battlemaster: Guid,
    /// Raw arena-list index octet sent by native client.
    pub arena_index: u8,
    /// Raw group-join selector.
    pub as_group: u8,
    /// Raw rated-match selector.
    pub rated: u8,
}

impl CmsgBattlemasterJoinArena {
    /// Decodes the exact 11-byte request.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            battlemaster: Guid::new(reader.read_u64_le()?),
            arena_index: reader.read_u8()?,
            as_group: reader.read_u8()?,
            rated: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Encodes the request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.battlemaster.value())?;
        writer.write_u8(self.arena_index)?;
        writer.write_u8(self.as_group)?;
        writer.write_u8(self.rated)?;
        Ok(writer.finish())
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(11)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x0358;
}

/// `CMSG_REPORT_PVP_AFK` (C→S, opcode `0x03E4`), full target GUID.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgReportPvpAfk {
    /// Reported player's complete GUID.
    pub player: Guid,
}

impl CmsgReportPvpAfk {
    /// Decodes the exact eight-byte request.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let player = Guid::new(reader.read_u64_le()?);
        reader.finish()?;
        Ok(Self { player })
    }

    /// Encodes the request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u64_le(self.player.value())?;
        Ok(writer.finish())
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(8)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x03E4;
}

/// `CMSG_BATTLEFIELD_MGR_QUEUE_REQUEST` (C→S, opcode `0x04E3`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBattlefieldMgrQueueRequest {
    /// Raw queue identifier.
    pub battle_id: u32,
}

impl CmsgBattlefieldMgrQueueRequest {
    /// Decodes the exact four-byte request.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let battle_id = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self { battle_id })
    }

    /// Encodes the request body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.battle_id)?;
        Ok(writer.finish())
    }

    /// Returns exact encoded body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(4)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x04E3;
}
