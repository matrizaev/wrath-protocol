use super::error::ArenaError;
use super::types::ArenaMember;
use super::wire::{
    ARENA_EVENT_STRING_MAXIMUM, ARENA_EVENT_STRING_WIRE_CAPACITY, ARENA_PLAYER_NAME_MAXIMUM,
    ARENA_PLAYER_NAME_WIRE_CAPACITY, ARENA_TEAM_NAME_MAXIMUM, ARENA_TEAM_NAME_WIRE_CAPACITY,
    add_length, checked_counted_minimum, checked_string_len, count_u32, read_bounded_string,
    read_guid, reserve_vec, validate_string, write_guid, write_string,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

const ARENA_EVENT_STRING_CAPACITY: usize = 3;

fn arena_event_string_count(count: usize) -> Result<u8, ArenaError> {
    if count > ARENA_EVENT_STRING_CAPACITY {
        return Err(ArenaError::CountOutOfRange {
            field: "arena event string count",
            actual: count,
            maximum: ARENA_EVENT_STRING_CAPACITY,
        });
    }
    u8::try_from(count).map_err(|_| ArenaError::CountOutOfRange {
        field: "arena event string count",
        actual: count,
        maximum: ARENA_EVENT_STRING_CAPACITY,
    })
}

/// Server arena-team command result (`0x0349`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgArenaTeamCommandResult {
    command: u32,
    team: WireCString,
    player: WireCString,
    error: u32,
}

impl SmsgArenaTeamCommandResult {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x0349;

    /// Creates a command result, retaining unknown selector words and strings.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError::StringTooLong`] when team or player names exceed their native capacities.
    pub fn new(
        command: u32,
        team: WireCString,
        player: WireCString,
        error: u32,
    ) -> Result<Self, ArenaError> {
        validate_string(&team, ARENA_TEAM_NAME_MAXIMUM, "command result team")?;
        validate_string(&player, ARENA_PLAYER_NAME_MAXIMUM, "command result player")?;
        Ok(Self {
            command,
            team,
            player,
            error,
        })
    }

    /// Raw command word.
    #[must_use]
    pub const fn command(&self) -> u32 {
        self.command
    }

    /// Team-name bytes excluding NUL.
    #[must_use]
    pub const fn team(&self) -> &WireCString {
        &self.team
    }

    /// Player-name bytes excluding NUL.
    #[must_use]
    pub const fn player(&self) -> &WireCString {
        &self.player
    }

    /// Raw result/error word.
    #[must_use]
    pub const fn error(&self) -> u32 {
        self.error
    }

    /// Decodes command, team `CString`, player `CString`, and error word.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ArenaError> {
        let command = reader.read_u32_le()?;
        let team = read_bounded_string(reader, 5, ARENA_TEAM_NAME_WIRE_CAPACITY)?;
        let player = read_bounded_string(reader, 4, ARENA_PLAYER_NAME_WIRE_CAPACITY)?;
        let error = reader.read_u32_le()?;
        Self::new(command, team, player, error)
    }

    /// Exact body length including both string terminators.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound or checked size calculation fails.
    pub fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        let length = add_length(
            8,
            checked_string_len(&self.team, ARENA_TEAM_NAME_MAXIMUM, "command result team")?,
            "command result team",
        )?;
        add_length(
            length,
            checked_string_len(
                &self.player,
                ARENA_PLAYER_NAME_MAXIMUM,
                "command result player",
            )?,
            "command result player",
        )
    }

    /// Encodes all four fields in native order.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.command)?;
        write_string(&mut writer, &self.team)?;
        write_string(&mut writer, &self.player)?;
        writer.write_u32_le(self.error)?;
        Ok(writer.finish())
    }
}

/// Server arena-team cache record (`0x034C`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgArenaTeamQueryResponse {
    team_id: u32,
    name: WireCString,
    team_type: u32,
    emblem_words: [u32; 5],
}

impl SmsgArenaTeamQueryResponse {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x034C;

    /// Creates a cache record retaining raw type and emblem words.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError::StringTooLong`] when name exceeds 95 content bytes.
    pub fn new(
        team_id: u32,
        name: WireCString,
        team_type: u32,
        emblem_words: [u32; 5],
    ) -> Result<Self, ArenaError> {
        validate_string(&name, ARENA_TEAM_NAME_MAXIMUM, "team query response name")?;
        Ok(Self {
            team_id,
            name,
            team_type,
            emblem_words,
        })
    }

    /// Raw team ID.
    #[must_use]
    pub const fn team_id(&self) -> u32 {
        self.team_id
    }

    /// Team-name bytes excluding NUL.
    #[must_use]
    pub const fn name(&self) -> &WireCString {
        &self.name
    }

    /// Raw 32-bit team type; native receives four bytes.
    #[must_use]
    pub const fn team_type(&self) -> u32 {
        self.team_type
    }

    /// Background, emblem style/color, and border style/color words.
    #[must_use]
    pub const fn emblem_words(&self) -> [u32; 5] {
        self.emblem_words
    }

    /// Decodes team ID, name, type, and five emblem words.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ArenaError> {
        let team_id = reader.read_u32_le()?;
        let name = read_bounded_string(reader, 24, ARENA_TEAM_NAME_WIRE_CAPACITY)?;
        let team_type = reader.read_u32_le()?;
        let mut emblem_words = [0; 5];
        for word in &mut emblem_words {
            *word = reader.read_u32_le()?;
        }
        Self::new(team_id, name, team_type, emblem_words)
    }

    /// Exact body length including team-name terminator.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound or checked size calculation fails.
    pub fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        add_length(
            28,
            checked_string_len(
                &self.name,
                ARENA_TEAM_NAME_MAXIMUM,
                "team query response name",
            )?,
            "team query response",
        )
    }

    /// Encodes fields in native cache-record order.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.team_id)?;
        write_string(&mut writer, &self.name)?;
        writer.write_u32_le(self.team_type)?;
        for word in self.emblem_words {
            writer.write_u32_le(word)?;
        }
        Ok(writer.finish())
    }
}

/// Server invitation notice (`0x0350`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgArenaTeamInvite {
    inviter: WireCString,
    team: WireCString,
}

impl SmsgArenaTeamInvite {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x0350;

    /// Creates an invitation notice.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError::StringTooLong`] when inviter or team name exceeds native capacity.
    pub fn new(inviter: WireCString, team: WireCString) -> Result<Self, ArenaError> {
        validate_string(&inviter, ARENA_PLAYER_NAME_MAXIMUM, "arena invite inviter")?;
        validate_string(&team, ARENA_TEAM_NAME_MAXIMUM, "arena invite team")?;
        Ok(Self { inviter, team })
    }

    /// Inviter-name bytes excluding NUL.
    #[must_use]
    pub const fn inviter(&self) -> &WireCString {
        &self.inviter
    }

    /// Team-name bytes excluding NUL.
    #[must_use]
    pub const fn team(&self) -> &WireCString {
        &self.team
    }

    /// Decodes inviter and team NUL-terminated strings.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ArenaError> {
        let inviter = read_bounded_string(reader, 1, ARENA_PLAYER_NAME_WIRE_CAPACITY)?;
        let team = read_bounded_string(reader, 0, ARENA_TEAM_NAME_WIRE_CAPACITY)?;
        Self::new(inviter, team)
    }

    /// Exact body length including both terminators.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound or checked size calculation fails.
    pub fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        add_length(
            checked_string_len(
                &self.inviter,
                ARENA_PLAYER_NAME_MAXIMUM,
                "arena invite inviter",
            )?,
            checked_string_len(&self.team, ARENA_TEAM_NAME_MAXIMUM, "arena invite team")?,
            "arena invite notice",
        )
    }

    /// Encodes inviter name followed by team name.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_string(&mut writer, &self.inviter)?;
        write_string(&mut writer, &self.team)?;
        Ok(writer.finish())
    }
}

/// Server arena-team roster (`0x034E`).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgArenaTeamRoster {
    team_id: u32,
    has_ratings: u8,
    team_type: u32,
    members: Vec<ArenaMember>,
}

impl SmsgArenaTeamRoster {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x034E;

    /// Creates a roster and validates member rating-tail presence against raw flag.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when supplied values violate this message’s wire invariants.
    pub fn new(
        team_id: u32,
        has_ratings: u8,
        team_type: u32,
        members: Vec<ArenaMember>,
    ) -> Result<Self, ArenaError> {
        for member in &members {
            if (has_ratings != 0) != member.matchmaker_ratings().is_some() {
                return Err(ArenaError::ConditionalField {
                    field: "member matchmaker ratings",
                    selector: u32::from(has_ratings),
                });
            }
        }
        Ok(Self {
            team_id,
            has_ratings,
            team_type,
            members,
        })
    }

    /// Raw team ID.
    #[must_use]
    pub const fn team_id(&self) -> u32 {
        self.team_id
    }

    /// Raw layout selector; any nonzero value includes two float words per member.
    #[must_use]
    pub const fn has_ratings(&self) -> u8 {
        self.has_ratings
    }

    /// Raw 32-bit team type.
    #[must_use]
    pub const fn team_type(&self) -> u32 {
        self.team_type
    }

    /// Members in wire order.
    #[must_use]
    pub fn members(&self) -> &[ArenaMember] {
        &self.members
    }

    /// Decodes native roster header and conditional member records.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ArenaError> {
        let team_id = reader.read_u32_le()?;
        let has_ratings = reader.read_u8()?;
        let member_count_raw = reader.read_u32_le()?;
        let team_type = reader.read_u32_le()?;
        let member_count =
            usize::try_from(member_count_raw).map_err(|_| ArenaError::LengthOverflow {
                field: "arena roster member count",
            })?;
        let member_minimum = if has_ratings == 0 { 36 } else { 44 };
        let minimum = checked_counted_minimum(
            member_count,
            member_minimum,
            "arena roster minimum member bytes",
        )?;
        reader.require_remaining(minimum)?;
        let mut members = Vec::new();
        reserve_vec(&mut members, member_count)?;
        let mut remaining = member_count;
        while remaining > 0 {
            let guid = read_guid(reader)?;
            let online = reader.read_u8()?;
            remaining = remaining.checked_sub(1).ok_or(ArenaError::LengthOverflow {
                field: "arena roster remaining member count",
            })?;
            let later_minimum = checked_counted_minimum(
                remaining,
                member_minimum,
                "arena roster trailing member bytes",
            )?;
            let member_tail = if has_ratings == 0 { 26 } else { 34 };
            let string_suffix = add_length(
                member_tail,
                later_minimum,
                "arena roster member string suffix",
            )?;
            let name = read_bounded_string(reader, string_suffix, ARENA_PLAYER_NAME_WIRE_CAPACITY)?;
            let rank = reader.read_u32_le()?;
            let level = reader.read_u8()?;
            let class = reader.read_u8()?;
            let week_games = reader.read_u32_le()?;
            let week_wins = reader.read_u32_le()?;
            let season_games = reader.read_u32_le()?;
            let season_wins = reader.read_u32_le()?;
            let personal_rating = reader.read_u32_le()?;
            let matchmaker_ratings = if has_ratings == 0 {
                None
            } else {
                Some((reader.read_u32_le()?, reader.read_u32_le()?))
            };
            members.push(ArenaMember::new(
                guid,
                online,
                name,
                rank,
                level,
                class,
                week_games,
                week_wins,
                season_games,
                season_wins,
                personal_rating,
                matchmaker_ratings,
            )?);
        }
        Self::new(team_id, has_ratings, team_type, members)
    }

    /// Exact body length with checked member count and nested string sizes.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound or checked size calculation fails.
    pub fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        count_u32("arena roster member count", self.members.len())?;
        let mut length = 13_usize;
        for member in &self.members {
            let ratings_length = if self.has_ratings == 0 { 0 } else { 8 };
            if (self.has_ratings != 0) != member.matchmaker_ratings().is_some() {
                return Err(ArenaError::ConditionalField {
                    field: "member matchmaker ratings",
                    selector: u32::from(self.has_ratings),
                });
            }
            length = add_length(length, 35, "arena roster member fields")?;
            length = add_length(
                length,
                checked_string_len(
                    member.name(),
                    ARENA_PLAYER_NAME_MAXIMUM,
                    "arena roster name",
                )?,
                "arena roster name",
            )?;
            length = add_length(length, ratings_length, "arena roster rating tail")?;
        }
        Ok(length)
    }

    /// Encodes all member fields and conditional float words in native order.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.team_id)?;
        writer.write_u8(self.has_ratings)?;
        writer.write_u32_le(count_u32("arena roster member count", self.members.len())?)?;
        writer.write_u32_le(self.team_type)?;
        for member in &self.members {
            write_guid(&mut writer, member.guid())?;
            writer.write_u8(member.online())?;
            write_string(&mut writer, member.name())?;
            writer.write_u32_le(member.rank())?;
            writer.write_u8(member.level())?;
            writer.write_u8(member.class())?;
            writer.write_u32_le(member.week_games())?;
            writer.write_u32_le(member.week_wins())?;
            writer.write_u32_le(member.season_games())?;
            writer.write_u32_le(member.season_wins())?;
            writer.write_u32_le(member.personal_rating())?;
            if let Some((before, after)) = member.matchmaker_ratings() {
                writer.write_u32_le(before)?;
                writer.write_u32_le(after)?;
            }
        }
        Ok(writer.finish())
    }
}

/// Server arena-team event (`0x0357`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgArenaTeamEvent {
    event: u8,
    strings: Vec<WireCString>,
    guid: Option<Guid>,
}

impl SmsgArenaTeamEvent {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x0357;

    /// Creates an event; native supports at most three strings and reads a full GUID only for selectors 3 and 4.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError::StringTooLong`] when an event string exceeds 255 content bytes.
    pub fn new(
        event: u8,
        strings: Vec<WireCString>,
        guid: Option<Guid>,
    ) -> Result<Self, ArenaError> {
        let expects_guid = matches!(event, 3 | 4);
        if expects_guid != guid.is_some() {
            return Err(ArenaError::ConditionalField {
                field: "arena event GUID",
                selector: u32::from(event),
            });
        }
        arena_event_string_count(strings.len())?;
        for value in &strings {
            validate_string(value, ARENA_EVENT_STRING_MAXIMUM, "arena event string")?;
        }
        Ok(Self {
            event,
            strings,
            guid,
        })
    }

    /// Raw event selector byte.
    #[must_use]
    pub const fn event(&self) -> u8 {
        self.event
    }

    /// Event strings in wire order.
    #[must_use]
    pub fn strings(&self) -> &[WireCString] {
        &self.strings
    }

    /// Optional complete GUID present for native event selectors 3 and 4.
    #[must_use]
    pub const fn guid(&self) -> Option<Guid> {
        self.guid
    }

    /// Decodes event selector, up to three counted strings, and selector-dependent GUID.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ArenaError> {
        let event = reader.read_u8()?;
        let count = usize::from(reader.read_u8()?);
        arena_event_string_count(count)?;
        let expects_guid = matches!(event, 3 | 4);
        let guid_bytes = if expects_guid { 8 } else { 0 };
        let minimum = add_length(count, guid_bytes, "arena event minimum fields")?;
        reader.require_remaining(minimum)?;
        let mut strings = Vec::new();
        reserve_vec(&mut strings, count)?;
        let mut remaining = count;
        while remaining > 0 {
            remaining = remaining.checked_sub(1).ok_or(ArenaError::LengthOverflow {
                field: "arena event remaining string count",
            })?;
            let suffix = add_length(remaining, guid_bytes, "arena event string suffix")?;
            strings.push(read_bounded_string(
                reader,
                suffix,
                ARENA_EVENT_STRING_WIRE_CAPACITY,
            )?);
        }
        let guid = if expects_guid {
            Some(read_guid(reader)?)
        } else {
            None
        };
        Self::new(event, strings, guid)
    }

    /// Exact body size including counted strings and optional GUID.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound or checked size calculation fails.
    pub fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        arena_event_string_count(self.strings.len())?;
        if matches!(self.event, 3 | 4) != self.guid.is_some() {
            return Err(ArenaError::ConditionalField {
                field: "arena event GUID",
                selector: u32::from(self.event),
            });
        }
        let mut length = 2_usize;
        for value in &self.strings {
            length = add_length(
                length,
                checked_string_len(value, ARENA_EVENT_STRING_MAXIMUM, "arena event string")?,
                "arena event strings",
            )?;
        }
        if self.guid.is_some() {
            length = add_length(length, 8, "arena event GUID")?;
        }
        Ok(length)
    }

    /// Encodes event selector, bounded u8 string count, strings, and optional full GUID.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.event)?;
        let count = arena_event_string_count(self.strings.len())?;
        writer.write_u8(count)?;
        for value in &self.strings {
            write_string(&mut writer, value)?;
        }
        if let Some(guid) = self.guid {
            write_guid(&mut writer, guid)?;
        }
        Ok(writer.finish())
    }
}

/// Server arena-team statistic update (`0x035B`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgArenaTeamStats {
    words: [u32; 7],
}

impl SmsgArenaTeamStats {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x035B;

    /// Creates seven raw statistic words in native order.
    pub const fn new(words: [u32; 7]) -> Self {
        Self { words }
    }

    /// Team ID, rating, weekly games/wins, season games/wins, and rank.
    #[must_use]
    pub const fn words(self) -> [u32; 7] {
        self.words
    }

    /// Decodes exactly seven little-endian words.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ArenaError> {
        let mut words = [0; 7];
        for word in &mut words {
            *word = reader.read_u32_le()?;
        }
        Ok(Self::new(words))
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(28)
    }

    /// Encodes seven little-endian words.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(28)?;
        for word in self.words {
            writer.write_u32_le(word)?;
        }
        Ok(writer.finish())
    }
}

/// Server arena-error notification (`0x0376`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgArenaError {
    error: u32,
    team_type: Option<u8>,
}

impl SmsgArenaError {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x0376;

    /// Creates an error; selector zero alone carries one following type byte.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when supplied values violate this message’s wire invariants.
    pub fn new(error: u32, team_type: Option<u8>) -> Result<Self, ArenaError> {
        if (error == 0) != team_type.is_some() {
            return Err(ArenaError::ConditionalField {
                field: "arena error team type",
                selector: error,
            });
        }
        Ok(Self { error, team_type })
    }

    /// Raw error selector.
    #[must_use]
    pub const fn error(self) -> u32 {
        self.error
    }

    /// Optional raw arena-type byte, present only for selector zero.
    #[must_use]
    pub const fn team_type(self) -> Option<u8> {
        self.team_type
    }

    /// Decodes the native selector-dependent body; unknown nonzero selectors have no tail.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ArenaError> {
        let error = reader.read_u32_le()?;
        let team_type = if error == 0 {
            Some(reader.read_u8()?)
        } else {
            None
        };
        Self::new(error, team_type)
    }

    /// Exact body length for this selector branch.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError::ConditionalField`] if selector zero and the optional team type disagree.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        if (self.error == 0) != self.team_type.is_some() {
            return Err(ArenaError::ConditionalField {
                field: "arena error team type",
                selector: self.error,
            });
        }
        Ok(if self.team_type.is_some() { 5 } else { 4 })
    }

    /// Encodes selector and optional arena-type byte.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.error)?;
        if let Some(team_type) = self.team_type {
            writer.write_u8(team_type)?;
        }
        Ok(writer.finish())
    }
}

/// Server arena-unit destruction notification (`0x04C7`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgArenaUnitDestroyed {
    guid: Guid,
}

impl SmsgArenaUnitDestroyed {
    /// Native server opcode (also catalogued as `SMSG_ARENA_OPPONENT_UPDATE`).
    pub const OPCODE: u16 = 0x04C7;

    /// Creates a notification for one complete GUID.
    pub const fn new(guid: Guid) -> Self {
        Self { guid }
    }

    /// Complete unit GUID.
    pub const fn guid(self) -> Guid {
        self.guid
    }

    /// Decodes one complete GUID.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ArenaError> {
        Ok(Self::new(read_guid(reader)?))
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(8)
    }

    /// Encodes the full GUID in little-endian order.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(8)?;
        write_guid(&mut writer, self.guid)?;
        Ok(writer.finish())
    }
}

/// Server arena-team queued-change failure notification (`0x04C8`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgArenaTeamChangeFailedQueued {
    failed: u32,
}

impl SmsgArenaTeamChangeFailedQueued {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x04C8;

    /// Creates a notification retaining all flag-word bits.
    pub const fn new(failed: u32) -> Self {
        Self { failed }
    }

    /// Raw failure word; native treats any nonzero value as true.
    #[must_use]
    pub const fn failed(self) -> u32 {
        self.failed
    }

    /// Decodes one little-endian word.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(value)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ArenaError> {
        Ok(Self::new(reader.read_u32_le()?))
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(4)
    }

    /// Encodes the raw failure word.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.failed)?;
        Ok(writer.finish())
    }
}
