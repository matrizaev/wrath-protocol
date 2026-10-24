use super::error::ArenaError;
use super::wire::{ARENA_PLAYER_NAME_MAXIMUM, validate_string};
use crate::types::{Guid, WireCString};

/// Raw three-field commentator instance key used by client-build 12340.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CommentatorInstanceKey {
    /// First little-endian key word.
    pub first: u32,
    /// Second little-endian key word.
    pub second: u16,
    /// Final key byte.
    pub third: u8,
}

/// One arena-team member as represented in the native roster body.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct ArenaMember {
    guid: Guid,
    online: u8,
    name: WireCString,
    rank: u32,
    level: u8,
    class: u8,
    week_games: u32,
    week_wins: u32,
    season_games: u32,
    season_wins: u32,
    personal_rating: u32,
    matchmaker_ratings: Option<(u32, u32)>,
}

impl ArenaMember {
    /// Creates a member, retaining native raw online and statistic words.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError::StringTooLong`] when name exceeds 47 content bytes.
    #[expect(
        clippy::too_many_arguments,
        reason = "Arena member constructor mirrors reviewed native wire fields"
    )]
    pub fn new(
        guid: Guid,
        online: u8,
        name: WireCString,
        rank: u32,
        level: u8,
        class: u8,
        week_games: u32,
        week_wins: u32,
        season_games: u32,
        season_wins: u32,
        personal_rating: u32,
        matchmaker_ratings: Option<(u32, u32)>,
    ) -> Result<Self, ArenaError> {
        validate_string(&name, ARENA_PLAYER_NAME_MAXIMUM, "arena roster name")?;
        Ok(Self {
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
        })
    }

    /// Member's complete 64-bit GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Raw online byte; native treats every nonzero value as true.
    #[must_use]
    pub const fn online(&self) -> u8 {
        self.online
    }

    /// Member name bytes, excluding wire NUL.
    #[must_use]
    pub const fn name(&self) -> &WireCString {
        &self.name
    }

    /// Raw rank word.
    #[must_use]
    pub const fn rank(&self) -> u32 {
        self.rank
    }

    /// Raw level byte.
    #[must_use]
    pub const fn level(&self) -> u8 {
        self.level
    }

    /// Raw class byte.
    #[must_use]
    pub const fn class(&self) -> u8 {
        self.class
    }

    /// Games played this week.
    #[must_use]
    pub const fn week_games(&self) -> u32 {
        self.week_games
    }

    /// Wins this week.
    #[must_use]
    pub const fn week_wins(&self) -> u32 {
        self.week_wins
    }

    /// Games played this season.
    #[must_use]
    pub const fn season_games(&self) -> u32 {
        self.season_games
    }

    /// Wins this season.
    #[must_use]
    pub const fn season_wins(&self) -> u32 {
        self.season_wins
    }

    /// Raw personal-rating word.
    #[must_use]
    pub const fn personal_rating(&self) -> u32 {
        self.personal_rating
    }

    /// Optional raw before/after matchmaker-rating words.
    #[must_use]
    pub const fn matchmaker_ratings(&self) -> Option<(u32, u32)> {
        self.matchmaker_ratings
    }
}

/// One commentator arena instance in map-info response.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct CommentatorInstance {
    /// Map identifier.
    pub map_id: u32,
    /// Opaque instance key.
    pub key: CommentatorInstanceKey,
    /// Complete instance GUID.
    pub guid: Guid,
    /// Raw trailing word.
    pub unknown: u32,
}

/// One commentator map record and its nested instances.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
#[must_use]
pub struct CommentatorMap {
    /// Three raw map words preceding instance count.
    pub unknown: [u32; 3],
    /// Nested instance records in wire order; wire count derives during encoding.
    pub instances: Vec<CommentatorInstance>,
}

/// One player record in commentator player-info response.
#[derive(Clone, Debug, Eq, PartialEq)]
#[must_use]
pub struct CommentatorPlayer {
    guid: Guid,
    name: WireCString,
    prefix_bytes: [u8; 3],
    initial_words: [u32; 5],
    key: CommentatorInstanceKey,
    trailing_words: [u32; 5],
    trailing_byte: u8,
}

impl CommentatorPlayer {
    /// Creates a player record while retaining native opaque fields verbatim.
    ///
    /// # Errors
    ///
    /// Returns [`ArenaError::StringTooLong`] when name exceeds 47 content bytes.
    pub fn new(
        guid: Guid,
        name: WireCString,
        prefix_bytes: [u8; 3],
        initial_words: [u32; 5],
        key: CommentatorInstanceKey,
        trailing_words: [u32; 5],
        trailing_byte: u8,
    ) -> Result<Self, ArenaError> {
        validate_string(&name, ARENA_PLAYER_NAME_MAXIMUM, "commentator player name")?;
        Ok(Self {
            guid,
            name,
            prefix_bytes,
            initial_words,
            key,
            trailing_words,
            trailing_byte,
        })
    }

    /// Player GUID.
    pub const fn guid(&self) -> Guid {
        self.guid
    }

    /// Player name bytes, excluding wire NUL.
    #[must_use]
    pub const fn name(&self) -> &WireCString {
        &self.name
    }

    /// Three raw bytes immediately following name.
    #[must_use]
    pub const fn prefix_bytes(&self) -> [u8; 3] {
        self.prefix_bytes
    }

    /// Five raw words preceding instance key.
    #[must_use]
    pub const fn initial_words(&self) -> [u32; 5] {
        self.initial_words
    }

    /// Opaque instance key.
    pub const fn key(&self) -> CommentatorInstanceKey {
        self.key
    }

    /// Five raw words following instance key.
    #[must_use]
    pub const fn trailing_words(&self) -> [u32; 5] {
        self.trailing_words
    }

    /// Final raw player byte.
    #[must_use]
    pub const fn trailing_byte(&self) -> u8 {
        self.trailing_byte
    }
}

/// One pair in a commentator skirmish queue response.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct SkirmishQueueEntry {
    /// First full GUID.
    pub first: Guid,
    /// Second full GUID.
    pub second: Guid,
    /// Raw queue-entry flag byte.
    pub flag: u8,
}
