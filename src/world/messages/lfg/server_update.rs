//! Queue status and joined-state update message bodies.

use super::LfgError;
use super::wire::{
    check_string_width, checked_add, checked_mul, count_u8, read_string, write_string,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

const MAX_COMMENT_WIRE_LEN: usize = 256;

/// Native-order wait and role demand fields from `SMSG_LFG_QUEUE_STATUS`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct LfgQueueStatus {
    /// Raw combined dungeon/type identifier.
    pub dungeon: u32,
    /// Native signed average wait estimate.
    pub average_wait: i32,
    /// Native signed tank wait estimate.
    pub tank_wait: i32,
    /// Native signed healer wait estimate.
    pub healer_wait: i32,
    /// Native signed damage wait estimate.
    pub damage_wait: i32,
    /// Native signed local-player wait estimate.
    pub player_wait: i32,
    /// Tank count.
    pub tanks_needed: u8,
    /// Healer count.
    pub healers_needed: u8,
    /// Damage count.
    pub damage_needed: u8,
    /// Raw queue timestamp.
    pub queued_time: u32,
}

/// `SMSG_LFG_QUEUE_STATUS` (`0x0365`, S→C).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgLfgQueueStatus {
    /// Queue status fields in native wire order.
    pub status: LfgQueueStatus,
}

impl SmsgLfgQueueStatus {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0365;

    /// Decodes one complete 31-byte body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        let status = LfgQueueStatus {
            dungeon: reader.read_u32_le()?,
            average_wait: reader.read_i32_le()?,
            tank_wait: reader.read_i32_le()?,
            healer_wait: reader.read_i32_le()?,
            damage_wait: reader.read_i32_le()?,
            player_wait: reader.read_i32_le()?,
            tanks_needed: reader.read_u8()?,
            healers_needed: reader.read_u8()?,
            damage_needed: reader.read_u8()?,
            queued_time: reader.read_u32_le()?,
        };
        Ok(Self { status })
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        31
    }

    /// Encodes the complete body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        let mut writer = Writer::with_capacity(31)?;
        writer.write_u32_le(self.status.dungeon)?;
        writer.write_i32_le(self.status.average_wait)?;
        writer.write_i32_le(self.status.tank_wait)?;
        writer.write_i32_le(self.status.healer_wait)?;
        writer.write_i32_le(self.status.damage_wait)?;
        writer.write_i32_le(self.status.player_wait)?;
        writer.write_u8(self.status.tanks_needed)?;
        writer.write_u8(self.status.healers_needed)?;
        writer.write_u8(self.status.damage_needed)?;
        writer.write_u32_le(self.status.queued_time)?;
        Ok(writer.finish())
    }
}

/// Conditional joined-state fields in `SMSG_LFG_UPDATE_PLAYER`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct LfgPlayerQueueState {
    /// Raw queued byte.
    pub queued: u8,
    /// Raw no-partial-clear byte.
    pub no_partial: u8,
    /// Raw achievement byte.
    pub achievements: u8,
    /// Selected dungeon slots; count is one byte.
    pub dungeons: Vec<u32>,
    /// Raw comment bytes excluding the NUL.
    pub comment: WireCString,
}

/// `SMSG_LFG_UPDATE_PLAYER` (`0x0367`, S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgLfgUpdatePlayer {
    /// Raw update reason byte.
    pub update_type: u8,
    /// Raw joined selector; zero omits `queue_state`, any nonzero includes it.
    pub joined: u8,
    /// Conditional tail selected by `joined != 0`.
    pub queue_state: Option<LfgPlayerQueueState>,
}

impl SmsgLfgUpdatePlayer {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0367;

    /// Decodes one complete player-state update.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        let update_type = reader.read_u8()?;
        let joined = reader.read_u8()?;
        let queue_state = if joined != 0 {
            let queued = reader.read_u8()?;
            let no_partial = reader.read_u8()?;
            let achievements = reader.read_u8()?;
            let count = usize::from(reader.read_u8()?);
            let dungeons = reader.read_u32_vec(count, 1)?;
            let comment = read_string(reader, MAX_COMMENT_WIRE_LEN, 0)?;
            Some(LfgPlayerQueueState {
                queued,
                no_partial,
                achievements,
                dungeons,
                comment,
            })
        } else {
            None
        };
        Ok(Self {
            update_type,
            joined,
            queue_state,
        })
    }

    /// Returns checked complete body width and validates selector/tail agreement.
    /// # Errors
    /// Returns `LfgError` if a count, selector, string width, or checked size is invalid.
    pub fn encoded_body_len(&self) -> Result<usize, LfgError> {
        match (self.joined != 0, self.queue_state.as_ref()) {
            (false, None) => Ok(2),
            (true, Some(state)) => {
                let _ = count_u8(state.dungeons.len(), "player dungeon slots")?;
                let comment = check_string_width(&state.comment, MAX_COMMENT_WIRE_LEN, "comment")?;
                let dungeons = checked_mul(state.dungeons.len(), 4, "player dungeon bytes")?;
                let mut length = 6_usize;
                length = checked_add(length, dungeons, "SMSG_LFG_UPDATE_PLAYER body")?;
                checked_add(length, comment, "SMSG_LFG_UPDATE_PLAYER body")
            }
            _ => Err(LfgError::InvalidConditionalState {
                field: "joined",
                value: u64::from(self.joined),
            }),
        }
    }

    /// Encodes the complete body after validating all conditional/count fields.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, LfgError> {
        let capacity = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(capacity)?;
        writer.write_u8(self.update_type)?;
        writer.write_u8(self.joined)?;
        if let Some(state) = &self.queue_state {
            writer.write_u8(state.queued)?;
            writer.write_u8(state.no_partial)?;
            writer.write_u8(state.achievements)?;
            writer.write_u8(count_u8(state.dungeons.len(), "player dungeon slots")?)?;
            for dungeon in &state.dungeons {
                writer.write_u32_le(*dungeon)?;
            }
            write_string(&mut writer, &state.comment)?;
        }
        Ok(writer.finish())
    }
}

/// Conditional joined-state fields in `SMSG_LFG_UPDATE_PARTY`.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct LfgPartyQueueState {
    /// Raw LFG joined byte.
    pub lfg_joined: u8,
    /// Raw queued byte.
    pub queued: u8,
    /// Raw no-partial-clear byte.
    pub no_partial: u8,
    /// Raw achievement byte.
    pub achievements: u8,
    /// Three role bytes retained by native client.
    pub roles: [u8; 3],
    /// Selected dungeon slots; count is one byte.
    pub dungeons: Vec<u32>,
    /// Raw comment bytes excluding the NUL.
    pub comment: WireCString,
}

/// `SMSG_LFG_UPDATE_PARTY` (`0x0368`, S→C).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgLfgUpdateParty {
    /// Raw update reason byte.
    pub update_type: u8,
    /// Raw joined selector; zero omits `queue_state`, any nonzero includes it.
    pub joined: u8,
    /// Conditional tail selected by `joined != 0`.
    pub queue_state: Option<LfgPartyQueueState>,
}

impl SmsgLfgUpdateParty {
    /// Native world opcode.
    pub const OPCODE: u16 = 0x0368;

    /// Decodes one complete party-state update.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, LfgError> {
        let update_type = reader.read_u8()?;
        let joined = reader.read_u8()?;
        let queue_state = if joined != 0 {
            let lfg_joined = reader.read_u8()?;
            let queued = reader.read_u8()?;
            let no_partial = reader.read_u8()?;
            let achievements = reader.read_u8()?;
            let roles = reader.read_array::<3>()?;
            let count = usize::from(reader.read_u8()?);
            let dungeons = reader.read_u32_vec(count, 1)?;
            let comment = read_string(reader, MAX_COMMENT_WIRE_LEN, 0)?;
            Some(LfgPartyQueueState {
                lfg_joined,
                queued,
                no_partial,
                achievements,
                roles,
                dungeons,
                comment,
            })
        } else {
            None
        };
        Ok(Self {
            update_type,
            joined,
            queue_state,
        })
    }

    /// Returns checked complete body width and validates selector/tail agreement.
    /// # Errors
    /// Returns `LfgError` if a count, selector, string width, or checked size is invalid.
    pub fn encoded_body_len(&self) -> Result<usize, LfgError> {
        match (self.joined != 0, self.queue_state.as_ref()) {
            (false, None) => Ok(2),
            (true, Some(state)) => {
                let _ = count_u8(state.dungeons.len(), "party dungeon slots")?;
                let comment = check_string_width(&state.comment, MAX_COMMENT_WIRE_LEN, "comment")?;
                let dungeons = checked_mul(state.dungeons.len(), 4, "party dungeon bytes")?;
                let mut length = 10_usize;
                length = checked_add(length, dungeons, "SMSG_LFG_UPDATE_PARTY body")?;
                checked_add(length, comment, "SMSG_LFG_UPDATE_PARTY body")
            }
            _ => Err(LfgError::InvalidConditionalState {
                field: "joined",
                value: u64::from(self.joined),
            }),
        }
    }

    /// Encodes the complete body after validating all conditional/count fields.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, LfgError> {
        let capacity = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(capacity)?;
        writer.write_u8(self.update_type)?;
        writer.write_u8(self.joined)?;
        if let Some(state) = &self.queue_state {
            writer.write_u8(state.lfg_joined)?;
            writer.write_u8(state.queued)?;
            writer.write_u8(state.no_partial)?;
            writer.write_u8(state.achievements)?;
            writer.write_bytes(&state.roles)?;
            writer.write_u8(count_u8(state.dungeons.len(), "party dungeon slots")?)?;
            for dungeon in &state.dungeons {
                writer.write_u32_le(*dungeon)?;
            }
            write_string(&mut writer, &state.comment)?;
        }
        Ok(writer.finish())
    }
}
