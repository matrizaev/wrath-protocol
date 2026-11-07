use std::convert::TryFrom;

use super::wire::{
    add_length, minimum_count_bytes, read_string, reserve_vec, string_len, write_string,
};
use super::{GUILD_EVENT_STRING_COUNT_MAX, GuildError, GuildEvent};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Server guild event notification (`0x0092`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGuildEvent {
    event: GuildEvent,
}

impl SmsgGuildEvent {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x0092;

    /// Creates a validated event notification.
    pub const fn new(event: GuildEvent) -> Self {
        Self { event }
    }

    /// Event selector, description strings, and optional full GUID tail.
    #[must_use]
    pub const fn event(&self) -> &GuildEvent {
        &self.event
    }

    /// Decodes selector, u8-counted bounded strings, and native event GUID tail.
    ///
    /// Selectors 3, 4, 12, and 13 append one full GUID after all descriptions.
    /// Native handler holds three 1,024-byte string buffers.
    ///
    /// # Errors
    /// Returns typed truncation, trailing-byte, allocation, selector-shape, or
    /// native-bound errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let event_code = reader.read_u8()?;
        let count = usize::from(reader.read_u8()?);
        if count > GUILD_EVENT_STRING_COUNT_MAX {
            return Err(GuildError::OutOfRange {
                field: "event description count",
                actual: count,
                maximum: GUILD_EVENT_STRING_COUNT_MAX,
            });
        }
        let guid_suffix = if matches!(event_code, 3 | 4 | 12 | 13) {
            8
        } else {
            0
        };
        minimum_count_bytes(
            reader,
            count,
            1,
            guid_suffix,
            "guild event description minimum region",
        )?;
        let mut descriptions = Vec::new();
        reserve_vec(&mut descriptions, count)?;
        for _ in 0..count {
            descriptions.push(read_string(reader, Some(1_023))?);
        }
        let guid = if guid_suffix != 0 {
            Some(Guid::new(reader.read_u64_le()?))
        } else {
            None
        };
        Ok(Self::new(GuildEvent::try_new(
            event_code,
            descriptions,
            guid,
        )?))
    }

    /// Exact variable body length including strings and selector-dependent GUID.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] if the native string count is exceeded or
    /// [`GuildError::LengthOverflow`] if body-size arithmetic overflows.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        let _ = u8::try_from(self.event.descriptions().len()).map_err(|_| {
            GuildError::LengthOverflow {
                field: "guild event description count",
            }
        })?;
        let mut length = 2_usize;
        for description in self.event.descriptions() {
            length = add_length(
                length,
                string_len("event description", description, Some(1_023))?,
                "SMSG_GUILD_EVENT body",
            )?;
        }
        if self.event.guid().is_some() {
            length = add_length(length, 8, "SMSG_GUILD_EVENT GUID")?;
        }
        Ok(length)
    }

    /// Encodes event selector, counted descriptions, and optional GUID.
    ///
    /// # Errors
    /// Returns output allocation or native-bound errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.event.event())?;
        let count = u8::try_from(self.event.descriptions().len()).map_err(|_| {
            GuildError::LengthOverflow {
                field: "guild event description count",
            }
        })?;
        writer.write_u8(count)?;
        for description in self.event.descriptions() {
            write_string(&mut writer, "event description", description, Some(1_023))?;
        }
        if let Some(guid) = self.event.guid() {
            writer.write_u64_le(guid.value())?;
        }
        Ok(writer.finish())
    }
}
