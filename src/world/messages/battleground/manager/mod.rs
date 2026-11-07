//! Battlefield-manager invitation, queue, entry, and exit messages.

use super::BattlegroundError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// `SMSG_BATTLEFIELD_MGR_ENTRY_INVITE` (S→C, opcode `0x04DE`), three `u32`s.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBattlefieldMgrEntryInvite {
    /// Battle/queue identifier.
    pub battle_id: u32,
    /// Area identifier.
    pub area_id: u32,
    /// Invitation expiry time in seconds.
    pub accept_time: u32,
}

impl SmsgBattlefieldMgrEntryInvite {
    /// Decodes the exact 12-byte body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            battle_id: reader.read_u32_le()?,
            area_id: reader.read_u32_le()?,
            accept_time: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(12)?)
    }

    /// Encodes the body in native field order.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.battle_id)?;
        writer.write_u32_le(self.area_id)?;
        writer.write_u32_le(self.accept_time)?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(12)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x04DE;
}

/// `CMSG_BATTLEFIELD_MGR_ENTRY_INVITE_RESPONSE` (C→S, opcode `0x04DF`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBattlefieldMgrEntryInviteResponse {
    /// Battle/queue identifier.
    pub battle_id: u32,
    /// Raw acceptance octet.
    pub accepted: u8,
}

impl CmsgBattlefieldMgrEntryInviteResponse {
    /// Decodes the exact five-byte body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            battle_id: reader.read_u32_le()?,
            accepted: reader.read_u8()?,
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
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.battle_id)?;
        writer.write_u8(self.accepted)?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(5)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x04DF;
}

/// `SMSG_BATTLEFIELD_MGR_ENTERED` (S→C, opcode `0x04E0`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBattlefieldMgrEntered {
    /// Queue identifier.
    pub battle_id: u32,
    /// Raw invitation-state octet.
    pub invited: u8,
    /// Raw offense-team octet.
    pub on_offense: u8,
    /// Raw AFK-clear octet.
    pub cleared_afk: u8,
}

impl SmsgBattlefieldMgrEntered {
    /// Decodes the exact seven-byte body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            battle_id: reader.read_u32_le()?,
            invited: reader.read_u8()?,
            on_offense: reader.read_u8()?,
            cleared_afk: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(7)?)
    }

    /// Encodes the body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.battle_id)?;
        writer.write_u8(self.invited)?;
        writer.write_u8(self.on_offense)?;
        writer.write_u8(self.cleared_afk)?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(7)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x04E0;
}

/// `SMSG_BATTLEFIELD_MGR_QUEUE_INVITE` (S→C, opcode `0x04E1`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBattlefieldMgrQueueInvite {
    /// Queue identifier.
    pub battle_id: u32,
    /// Raw warmup selector.
    pub warmup: u8,
}

impl SmsgBattlefieldMgrQueueInvite {
    /// Decodes the exact five-byte body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            battle_id: reader.read_u32_le()?,
            warmup: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(5)?)
    }

    /// Encodes the body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.battle_id)?;
        writer.write_u8(self.warmup)?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(5)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x04E1;
}

/// `CMSG_BATTLEFIELD_MGR_QUEUE_INVITE_RESPONSE` (C→S, opcode `0x04E2`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBattlefieldMgrQueueInviteResponse {
    /// Queue identifier.
    pub battle_id: u32,
    /// Raw acceptance octet.
    pub accepted: u8,
}

impl CmsgBattlefieldMgrQueueInviteResponse {
    /// Decodes the exact five-byte body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            battle_id: reader.read_u32_le()?,
            accepted: reader.read_u8()?,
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
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.battle_id)?;
        writer.write_u8(self.accepted)?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(5)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x04E2;
}

/// `SMSG_BATTLEFIELD_MGR_QUEUE_REQUEST_RESPONSE` (S→C, opcode `0x04E4`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBattlefieldMgrQueueRequestResponse {
    /// Queue identifier.
    pub battle_id: u32,
    /// Area identifier.
    pub area_id: u32,
    /// Raw accepted selector.
    pub accepted: u8,
    /// Raw logging-in selector.
    pub logging_in: u8,
    /// Raw warmup selector.
    pub warmup: u8,
}

impl SmsgBattlefieldMgrQueueRequestResponse {
    /// Decodes the exact 11-byte body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            battle_id: reader.read_u32_le()?,
            area_id: reader.read_u32_le()?,
            accepted: reader.read_u8()?,
            logging_in: reader.read_u8()?,
            warmup: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(11)?)
    }

    /// Encodes the body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.battle_id)?;
        writer.write_u32_le(self.area_id)?;
        writer.write_u8(self.accepted)?;
        writer.write_u8(self.logging_in)?;
        writer.write_u8(self.warmup)?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(11)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x04E4;
}

/// `SMSG_BATTLEFIELD_MGR_EJECT_PENDING` (S→C, opcode `0x04E5`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBattlefieldMgrEjectPending {
    /// Queue identifier.
    pub battle_id: u32,
    /// Raw remove-pending selector.
    pub remove: u8,
}

impl SmsgBattlefieldMgrEjectPending {
    /// Decodes the exact five-byte body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            battle_id: reader.read_u32_le()?,
            remove: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(5)?)
    }

    /// Encodes the body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.battle_id)?;
        writer.write_u8(self.remove)?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(5)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x04E5;
}

/// `SMSG_BATTLEFIELD_MGR_EJECTED` (S→C, opcode `0x04E6`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBattlefieldMgrEjected {
    /// Queue identifier.
    pub battle_id: u32,
    /// Raw ejection reason.
    pub reason: u8,
    /// Raw battleground state.
    pub battle_status: u8,
    /// Raw relocation selector.
    pub relocated: u8,
}

impl SmsgBattlefieldMgrEjected {
    /// Decodes the exact seven-byte body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            battle_id: reader.read_u32_le()?,
            reason: reader.read_u8()?,
            battle_status: reader.read_u8()?,
            relocated: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(7)?)
    }

    /// Encodes the body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.battle_id)?;
        writer.write_u8(self.reason)?;
        writer.write_u8(self.battle_status)?;
        writer.write_u8(self.relocated)?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(7)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x04E6;
}

/// `CMSG_BATTLEFIELD_MGR_EXIT_REQUEST` (C→S, opcode `0x04E7`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgBattlefieldMgrExitRequest {
    /// Queue identifier.
    pub battle_id: u32,
}

impl CmsgBattlefieldMgrExitRequest {
    /// Decodes the exact four-byte body.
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

    /// Encodes the body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.battle_id)?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(4)
    }

    /// Native client opcode.
    pub const OPCODE: u32 = 0x04E7;
}

/// `SMSG_BATTLEFIELD_MGR_STATE_CHANGE` (S→C, opcode `0x04E8`), two raw words.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgBattlefieldMgrStateChange {
    /// Previous raw manager-state word.
    pub old_state: u32,
    /// Current raw manager-state word.
    pub new_state: u32,
}

impl SmsgBattlefieldMgrStateChange {
    /// Decodes the exact eight-byte body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, BattlegroundError> {
        let mut reader = Reader::new(input);
        let value = Self {
            old_state: reader.read_u32_le()?,
            new_state: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, BattlegroundError> {
        Self::decode_body(reader.take(8)?)
    }

    /// Encodes the body.
    ///
    /// # Errors
    /// Returns [`BattlegroundError`] for wire read failures, invalid invariants,
    /// allocation failures, or checked size and write errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, BattlegroundError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.old_state)?;
        writer.write_u32_le(self.new_state)?;
        Ok(writer.finish())
    }

    /// Returns exact body length.
    ///
    /// # Errors
    /// The fixed-size body length is always representable.
    pub fn encoded_body_len(&self) -> Result<usize, BattlegroundError> {
        Ok(8)
    }

    /// Native server opcode.
    pub const OPCODE: u16 = 0x04E8;
}
