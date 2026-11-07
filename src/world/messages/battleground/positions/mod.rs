//! Battleground player-position exchange and join/leave notifications.

use std::collections::TryReserveError;

use super::BattlegroundError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{F32Bits, Guid};

const MAX_TEAMMATE_POSITIONS: u32 = 40;
const MAX_FLAG_CARRIERS: u32 = 2;
const COUNT_FIELD_BYTES: usize = 4;

/// GUID and raw binary32 coordinates in a position record.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct PlayerPosition {
    /// Player's complete GUID.
    pub player: Guid,
    /// Raw X-coordinate binary32 bits.
    pub x: F32Bits,
    /// Raw Y-coordinate binary32 bits.
    pub y: F32Bits,
}

impl PlayerPosition {
    fn read(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Ok(Self {
            player: Guid::new(reader.read_u64_le()?),
            x: F32Bits::from_bits(reader.read_u32_le()?),
            y: F32Bits::from_bits(reader.read_u32_le()?),
        })
    }

    fn write(self, writer: &mut Writer) -> Result<(), BattlegroundError> {
        writer.write_u64_le(self.player.value())?;
        writer.write_u32_le(self.x.bits())?;
        writer.write_u32_le(self.y.bits())?;
        Ok(())
    }
}

/// Server half of `MSG_BATTLEGROUND_PLAYER_POSITIONS` (S→C, opcode `0x02E9`).
///
/// Both counts are `u32`. Native arrays contain 40 teammate entries and two
/// flag-carrier entries; larger values can overrun client receiver storage.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBattlegroundPlayerPositions {
    teammates: Vec<PlayerPosition>,
    carriers: Vec<PlayerPosition>,
}

impl SmsgBattlegroundPlayerPositions {
    /// Constructs a positions update within native receiver capacities.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn new(
        teammates: Vec<PlayerPosition>,
        carriers: Vec<PlayerPosition>,
    ) -> Result<Self, BattlegroundError> {
        let teammate_count = wire_count(teammates.len(), "teammate positions")?;
        if teammate_count > MAX_TEAMMATE_POSITIONS {
            return Err(BattlegroundError::CountLimitExceeded {
                field: "teammate positions",
                count: teammate_count,
                maximum: MAX_TEAMMATE_POSITIONS,
            });
        }
        let carrier_count = wire_count(carriers.len(), "flag carriers")?;
        if carrier_count > MAX_FLAG_CARRIERS {
            return Err(BattlegroundError::CountLimitExceeded {
                field: "flag carriers",
                count: carrier_count,
                maximum: MAX_FLAG_CARRIERS,
            });
        }
        Ok(Self {
            teammates,
            carriers,
        })
    }

    /// Returns teammate positions in wire order.
    #[must_use]
    pub fn teammates(&self) -> &[PlayerPosition] {
        &self.teammates
    }

    /// Returns flag-carrier positions in wire order.
    #[must_use]
    pub fn carriers(&self) -> &[PlayerPosition] {
        &self.carriers
    }

    /// Decodes a complete positions update, validating each native count before
    /// reserving or iterating.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        let teammates = read_positions(
            reader,
            "teammate positions",
            MAX_TEAMMATE_POSITIONS,
            COUNT_FIELD_BYTES,
        )?;
        let carriers = read_positions(reader, "flag carriers", MAX_FLAG_CARRIERS, 0)?;
        Self::new(teammates, carriers)
    }

    /// Encodes both derived `u32` counts and all records.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let teammate_count = wire_count(self.teammates.len(), "teammate positions")?;
        let carrier_count = wire_count(self.carriers.len(), "flag carriers")?;
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(teammate_count)?;
        for position in &self.teammates {
            position.write(&mut writer)?;
        }
        writer.write_u32_le(carrier_count)?;
        for position in &self.carriers {
            position.write(&mut writer)?;
        }
        Ok(writer.finish())
    }

    /// Returns checked body size.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        let teammate_bytes =
            self.teammates
                .len()
                .checked_mul(16)
                .ok_or(BattlegroundError::LengthOverflow {
                    field: "teammate position bytes",
                })?;
        let carrier_bytes =
            self.carriers
                .len()
                .checked_mul(16)
                .ok_or(BattlegroundError::LengthOverflow {
                    field: "carrier position bytes",
                })?;
        8_usize
            .checked_add(teammate_bytes)
            .and_then(|length| length.checked_add(carrier_bytes))
            .ok_or(BattlegroundError::LengthOverflow {
                field: "player positions body",
            })
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x02E9;
}

fn wire_count(length: usize, field: &'static str) -> Result<u32, BattlegroundError> {
    u32::try_from(length).map_err(|_| BattlegroundError::LengthOverflow {
        field: match field {
            "teammate positions" => "teammate position count u32",
            _ => "carrier count u32",
        },
    })
}

fn read_positions(
    reader: &mut Reader<'_>,
    field: &'static str,
    maximum: u32,
    minimum_remaining: usize,
) -> Result<Vec<PlayerPosition>, BattlegroundError> {
    let raw_count = reader.read_u32_le()?;
    if raw_count > maximum {
        return Err(BattlegroundError::CountLimitExceeded {
            field,
            count: raw_count,
            maximum,
        });
    }
    let count = usize::try_from(raw_count).map_err(|_| BattlegroundError::CountTooLarge {
        field,
        count: raw_count,
    })?;
    let required = count
        .checked_mul(16)
        .ok_or(BattlegroundError::LengthOverflow {
            field: "position records minimum byte length",
        })?;
    let required =
        required
            .checked_add(minimum_remaining)
            .ok_or(BattlegroundError::LengthOverflow {
                field: "position records and required suffix",
            })?;
    let available = reader.remaining()?;
    if required > available {
        return Err(BattlegroundError::CountInfeasible {
            field,
            count: raw_count,
            required,
            available,
        });
    }
    let mut positions = Vec::new();
    positions
        .try_reserve_exact(count)
        .map_err(|source: TryReserveError| BattlegroundError::Allocation { field, source })?;
    for _ in 0..count {
        positions.push(PlayerPosition::read(reader)?);
    }
    Ok(positions)
}

/// `SMSG_AREA_SPIRIT_HEALER_TIME` (S→C, opcode `0x02E4`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgAreaSpiritHealerTime {
    /// Area spirit healer's complete GUID.
    pub healer: Guid,
    /// Remaining resurrection time in milliseconds.
    pub next_resurrect_time: u32,
}

impl SmsgAreaSpiritHealerTime {
    /// Decodes the exact 12-byte body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            healer: Guid::new(reader.read_u64_le()?),
            next_resurrect_time: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    /// Encodes the body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(12)?;
        writer.write_u64_le(self.healer.value())?;
        writer.write_u32_le(self.next_resurrect_time)?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(12)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(12)?)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x02E4;
}

/// `SMSG_BATTLEGROUND_PLAYER_JOINED` (S→C, opcode `0x02EC`), full GUID.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBattlegroundPlayerJoined {
    /// Joined player's complete GUID.
    pub player: Guid,
}

impl SmsgBattlegroundPlayerJoined {
    /// Decodes the exact eight-byte body.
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

    /// Encodes the body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.player.value())?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(8)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(8)?)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x02EC;
}

/// `SMSG_BATTLEGROUND_PLAYER_LEFT` (S→C, opcode `0x02ED`), full GUID.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBattlegroundPlayerLeft {
    /// Departed player's complete GUID.
    pub player: Guid,
}

impl SmsgBattlegroundPlayerLeft {
    /// Decodes the exact eight-byte body.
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

    /// Encodes the body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(8)?;
        writer.write_u64_le(self.player.value())?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(8)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(8)?)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x02ED;
}
