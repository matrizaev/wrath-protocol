use std::convert::TryFrom;

use super::wire::{add_length, minimum_count_bytes, reserve_vec};
use super::{GuildError, GuildLogEvent};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server-to-client `MSG_GUILD_EVENT_LOG_QUERY` response body (`0x03FF`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGuildEventLogQuery {
    events: Vec<GuildLogEvent>,
}

impl SmsgGuildEventLogQuery {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x03FF;

    /// Creates a response with at most the u8 count width.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when event count exceeds 255.
    pub fn try_new(events: Vec<GuildLogEvent>) -> Result<Self, GuildError> {
        if events.len() > usize::from(u8::MAX) {
            return Err(GuildError::OutOfRange {
                field: "guild event-log count",
                actual: events.len(),
                maximum: usize::from(u8::MAX),
            });
        }
        Ok(Self { events })
    }

    /// Ordered event-log records.
    #[must_use]
    pub fn events(&self) -> &[GuildLogEvent] {
        &self.events
    }

    /// Decodes a u8 count and selector-dependent records.
    ///
    /// Types 2 and 6 omit the second GUID; types 3 and 4 include rank octet.
    /// Each record has at least 13 bytes. Native UI stores at most 100 entries;
    /// wire count remains u8 and this codec preserves every counted record.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, allocation, selector-shape, or
    /// checked-length errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let count = usize::from(reader.read_u8()?);
        minimum_count_bytes(
            reader,
            count,
            13,
            0,
            "guild event-log minimum record region",
        )?;
        let mut events = Vec::new();
        reserve_vec(&mut events, count)?;
        for _ in 0..count {
            let event = reader.read_u8()?;
            let player = Guid::new(reader.read_u64_le()?);
            let other_player = if matches!(event, 2 | 6) {
                None
            } else {
                Some(Guid::new(reader.read_u64_le()?))
            };
            let new_rank = if matches!(event, 3 | 4) {
                Some(reader.read_u8()?)
            } else {
                None
            };
            let timestamp = reader.read_u32_le()?;
            events.push(GuildLogEvent::try_new(
                event,
                player,
                other_player,
                new_rank,
                timestamp,
            )?);
        }
        Self::try_new(events)
    }

    /// Exact body length, including every selector-dependent event record.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] if count exceeds 255 or
    /// [`GuildError::LengthOverflow`] if body-size arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        let _ = u8::try_from(self.events.len()).map_err(|_| GuildError::OutOfRange {
            field: "guild event-log count",
            actual: self.events.len(),
            maximum: usize::from(u8::MAX),
        })?;
        let mut length = 1_usize;
        for event in &self.events {
            length = add_length(length, 1 + 8 + 4, "guild event-log record")?;
            if event.other_player().is_some() {
                length = add_length(length, 8, "guild event-log second GUID")?;
            }
            if event.new_rank().is_some() {
                length = add_length(length, 1, "guild event-log rank")?;
            }
        }
        Ok(length)
    }

    /// Encodes all counted event records without a frame header.
    ///
    /// # Errors
    /// Returns output allocation or count-bound errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        let count = u8::try_from(self.events.len()).map_err(|_| GuildError::OutOfRange {
            field: "guild event-log count",
            actual: self.events.len(),
            maximum: usize::from(u8::MAX),
        })?;
        writer.write_u8(count)?;
        for event in &self.events {
            writer.write_u8(event.event())?;
            writer.write_u64_le(event.player().value())?;
            if let Some(other_player) = event.other_player() {
                writer.write_u64_le(other_player.value())?;
            }
            if let Some(new_rank) = event.new_rank() {
                writer.write_u8(new_rank)?;
            }
            writer.write_u32_le(event.timestamp())?;
        }
        Ok(writer.finish())
    }
}
