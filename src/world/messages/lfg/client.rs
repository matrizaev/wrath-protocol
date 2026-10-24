//! Client-to-server LFG message bodies.

use super::LfgError;
use super::wire::{
    check_string_width, checked_add, checked_mul, count_u8, read_string_at_end, write_string,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

const MAX_COMMENT_WIRE_LEN: usize = 256;

fn decode_empty(input: &[u8]) -> Result<(), LfgError> {
    Reader::new(input).finish()?;
    Ok(())
}

fn encode_empty() -> Result<Vec<u8>, LfgError> {
    Ok(Writer::with_capacity(0)?.finish())
}

/// Empty `CMSG_LFG_GET_STATUS` request (`0x0296`, C→S).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLfgGetStatus;

impl CmsgLfgGetStatus {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x0296;

    /// Decodes an empty complete body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        0
    }

    /// Encodes an empty body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        encode_empty()
    }
}

/// `CMSG_LFG_JOIN` client request (`0x035C`, C→S).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CmsgLfgJoin {
    /// Raw role mask; unknown bits are preserved.
    pub roles: u32,
    /// Raw no-partial-clear flag byte.
    pub no_partial_clear: u8,
    /// Raw achievements flag byte.
    pub achievements: u8,
    /// Selected dungeon slot identifiers; count is one byte.
    pub slots: Vec<u32>,
    /// Native sender writes the count byte before exactly three need bytes.
    /// Stock client emits `3`; retain other raw values when decoding.
    pub needs_count: u8,
    /// Three native need/role bytes.
    pub needs: [u8; 3],
    /// Comment bytes excluding NUL, without UTF-8 interpretation.
    pub comment: WireCString,
}

impl CmsgLfgJoin {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x035C;

    /// Decodes one complete client request.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let roles = reader.read_u32_le()?;
        let no_partial_clear = reader.read_u8()?;
        let achievements = reader.read_u8()?;
        let slot_count = usize::from(reader.read_u8()?);
        let slots = reader.read_u32_vec(slot_count, 5)?;
        let needs_count = reader.read_u8()?;
        let needs = reader.read_array::<3>()?;
        let comment = read_string_at_end(&mut reader, MAX_COMMENT_WIRE_LEN)?;
        reader.finish()?;
        Ok(Self {
            roles,
            no_partial_clear,
            achievements,
            slots,
            needs_count,
            needs,
            comment,
        })
    }

    /// Returns checked complete body width.
    /// # Errors
    /// Returns `LfgError` if a count, selector, string width, or checked size is invalid.
    pub fn encoded_body_len(&self) -> Result<usize, LfgError> {
        let _ = count_u8(self.slots.len(), "selected dungeon slots")?;
        let comment_len = check_string_width(&self.comment, MAX_COMMENT_WIRE_LEN, "comment")?;
        let slots_len = checked_mul(self.slots.len(), 4, "selected dungeon slot bytes")?;
        let mut length = 4_usize;
        for width in [1_usize, 1, 1, slots_len, 1, 3, comment_len] {
            length = checked_add(length, width, "CMSG_LFG_JOIN body")?;
        }
        Ok(length)
    }

    /// Encodes the complete body, with all count/string checks before writing.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, LfgError> {
        let capacity = self.encoded_body_len()?;
        let slot_count = count_u8(self.slots.len(), "selected dungeon slots")?;
        let mut writer = Writer::with_capacity(capacity)?;
        writer.write_u32_le(self.roles)?;
        writer.write_u8(self.no_partial_clear)?;
        writer.write_u8(self.achievements)?;
        writer.write_u8(slot_count)?;
        for slot in &self.slots {
            writer.write_u32_le(*slot)?;
        }
        writer.write_u8(self.needs_count)?;
        writer.write_bytes(&self.needs)?;
        write_string(&mut writer, &self.comment)?;
        Ok(writer.finish())
    }
}

/// Empty `CMSG_LFG_LEAVE` request (`0x035D`, C→S).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLfgLeave;

impl CmsgLfgLeave {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x035D;

    /// Decodes an empty complete body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        0
    }

    /// Encodes an empty body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        encode_empty()
    }
}

/// `CMSG_SEARCH_LFG_JOIN` request (`0x035E`, C→S).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSearchLfgJoin {
    /// Raw combined dungeon/type identifier.
    pub dungeon_id: u32,
}

impl CmsgSearchLfgJoin {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x035E;

    /// Decodes one complete four-byte body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self {
            dungeon_id: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        4
    }

    /// Encodes the complete body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.dungeon_id)?;
        Ok(writer.finish())
    }
}

/// `CMSG_SEARCH_LFG_LEAVE` request (`0x035F`, C→S).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSearchLfgLeave {
    /// Raw combined dungeon/type identifier.
    pub dungeon_id: u32,
}

impl CmsgSearchLfgLeave {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x035F;

    /// Decodes one complete four-byte body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self {
            dungeon_id: reader.read_u32_le()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        4
    }

    /// Encodes the complete body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.dungeon_id)?;
        Ok(writer.finish())
    }
}

/// `CMSG_LFG_PROPOSAL_RESULT` answer (`0x0362`, C→S).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLfgProposalResult {
    /// Raw proposal identifier.
    pub proposal_id: u32,
    /// Raw accept/reject byte; noncanonical values are preserved.
    pub accept: u8,
}

impl CmsgLfgProposalResult {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x0362;

    /// Decodes one complete five-byte body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self {
            proposal_id: reader.read_u32_le()?,
            accept: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        5
    }

    /// Encodes the complete body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        let mut writer = Writer::with_capacity(5)?;
        writer.write_u32_le(self.proposal_id)?;
        writer.write_u8(self.accept)?;
        Ok(writer.finish())
    }
}

/// `CMSG_SET_LFG_COMMENT` request (`0x0366`, C→S).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CmsgSetLfgComment {
    /// Raw comment bytes excluding the wire NUL.
    pub comment: WireCString,
}

impl CmsgSetLfgComment {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x0366;

    /// Decodes one complete comment body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let comment = read_string_at_end(&mut reader, MAX_COMMENT_WIRE_LEN)?;
        reader.finish()?;
        Ok(Self { comment })
    }

    /// Returns checked complete body width.
    /// # Errors
    /// Returns `LfgError` if a count, selector, string width, or checked size is invalid.
    pub fn encoded_body_len(&self) -> Result<usize, LfgError> {
        check_string_width(&self.comment, MAX_COMMENT_WIRE_LEN, "comment")
    }

    /// Encodes the complete body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, LfgError> {
        let capacity = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(capacity)?;
        write_string(&mut writer, &self.comment)?;
        Ok(writer.finish())
    }
}

/// `CMSG_LFG_SET_ROLES` selected role mask (`0x036A`, C→S).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLfgSetRoles {
    /// Raw roles byte; all bits are preserved.
    pub roles: u8,
}

impl CmsgLfgSetRoles {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x036A;

    /// Decodes one complete byte.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self {
            roles: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        1
    }

    /// Encodes the complete body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.roles)?;
        Ok(writer.finish())
    }
}

/// `CMSG_LFG_SET_BOOT_VOTE` answer (`0x036C`, C→S).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLfgSetBootVote {
    /// Raw vote byte; noncanonical values are preserved.
    pub vote: u8,
}

impl CmsgLfgSetBootVote {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x036C;

    /// Decodes one complete byte.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        let mut reader = Reader::new(input);
        let message = Self {
            vote: reader.read_u8()?,
        };
        reader.finish()?;
        Ok(message)
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        1
    }

    /// Encodes the complete body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        let mut writer = Writer::with_capacity(1)?;
        writer.write_u8(self.vote)?;
        Ok(writer.finish())
    }
}

/// Empty `CMSG_LFD_PLAYER_LOCK_INFO_REQUEST` request (`0x036E`, C→S).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgLfdPlayerLockInfoRequest;

impl CmsgLfdPlayerLockInfoRequest {
    /// Native world opcode.
    pub const OPCODE: u32 = 0x036E;

    /// Decodes an empty complete body.
    /// # Errors
    /// Returns `LfgError` for truncation, malformed fields, allocation failure, or trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, LfgError> {
        decode_empty(input)?;
        Ok(Self)
    }

    /// Exact body width.
    #[must_use]
    pub const fn encoded_body_len(self) -> usize {
        0
    }

    /// Encodes an empty body.
    /// # Errors
    /// Returns `LfgError` if fields exceed native widths or output preparation fails.
    pub fn encode_body(self) -> Result<Vec<u8>, LfgError> {
        encode_empty()
    }
}
