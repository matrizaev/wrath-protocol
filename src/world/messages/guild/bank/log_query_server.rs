//! Wire message: `MSG_GUILD_BANK_LOG_QUERY`, S→C, opcode `0x03EE`.

use super::super::GuildError;
use super::super::wire::{
    add_length, count_u8, minimum_count_bytes, read_guid, reserve_vec, write_guid,
};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Event-specific values in one guild-bank log entry.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum GuildBankLogEntryData {
    /// Money log tail: one u32 amount.
    Money {
        /// Raw copper amount.
        amount: u32,
    },
    /// Item log tail: item ID/count, optionally followed by other tab.
    Item {
        /// Raw item identifier.
        item_id: u32,
        /// Raw item count.
        count: u32,
        /// Destination/source tab on event types 3 and 7 only.
        other_tab: Option<u8>,
    },
}

/// One conditional event record in a guild-bank log response.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildBankLogEntry {
    event_type: u8,
    player: Guid,
    data: GuildBankLogEntryData,
    age: u32,
}

impl GuildBankLogEntry {
    /// Constructs an entry while validating native type-dependent fields.
    ///
    /// Native money types are 4, 5, 6, 8, and 9. Every other raw type uses the
    /// item form; types 3 and 7 additionally carry `other_tab`.
    ///
    /// # Errors
    /// Returns [`GuildError::ConditionalField`] when data variant or optional
    /// other-tab presence disagrees with the event type.
    pub fn try_new(
        event_type: u8,
        player: Guid,
        data: GuildBankLogEntryData,
        age: u32,
    ) -> Result<Self, GuildError> {
        let money_event = is_money_event(event_type);
        let move_event = matches!(event_type, 3 | 7);
        let valid_data = match data {
            GuildBankLogEntryData::Money { .. } => money_event,
            GuildBankLogEntryData::Item { other_tab, .. } => {
                !money_event && other_tab.is_some() == move_event
            }
        };
        if !valid_data {
            return Err(GuildError::ConditionalField {
                field: "guild-bank log event data",
                selector: event_type,
            });
        }
        Ok(Self {
            event_type,
            player,
            data,
            age,
        })
    }

    /// Raw event type, including unrecognized values.
    #[must_use]
    pub const fn event_type(&self) -> u8 {
        self.event_type
    }

    /// Player GUID.
    pub const fn player(&self) -> Guid {
        self.player
    }

    /// Event-specific data.
    pub const fn data(&self) -> GuildBankLogEntryData {
        self.data
    }

    /// Raw age in seconds.
    #[must_use]
    pub const fn age(&self) -> u32 {
        self.age
    }
}

/// Server `0x03EE`: tab log entries with native conditional record tails.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGuildBankLogQuery {
    tab: u8,
    entries: Vec<GuildBankLogEntry>,
}

impl SmsgGuildBankLogQuery {
    /// World opcode.
    pub const OPCODE: u16 = 0x03EE;

    /// Constructs a response after checking native u8 entry count.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] when entry count exceeds u8 width.
    pub fn try_new(tab: u8, entries: Vec<GuildBankLogEntry>) -> Result<Self, GuildError> {
        count_u8("guild-bank log entry count", entries.len())?;
        Ok(Self { tab, entries })
    }

    /// Raw tab index.
    #[must_use]
    pub const fn tab(&self) -> u8 {
        self.tab
    }

    /// Ordered log entries.
    #[must_use]
    pub fn entries(&self) -> &[GuildBankLogEntry] {
        &self.entries
    }

    /// Returns checked body length.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for an unrepresentable count or
    /// [`GuildError::LengthOverflow`] for checked size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        count_u8("guild-bank log entry count", self.entries.len())?;
        let mut length = 2_usize;
        for entry in &self.entries {
            length = add_length(length, 13, "guild-bank log entry header and age")?;
            let data_length = match entry.data {
                GuildBankLogEntryData::Money { .. } => 4,
                GuildBankLogEntryData::Item { other_tab, .. } => {
                    let base = 8;
                    if other_tab.is_some() { 9 } else { base }
                }
            };
            length = add_length(length, data_length, "guild-bank log entry data")?;
        }
        Ok(length)
    }

    /// Encodes tab, count, and all native event-specific tails.
    ///
    /// Size arithmetic and count validation finish before output allocation.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`], [`GuildError::LengthOverflow`], or
    /// [`GuildError::Write`].
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u8(self.tab)?;
        writer.write_u8(count_u8("guild-bank log entry count", self.entries.len())?)?;
        for entry in &self.entries {
            writer.write_u8(entry.event_type)?;
            write_guid(&mut writer, entry.player)?;
            match entry.data {
                GuildBankLogEntryData::Money { amount } => writer.write_u32_le(amount)?,
                GuildBankLogEntryData::Item {
                    item_id,
                    count,
                    other_tab,
                } => {
                    writer.write_u32_le(item_id)?;
                    writer.write_u32_le(count)?;
                    if let Some(other_tab) = other_tab {
                        writer.write_u8(other_tab)?;
                    }
                }
            }
            writer.write_u32_le(entry.age)?;
        }
        Ok(writer.finish())
    }

    /// Decodes a complete log response, retaining unknown event types.
    ///
    /// Count feasibility is checked before vector reservation; each record is
    /// parsed using native event-type branches.
    ///
    /// # Errors
    /// Returns [`GuildError::Read`] for truncation/trailing bytes,
    /// [`GuildError::Allocation`] for vector allocation failure, or typed
    /// count/length errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let tab = reader.read_u8()?;
        let entry_count = usize::from(reader.read_u8()?);
        minimum_count_bytes(reader, entry_count, 17, 0, "guild-bank log entry count")?;
        let mut entries = Vec::new();
        reserve_vec(&mut entries, entry_count)?;
        for _ in 0..entry_count {
            let event_type = reader.read_u8()?;
            let player = read_guid(reader)?;
            let data = if is_money_event(event_type) {
                GuildBankLogEntryData::Money {
                    amount: reader.read_u32_le()?,
                }
            } else {
                let item_id = reader.read_u32_le()?;
                let count = reader.read_u32_le()?;
                let other_tab = if matches!(event_type, 3 | 7) {
                    Some(reader.read_u8()?)
                } else {
                    None
                };
                GuildBankLogEntryData::Item {
                    item_id,
                    count,
                    other_tab,
                }
            };
            let age = reader.read_u32_le()?;
            entries.push(GuildBankLogEntry::try_new(event_type, player, data, age)?);
        }
        Self::try_new(tab, entries)
    }
}

fn is_money_event(event_type: u8) -> bool {
    matches!(event_type, 4 | 5 | 6 | 8 | 9)
}
