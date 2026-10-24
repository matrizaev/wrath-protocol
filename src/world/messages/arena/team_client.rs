use super::error::ArenaError;
use super::wire::{add_length, read_string, write_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::WireCString;

/// Client arena-team info-cache query (`0x034B`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgArenaTeamQuery {
    team_id: u32,
}

impl CmsgArenaTeamQuery {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x034B;

    /// Creates a query retaining all team-ID bits.
    pub const fn new(team_id: u32) -> Self {
        Self { team_id }
    }

    /// Raw team-ID word.
    #[must_use]
    pub const fn team_id(self) -> u32 {
        self.team_id
    }

    /// Decodes exactly one little-endian team-ID word.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::new(reader.read_u32_le()?);
        reader.finish()?;
        Ok(value)
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(4)
    }

    /// Encodes the team-ID word.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.team_id)?;
        Ok(writer.finish())
    }
}

/// Client request for one arena-team roster (`0x034D`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgArenaTeamRoster {
    team_id: u32,
}

impl CmsgArenaTeamRoster {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x034D;

    /// Creates a roster request retaining all team-ID bits.
    pub const fn new(team_id: u32) -> Self {
        Self { team_id }
    }

    /// Raw team-ID word.
    #[must_use]
    pub const fn team_id(self) -> u32 {
        self.team_id
    }

    /// Decodes exactly one little-endian team-ID word.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::new(reader.read_u32_le()?);
        reader.finish()?;
        Ok(value)
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(4)
    }

    /// Encodes the team-ID word.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.team_id)?;
        Ok(writer.finish())
    }
}

/// Client invitation of a named player to an arena team (`0x034F`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgArenaTeamInvite {
    team_id: u32,
    player_name: WireCString,
}

impl CmsgArenaTeamInvite {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x034F;

    /// Creates an invite request.
    pub const fn new(team_id: u32, player_name: WireCString) -> Self {
        Self {
            team_id,
            player_name,
        }
    }

    /// Raw team-ID word.
    #[must_use]
    pub const fn team_id(&self) -> u32 {
        self.team_id
    }

    /// Player-name bytes, excluding the wire NUL.
    #[must_use]
    pub const fn player_name(&self) -> &WireCString {
        &self.player_name
    }

    /// Decodes team ID followed by one NUL-terminated name.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let team_id = reader.read_u32_le()?;
        let player_name = read_string(&mut reader, 0)?;
        reader.finish()?;
        Ok(Self::new(team_id, player_name))
    }

    /// Exact body length including the name terminator.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound or checked size calculation fails.
    pub fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        add_length(4, self.player_name.encoded_nul_len()?, "arena invite body")
    }

    /// Encodes team ID and player name.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.team_id)?;
        write_string(&mut writer, &self.player_name)?;
        Ok(writer.finish())
    }
}

/// Client acceptance of a pending arena-team invitation (`0x0351`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgArenaTeamAccept;

impl CmsgArenaTeamAccept {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0351;

    /// Creates the empty invitation-acceptance body.
    pub const fn new() -> Self {
        Self
    }

    /// Accepts only an empty body.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] if input contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let reader = Reader::new(input);
        reader.finish()?;
        Ok(Self)
    }

    /// Exact empty body length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(0)
    }

    /// Encodes an empty body.
    ///
    /// # Errors
    ///
    /// This empty-body encoder cannot fail.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        Ok(Vec::new())
    }
}

/// Client rejection of a pending arena-team invitation (`0x0352`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgArenaTeamDecline;

impl CmsgArenaTeamDecline {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0352;

    /// Creates the empty invitation-decline body.
    pub const fn new() -> Self {
        Self
    }

    /// Accepts only an empty body.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] if input contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let reader = Reader::new(input);
        reader.finish()?;
        Ok(Self)
    }

    /// Exact empty body length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(0)
    }

    /// Encodes an empty body.
    ///
    /// # Errors
    ///
    /// This empty-body encoder cannot fail.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        Ok(Vec::new())
    }
}

/// Client departure from an arena team (`0x0353`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgArenaTeamLeave {
    team_id: u32,
}

impl CmsgArenaTeamLeave {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0353;

    /// Creates a leave request retaining all team-ID bits.
    pub const fn new(team_id: u32) -> Self {
        Self { team_id }
    }

    /// Raw team-ID word.
    #[must_use]
    pub const fn team_id(self) -> u32 {
        self.team_id
    }

    /// Decodes exactly one little-endian team-ID word.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::new(reader.read_u32_le()?);
        reader.finish()?;
        Ok(value)
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(4)
    }

    /// Encodes the team-ID word.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.team_id)?;
        Ok(writer.finish())
    }
}

/// Client removal of a named arena-team member (`0x0354`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgArenaTeamRemove {
    team_id: u32,
    player_name: WireCString,
}

impl CmsgArenaTeamRemove {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0354;

    /// Creates a remove request.
    pub const fn new(team_id: u32, player_name: WireCString) -> Self {
        Self {
            team_id,
            player_name,
        }
    }

    /// Raw team-ID word.
    #[must_use]
    pub const fn team_id(&self) -> u32 {
        self.team_id
    }

    /// Player-name bytes, excluding the wire NUL.
    #[must_use]
    pub const fn player_name(&self) -> &WireCString {
        &self.player_name
    }

    /// Decodes team ID followed by one NUL-terminated name.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let team_id = reader.read_u32_le()?;
        let player_name = read_string(&mut reader, 0)?;
        reader.finish()?;
        Ok(Self::new(team_id, player_name))
    }

    /// Exact body length including the name terminator.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound or checked size calculation fails.
    pub fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        add_length(4, self.player_name.encoded_nul_len()?, "arena remove body")
    }

    /// Encodes team ID and player name.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.team_id)?;
        write_string(&mut writer, &self.player_name)?;
        Ok(writer.finish())
    }
}

/// Client disband request for one arena team (`0x0355`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgArenaTeamDisband {
    team_id: u32,
}

impl CmsgArenaTeamDisband {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0355;

    /// Creates a disband request retaining all team-ID bits.
    pub const fn new(team_id: u32) -> Self {
        Self { team_id }
    }

    /// Raw team-ID word.
    #[must_use]
    pub const fn team_id(self) -> u32 {
        self.team_id
    }

    /// Decodes exactly one little-endian team-ID word.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::new(reader.read_u32_le()?);
        reader.finish()?;
        Ok(value)
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(4)
    }

    /// Encodes the team-ID word.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.team_id)?;
        Ok(writer.finish())
    }
}

/// Client request to change arena-team leader (`0x0356`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgArenaTeamLeader {
    team_id: u32,
    player_name: WireCString,
}

impl CmsgArenaTeamLeader {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0356;

    /// Creates a leader-change request.
    pub const fn new(team_id: u32, player_name: WireCString) -> Self {
        Self {
            team_id,
            player_name,
        }
    }

    /// Raw team-ID word.
    #[must_use]
    pub const fn team_id(&self) -> u32 {
        self.team_id
    }

    /// Player-name bytes, excluding the wire NUL.
    #[must_use]
    pub const fn player_name(&self) -> &WireCString {
        &self.player_name
    }

    /// Decodes team ID followed by one NUL-terminated name.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let team_id = reader.read_u32_le()?;
        let player_name = read_string(&mut reader, 0)?;
        reader.finish()?;
        Ok(Self::new(team_id, player_name))
    }

    /// Exact body length including the name terminator.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound or checked size calculation fails.
    pub fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        add_length(4, self.player_name.encoded_nul_len()?, "arena leader body")
    }

    /// Encodes team ID and player name.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.team_id)?;
        write_string(&mut writer, &self.player_name)?;
        Ok(writer.finish())
    }
}
