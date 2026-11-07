use super::error::ArenaError;
use super::types::{
    CommentatorInstance, CommentatorInstanceKey, CommentatorMap, CommentatorPlayer,
    SkirmishQueueEntry,
};
use super::wire::{
    ARENA_PLAYER_NAME_MAXIMUM, ARENA_PLAYER_NAME_WIRE_CAPACITY, add_length,
    checked_counted_minimum, checked_string_len, count_u32, read_bounded_string, read_guid,
    read_instance_key, read_string, reserve_vec, write_guid, write_instance_key, write_string,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::{Guid, WireCString};

/// Client commentator enable/mode command (`0x03B5`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCommentatorEnable {
    mode: u32,
}

impl CmsgCommentatorEnable {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x03B5;

    /// Creates a mode command retaining its raw word.
    pub const fn new(mode: u32) -> Self {
        Self { mode }
    }

    /// Raw mode word.
    #[must_use]
    pub const fn mode(self) -> u32 {
        self.mode
    }

    /// Decodes one mode word.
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

    /// Encodes the mode word.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.mode)?;
        Ok(writer.finish())
    }
}

/// Server commentator state-change notification (`0x03B6`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCommentatorStateChanged {
    guid: Guid,
    enabled: u8,
}

impl SmsgCommentatorStateChanged {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x03B6;

    /// Creates a state change retaining the raw enable byte.
    pub const fn new(guid: Guid, enabled: u8) -> Self {
        Self { guid, enabled }
    }

    /// Complete player GUID.
    pub const fn guid(self) -> Guid {
        self.guid
    }

    /// Raw enabled byte; native treats every nonzero value as true.
    #[must_use]
    pub const fn enabled(self) -> u8 {
        self.enabled
    }

    /// Decodes full GUID followed by one byte.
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
        Ok(Self::new(read_guid(reader)?, reader.read_u8()?))
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(9)
    }

    /// Encodes full GUID followed by raw state byte.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(9)?;
        write_guid(&mut writer, self.guid)?;
        writer.write_u8(self.enabled)?;
        Ok(writer.finish())
    }
}

/// Client commentator map-info request (`0x03B7`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCommentatorGetMapInfo {
    map_name: WireCString,
}

impl CmsgCommentatorGetMapInfo {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x03B7;

    /// Creates a map-info request.
    pub const fn new(map_name: WireCString) -> Self {
        Self { map_name }
    }

    /// Requested map-name bytes excluding NUL.
    #[must_use]
    pub const fn map_name(&self) -> &WireCString {
        &self.map_name
    }

    /// Decodes one NUL-terminated map name.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::new(read_string(&mut reader, 0)?);
        reader.finish()?;
        Ok(value)
    }

    /// Exact body length including map-name terminator.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound or checked size calculation fails.
    pub fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        self.map_name
            .encoded_nul_len()
            .map_err(ArenaError::Primitive)
    }

    /// Encodes the requested map name.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_string(&mut writer, &self.map_name)?;
        Ok(writer.finish())
    }
}

/// Server commentator map and nested instance list (`0x03B8`).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgCommentatorMapInfo {
    current_instance: Guid,
    maps: Vec<CommentatorMap>,
}

impl SmsgCommentatorMapInfo {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x03B8;

    /// Creates a map list with its raw current-instance GUID.
    pub const fn new(current_instance: Guid, maps: Vec<CommentatorMap>) -> Self {
        Self {
            current_instance,
            maps,
        }
    }

    /// Current instance GUID carried before map records.
    pub const fn current_instance(&self) -> Guid {
        self.current_instance
    }

    /// Map records in wire order.
    #[must_use]
    pub fn maps(&self) -> &[CommentatorMap] {
        &self.maps
    }

    /// Decodes outer maps and each map's counted instance list.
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
        let map_count_raw = reader.read_u32_le()?;
        let current_instance = read_guid(reader)?;
        let map_count = usize::try_from(map_count_raw).map_err(|_| ArenaError::LengthOverflow {
            field: "commentator map count",
        })?;
        let minimum = checked_counted_minimum(map_count, 16, "commentator minimum map records")?;
        reader.require_remaining(minimum)?;
        let mut maps = Vec::new();
        reserve_vec(&mut maps, map_count)?;
        let mut remaining_maps = map_count;
        while remaining_maps > 0 {
            let mut unknown = [0; 3];
            for word in &mut unknown {
                *word = reader.read_u32_le()?;
            }
            let instance_count_raw = reader.read_u32_le()?;
            remaining_maps = remaining_maps
                .checked_sub(1)
                .ok_or(ArenaError::LengthOverflow {
                    field: "commentator remaining map count",
                })?;
            let instance_count =
                usize::try_from(instance_count_raw).map_err(|_| ArenaError::LengthOverflow {
                    field: "commentator instance count",
                })?;
            let instance_bytes = checked_counted_minimum(
                instance_count,
                23,
                "commentator minimum instance records",
            )?;
            let later_maps =
                checked_counted_minimum(remaining_maps, 16, "commentator trailing map records")?;
            let required = add_length(
                instance_bytes,
                later_maps,
                "commentator nested map boundary",
            )?;
            reader.require_remaining(required)?;
            let mut instances = Vec::new();
            reserve_vec(&mut instances, instance_count)?;
            for _ in 0..instance_count {
                instances.push(read_instance(reader)?);
            }
            maps.push(CommentatorMap { unknown, instances });
        }
        Ok(Self::new(current_instance, maps))
    }

    /// Exact body length including all nested count words.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound or checked size calculation fails.
    pub fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        count_u32("commentator map count", self.maps.len())?;
        let mut length = 12_usize;
        for map in &self.maps {
            count_u32("commentator instance count", map.instances.len())?;
            length = add_length(length, 16, "commentator map record")?;
            for _ in &map.instances {
                length = add_length(length, 23, "commentator instance record")?;
            }
        }
        Ok(length)
    }

    /// Encodes map count, current GUID, and nested map/instance records.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(count_u32("commentator map count", self.maps.len())?)?;
        write_guid(&mut writer, self.current_instance)?;
        for map in &self.maps {
            for word in map.unknown {
                writer.write_u32_le(word)?;
            }
            writer.write_u32_le(count_u32(
                "commentator instance count",
                map.instances.len(),
            )?)?;
            for instance in &map.instances {
                write_instance(&mut writer, *instance)?;
            }
        }
        Ok(writer.finish())
    }
}

/// Client commentator player-info request (`0x03B9`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCommentatorGetPlayerInfo {
    map_id: u32,
    key: CommentatorInstanceKey,
}

impl CmsgCommentatorGetPlayerInfo {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x03B9;

    /// Creates a player-info query.
    pub const fn new(map_id: u32, key: CommentatorInstanceKey) -> Self {
        Self { map_id, key }
    }

    /// Raw map ID.
    #[must_use]
    pub const fn map_id(self) -> u32 {
        self.map_id
    }

    /// Opaque instance key.
    pub const fn key(self) -> CommentatorInstanceKey {
        self.key
    }

    /// Decodes map ID followed by the seven-byte key.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::new(reader.read_u32_le()?, read_instance_key(&mut reader)?);
        reader.finish()?;
        Ok(value)
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(11)
    }

    /// Encodes map ID and instance key.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(11)?;
        writer.write_u32_le(self.map_id)?;
        write_instance_key(&mut writer, self.key)?;
        Ok(writer.finish())
    }
}

/// Server commentator player-info list (`0x03BB`).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgCommentatorPlayerInfo {
    map_id: u32,
    key: CommentatorInstanceKey,
    instance_guid: Guid,
    count: i32,
    players: Vec<CommentatorPlayer>,
}

impl SmsgCommentatorPlayerInfo {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x03BB;

    /// Creates a response preserving signed count semantics: nonpositive counts have no entries.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when supplied values violate this message’s wire invariants.
    pub fn new(
        map_id: u32,
        key: CommentatorInstanceKey,
        instance_guid: Guid,
        count: i32,
        players: Vec<CommentatorPlayer>,
    ) -> Result<Self, ArenaError> {
        let expected = if count > 0 {
            usize::try_from(count).map_err(|_| ArenaError::LengthOverflow {
                field: "commentator player count",
            })?
        } else {
            0
        };
        if players.len() != expected {
            return Err(ArenaError::CountMismatch {
                field: "commentator player count",
                count,
                actual: players.len(),
            });
        }
        Ok(Self {
            map_id,
            key,
            instance_guid,
            count,
            players,
        })
    }

    /// Raw map ID.
    #[must_use]
    pub const fn map_id(&self) -> u32 {
        self.map_id
    }

    /// Opaque instance key.
    pub const fn key(&self) -> CommentatorInstanceKey {
        self.key
    }

    /// Instance GUID.
    pub const fn instance_guid(&self) -> Guid {
        self.instance_guid
    }

    /// Signed count word; nonpositive values make native read zero records.
    #[must_use]
    pub const fn count(&self) -> i32 {
        self.count
    }

    /// Player records present after a positive count.
    #[must_use]
    pub fn players(&self) -> &[CommentatorPlayer] {
        &self.players
    }

    /// Decodes a signed count and variable-size player records.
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
        let map_id = reader.read_u32_le()?;
        let key = read_instance_key(reader)?;
        let instance_guid = read_guid(reader)?;
        let count = reader.read_i32_le()?;
        let player_count = if count > 0 {
            usize::try_from(count).map_err(|_| ArenaError::LengthOverflow {
                field: "commentator player count",
            })?
        } else {
            0
        };
        let minimum =
            checked_counted_minimum(player_count, 60, "commentator minimum player records")?;
        reader.require_remaining(minimum)?;
        let mut players = Vec::new();
        reserve_vec(&mut players, player_count)?;
        let mut remaining = player_count;
        while remaining > 0 {
            let guid = read_guid(reader)?;
            remaining = remaining.checked_sub(1).ok_or(ArenaError::LengthOverflow {
                field: "commentator remaining player count",
            })?;
            let later_minimum =
                checked_counted_minimum(remaining, 60, "commentator trailing player records")?;
            let name_suffix = add_length(51, later_minimum, "commentator player name suffix")?;
            let name = read_bounded_string(reader, name_suffix, ARENA_PLAYER_NAME_WIRE_CAPACITY)?;
            let mut prefix_bytes = [0; 3];
            for byte in &mut prefix_bytes {
                *byte = reader.read_u8()?;
            }
            let mut initial_words = [0; 5];
            for word in &mut initial_words {
                *word = reader.read_u32_le()?;
            }
            let player_key = read_instance_key(reader)?;
            let mut trailing_words = [0; 5];
            for word in &mut trailing_words {
                *word = reader.read_u32_le()?;
            }
            let trailing_byte = reader.read_u8()?;
            players.push(CommentatorPlayer::new(
                guid,
                name,
                prefix_bytes,
                initial_words,
                player_key,
                trailing_words,
                trailing_byte,
            )?);
        }
        Self::new(map_id, key, instance_guid, count, players)
    }

    /// Exact size; nonpositive signed counts carry no records.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound or checked size calculation fails.
    pub fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        let expected = if self.count > 0 {
            usize::try_from(self.count).map_err(|_| ArenaError::LengthOverflow {
                field: "commentator player count",
            })?
        } else {
            0
        };
        if self.players.len() != expected {
            return Err(ArenaError::CountMismatch {
                field: "commentator player count",
                count: self.count,
                actual: self.players.len(),
            });
        }
        let mut length = 23_usize;
        for player in &self.players {
            length = add_length(length, 59, "commentator player fields")?;
            length = add_length(
                length,
                checked_string_len(
                    player.name(),
                    ARENA_PLAYER_NAME_MAXIMUM,
                    "commentator player name",
                )?,
                "commentator player name",
            )?;
        }
        Ok(length)
    }

    /// Encodes the signed count unchanged and its positive-count record sequence.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.map_id)?;
        write_instance_key(&mut writer, self.key)?;
        write_guid(&mut writer, self.instance_guid)?;
        writer.write_i32_le(self.count)?;
        for player in &self.players {
            write_guid(&mut writer, player.guid())?;
            write_string(&mut writer, player.name())?;
            for byte in player.prefix_bytes() {
                writer.write_u8(byte)?;
            }
            for word in player.initial_words() {
                writer.write_u32_le(word)?;
            }
            write_instance_key(&mut writer, player.key())?;
            for word in player.trailing_words() {
                writer.write_u32_le(word)?;
            }
            writer.write_u8(player.trailing_byte())?;
        }
        Ok(writer.finish())
    }
}

/// Client request to enter a commentator instance (`0x03BC`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCommentatorEnterInstance {
    map_id: u32,
    key: CommentatorInstanceKey,
    instance_guid: Guid,
}

impl CmsgCommentatorEnterInstance {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x03BC;

    /// Creates an enter request.
    pub const fn new(map_id: u32, key: CommentatorInstanceKey, instance_guid: Guid) -> Self {
        Self {
            map_id,
            key,
            instance_guid,
        }
    }

    /// Raw map ID.
    #[must_use]
    pub const fn map_id(self) -> u32 {
        self.map_id
    }

    /// Opaque instance key.
    pub const fn key(self) -> CommentatorInstanceKey {
        self.key
    }

    /// Complete instance GUID.
    pub const fn instance_guid(self) -> Guid {
        self.instance_guid
    }

    /// Decodes map ID, instance key, and complete GUID.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let value = Self::new(
            reader.read_u32_le()?,
            read_instance_key(&mut reader)?,
            read_guid(&mut reader)?,
        );
        reader.finish()?;
        Ok(value)
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(19)
    }

    /// Encodes map ID, key, and GUID.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(19)?;
        writer.write_u32_le(self.map_id)?;
        write_instance_key(&mut writer, self.key)?;
        write_guid(&mut writer, self.instance_guid)?;
        Ok(writer.finish())
    }
}

/// Empty client commentator-exit request (`0x03BD`).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCommentatorExitInstance;

impl CmsgCommentatorExitInstance {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x03BD;

    /// Creates the empty request.
    pub const fn new() -> Self {
        Self
    }

    /// Accepts only an empty body.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] if input contains trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        Reader::new(input).finish()?;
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

/// Client commentator instance command (`0x03BE`), always three GUIDs, command, and five words.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCommentatorInstanceCommand {
    instance_guid: Guid,
    player_guid: Guid,
    battlemaster_guid: Guid,
    command: u32,
    arguments: [u32; 5],
}

impl CmsgCommentatorInstanceCommand {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x03BE;

    /// Creates a fixed-layout instance command without selector interpretation.
    pub const fn new(
        instance_guid: Guid,
        player_guid: Guid,
        battlemaster_guid: Guid,
        command: u32,
        arguments: [u32; 5],
    ) -> Self {
        Self {
            instance_guid,
            player_guid,
            battlemaster_guid,
            command,
            arguments,
        }
    }

    /// Command selector, retained raw.
    #[must_use]
    pub const fn command(self) -> u32 {
        self.command
    }

    /// Five raw command arguments in native order.
    #[must_use]
    pub const fn arguments(self) -> [u32; 5] {
        self.arguments
    }

    /// Decodes the fixed 48-byte command body.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let instance_guid = read_guid(&mut reader)?;
        let player_guid = read_guid(&mut reader)?;
        let battlemaster_guid = read_guid(&mut reader)?;
        let command = reader.read_u32_le()?;
        let mut arguments = [0; 5];
        for value in &mut arguments {
            *value = reader.read_u32_le()?;
        }
        reader.finish()?;
        Ok(Self::new(
            instance_guid,
            player_guid,
            battlemaster_guid,
            command,
            arguments,
        ))
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(48)
    }

    /// Encodes three GUIDs, command selector, and five words.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(48)?;
        write_guid(&mut writer, self.instance_guid)?;
        write_guid(&mut writer, self.player_guid)?;
        write_guid(&mut writer, self.battlemaster_guid)?;
        writer.write_u32_le(self.command)?;
        for value in self.arguments {
            writer.write_u32_le(value)?;
        }
        Ok(writer.finish())
    }
}

/// Client commentator skirmish-queue command (`0x051B`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgCommentatorSkirmishQueueCommand {
    command: u32,
    mode: u32,
    first: Guid,
    second: Guid,
    team: u32,
}

impl CmsgCommentatorSkirmishQueueCommand {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x051B;

    /// Creates a fixed-layout queue command retaining all raw selectors.
    pub const fn new(command: u32, mode: u32, first: Guid, second: Guid, team: u32) -> Self {
        Self {
            command,
            mode,
            first,
            second,
            team,
        }
    }

    /// Command selector.
    #[must_use]
    pub const fn command(self) -> u32 {
        self.command
    }

    /// Queue mode word.
    #[must_use]
    pub const fn mode(self) -> u32 {
        self.mode
    }

    /// Team word.
    #[must_use]
    pub const fn team(self) -> u32 {
        self.team
    }

    /// Decodes the fixed 28-byte command body.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when input is truncated, malformed, or has trailing bytes.
    pub fn decode_body(input: &[u8]) -> Result<Self, ArenaError> {
        let mut reader = Reader::new(input);
        let command = reader.read_u32_le()?;
        let mode = reader.read_u32_le()?;
        let first = read_guid(&mut reader)?;
        let second = read_guid(&mut reader)?;
        let team = reader.read_u32_le()?;
        reader.finish()?;
        Ok(Self::new(command, mode, first, second, team))
    }

    /// Exact fixed body length.
    ///
    /// # Errors
    ///
    /// This fixed-length message has no encoded-length failure.
    pub const fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        Ok(28)
    }

    /// Encodes command, mode, two full GUIDs, and team word.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(28)?;
        writer.write_u32_le(self.command)?;
        writer.write_u32_le(self.mode)?;
        write_guid(&mut writer, self.first)?;
        write_guid(&mut writer, self.second)?;
        writer.write_u32_le(self.team)?;
        Ok(writer.finish())
    }
}

/// Server commentator skirmish queue snapshot (`0x051C`).
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct SmsgCommentatorSkirmishQueueResult1 {
    mode: u32,
    entries: Vec<SkirmishQueueEntry>,
}

impl SmsgCommentatorSkirmishQueueResult1 {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x051C;

    /// Creates a queue snapshot.
    pub const fn new(mode: u32, entries: Vec<SkirmishQueueEntry>) -> Self {
        Self { mode, entries }
    }

    /// Raw queue mode word.
    #[must_use]
    pub const fn mode(&self) -> u32 {
        self.mode
    }

    /// Player pairs in wire order.
    #[must_use]
    pub fn entries(&self) -> &[SkirmishQueueEntry] {
        &self.entries
    }

    /// Decodes a u32 count and 17-byte minimum queue entries.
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
        let mode = reader.read_u32_le()?;
        let count_raw = reader.read_u32_le()?;
        let count = usize::try_from(count_raw).map_err(|_| ArenaError::LengthOverflow {
            field: "commentator queue entry count",
        })?;
        let minimum = checked_counted_minimum(count, 17, "commentator minimum queue entries")?;
        reader.require_remaining(minimum)?;
        let mut entries = Vec::new();
        reserve_vec(&mut entries, count)?;
        for _ in 0..count {
            entries.push(SkirmishQueueEntry {
                first: read_guid(reader)?,
                second: read_guid(reader)?,
                flag: reader.read_u8()?,
            });
        }
        Ok(Self::new(mode, entries))
    }

    /// Exact body length with checked count conversion.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound or checked size calculation fails.
    pub fn encoded_body_len(&self) -> Result<usize, ArenaError> {
        count_u32("commentator queue entry count", self.entries.len())?;
        let entries = checked_counted_minimum(self.entries.len(), 17, "commentator queue entries")?;
        add_length(8, entries, "commentator queue response")
    }

    /// Encodes mode, derived count, and raw queue-entry fields.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.mode)?;
        writer.write_u32_le(count_u32(
            "commentator queue entry count",
            self.entries.len(),
        )?)?;
        for entry in &self.entries {
            write_guid(&mut writer, entry.first)?;
            write_guid(&mut writer, entry.second)?;
            writer.write_u8(entry.flag)?;
        }
        Ok(writer.finish())
    }
}

/// Server commentator skirmish mode response (`0x051D`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgCommentatorSkirmishQueueResult2 {
    mode: u32,
}

impl SmsgCommentatorSkirmishQueueResult2 {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x051D;

    /// Creates a mode response retaining all bits.
    pub const fn new(mode: u32) -> Self {
        Self { mode }
    }

    /// Raw mode word.
    #[must_use]
    pub const fn mode(self) -> u32 {
        self.mode
    }

    /// Decodes one mode word.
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

    /// Encodes the mode word.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError`] when a wire bound, checked size, or output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, ArenaError> {
        let mut writer = Writer::with_capacity(4)?;
        writer.write_u32_le(self.mode)?;
        Ok(writer.finish())
    }
}

fn read_instance(reader: &mut Reader<'_>) -> Result<CommentatorInstance, ArenaError> {
    Ok(CommentatorInstance {
        map_id: reader.read_u32_le()?,
        key: read_instance_key(reader)?,
        guid: read_guid(reader)?,
        unknown: reader.read_u32_le()?,
    })
}

fn write_instance(writer: &mut Writer, instance: CommentatorInstance) -> Result<(), ArenaError> {
    writer.write_u32_le(instance.map_id)?;
    write_instance_key(writer, instance.key)?;
    write_guid(writer, instance.guid)?;
    writer.write_u32_le(instance.unknown)?;
    Ok(())
}
