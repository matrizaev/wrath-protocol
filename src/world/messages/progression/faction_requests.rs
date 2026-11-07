//! Client faction requests: `CMSG_SET_FACTION_ATWAR` (C→S, `0x0125`),
//! `CMSG_SET_FACTION_INACTIVE` (C→S, `0x0317`), and
//! `CMSG_SET_WATCHED_FACTION` (C→S, `0x0318`).

use super::ProgressionError;
use super::types::{RawToggle, ReputationListIndex, WatchedFaction};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// At-war request (`CMSG_SET_FACTION_ATWAR`, C→S, opcode `0x0125`).
///
/// Body: u32 reputation-list index and raw u8 toggle. `AzerothCore` treats any
/// nonzero byte as true; the byte remains lossless.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetFactionAtwar {
    reputation_list_index: ReputationListIndex,
    at_war: RawToggle,
}

impl CmsgSetFactionAtwar {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0125;

    /// Constructs an at-war request without normalizing its toggle byte.
    pub const fn new(reputation_list_index: ReputationListIndex, at_war: RawToggle) -> Self {
        Self {
            reputation_list_index,
            at_war,
        }
    }

    /// Returns the raw reputation-list index.
    pub const fn reputation_list_index(self) -> ReputationListIndex {
        self.reputation_list_index
    }

    /// Returns the raw toggle byte.
    pub const fn at_war(self) -> RawToggle {
        self.at_war
    }

    /// Decodes exactly one complete five-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ProgressionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ProgressionError> {
        let index = ReputationListIndex::new(reader.read_u32_le()?);
        let at_war = RawToggle::new(reader.read_u8()?);
        Ok(Self::new(index, at_war))
    }

    /// Returns the exact body length, five bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        5
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ProgressionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.reputation_list_index.value())?;
        writer.write_u8(self.at_war.raw())?;
        Ok(writer.finish())
    }
}

/// Inactive-state request (`CMSG_SET_FACTION_INACTIVE`, C→S, opcode `0x0317`).
///
/// Body: u32 reputation-list index and raw u8 toggle. Nonzero is observed as
/// true by the reference receiver; all octet values remain representable.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetFactionInactive {
    reputation_list_index: ReputationListIndex,
    inactive: RawToggle,
}

impl CmsgSetFactionInactive {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0317;

    /// Constructs an inactive-state request without normalizing its octet.
    pub const fn new(reputation_list_index: ReputationListIndex, inactive: RawToggle) -> Self {
        Self {
            reputation_list_index,
            inactive,
        }
    }

    /// Returns the raw reputation-list index.
    pub const fn reputation_list_index(self) -> ReputationListIndex {
        self.reputation_list_index
    }

    /// Returns the raw toggle byte.
    pub const fn inactive(self) -> RawToggle {
        self.inactive
    }

    /// Decodes exactly one complete five-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ProgressionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ProgressionError> {
        let index = ReputationListIndex::new(reader.read_u32_le()?);
        let inactive = RawToggle::new(reader.read_u8()?);
        Ok(Self::new(index, inactive))
    }

    /// Returns the exact body length, five bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        5
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ProgressionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.reputation_list_index.value())?;
        writer.write_u8(self.inactive.raw())?;
        Ok(writer.finish())
    }
}

/// Watched-faction request (`CMSG_SET_WATCHED_FACTION`, C→S, opcode `0x0318`).
///
/// Body: one raw u32 reputation-list word; `u32::MAX` is the no-faction
/// sentinel. Other values are not restricted by application content tables.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgSetWatchedFaction {
    watched_faction: WatchedFaction,
}

impl CmsgSetWatchedFaction {
    /// Client-to-server opcode.
    pub const OPCODE: u32 = 0x0318;

    /// Constructs a watched-faction request, including the raw none sentinel.
    pub const fn new(watched_faction: WatchedFaction) -> Self {
        Self { watched_faction }
    }

    /// Returns the lossless watched-faction word.
    pub const fn watched_faction(self) -> WatchedFaction {
        self.watched_faction
    }

    /// Decodes exactly one complete four-byte body.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, ProgressionError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, ProgressionError> {
        let watched_faction = WatchedFaction::new(reader.read_u32_le()?);
        Ok(Self::new(watched_faction))
    }

    /// Returns the exact body length, four bytes.
    #[must_use]
    pub const fn encoded_body_len(&self) -> usize {
        4
    }

    /// Encodes the complete body without opcode or frame header.
    ///
    /// # Errors
    /// Returns output reservation or write errors; no partial buffer escapes.
    pub fn encode_body(&self) -> Result<Vec<u8>, ProgressionError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len())?;
        writer.write_u32_le(self.watched_faction.raw())?;
        Ok(writer.finish())
    }
}
