//! Fixed-width quest records shared by reviewed quest payloads.

use super::QuestError;
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// One fixed reward pair: item identifier and item count as u32 words.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct QuestItemReward {
    /// Raw item identifier.
    pub item_id: u32,
    /// Raw item count.
    pub item_count: u32,
}

impl QuestItemReward {
    /// Exact wire width in bytes.
    pub const ENCODED_LEN: usize = 8;

    pub(super) fn decode(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        Ok(Self {
            item_id: reader.read_u32_le()?,
            item_count: reader.read_u32_le()?,
        })
    }

    pub(super) fn encode(self, writer: &mut Writer) -> Result<(), QuestError> {
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.item_count)?;
        Ok(())
    }
}

/// One fixed quest-objective record: four little-endian u32 words.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct QuestObjective {
    /// Raw creature or gameobject identifier.
    pub creature_id: u32,
    /// Raw kill/objective count.
    pub kill_count: u32,
    /// Raw required item identifier.
    pub required_item_id: u32,
    /// Raw required item count.
    pub required_item_count: u32,
}

impl QuestObjective {
    /// Exact wire width in bytes.
    pub const ENCODED_LEN: usize = 16;

    pub(super) fn decode(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        Ok(Self {
            creature_id: reader.read_u32_le()?,
            kill_count: reader.read_u32_le()?,
            required_item_id: reader.read_u32_le()?,
            required_item_count: reader.read_u32_le()?,
        })
    }

    pub(super) fn encode(&self, writer: &mut Writer) -> Result<(), QuestError> {
        writer.write_u32_le(self.creature_id)?;
        writer.write_u32_le(self.kill_count)?;
        writer.write_u32_le(self.required_item_id)?;
        writer.write_u32_le(self.required_item_count)?;
        Ok(())
    }
}

/// Quest-detail reward record: item ID, count and display ID as u32 words.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct QuestGiverReward {
    /// Raw item identifier.
    pub item_id: u32,
    /// Raw reward count.
    pub item_count: u32,
    /// Raw item display identifier.
    pub display_id: u32,
}

impl QuestGiverReward {
    /// Exact wire width in bytes.
    pub const ENCODED_LEN: usize = 12;

    pub(super) fn decode(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        Ok(Self {
            item_id: reader.read_u32_le()?,
            item_count: reader.read_u32_le()?,
            display_id: reader.read_u32_le()?,
        })
    }

    pub(super) fn encode(&self, writer: &mut Writer) -> Result<(), QuestError> {
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.item_count)?;
        writer.write_u32_le(self.display_id)?;
        Ok(())
    }
}

/// Quest-details emote: emote identifier followed by delay.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct QuestDetailsEmote {
    /// Raw emote identifier.
    pub emote: u32,
    /// Raw emote delay in milliseconds.
    pub delay: u32,
}

impl QuestDetailsEmote {
    /// Exact wire width in bytes.
    pub const ENCODED_LEN: usize = 8;

    pub(super) fn decode(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        Ok(Self {
            emote: reader.read_u32_le()?,
            delay: reader.read_u32_le()?,
        })
    }

    pub(super) fn encode(self, writer: &mut Writer) -> Result<(), QuestError> {
        writer.write_u32_le(self.emote)?;
        writer.write_u32_le(self.delay)?;
        Ok(())
    }
}

/// Offer-reward emote: delay followed by emote identifier.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct QuestOfferEmote {
    /// Raw delay in milliseconds.
    pub delay: u32,
    /// Raw emote identifier.
    pub emote: u32,
}

impl QuestOfferEmote {
    /// Exact wire width in bytes.
    pub const ENCODED_LEN: usize = 8;

    pub(super) fn decode(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        Ok(Self {
            delay: reader.read_u32_le()?,
            emote: reader.read_u32_le()?,
        })
    }

    pub(super) fn encode(self, writer: &mut Writer) -> Result<(), QuestError> {
        writer.write_u32_le(self.delay)?;
        writer.write_u32_le(self.emote)?;
        Ok(())
    }
}

/// One fixed item-requirement record: three little-endian u32 words.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct QuestItemRequirement {
    /// Raw item identifier.
    pub item_id: u32,
    /// Raw required item count.
    pub item_count: u32,
    /// Raw item display identifier.
    pub item_display_id: u32,
}

impl QuestItemRequirement {
    /// Exact wire width in bytes.
    pub const ENCODED_LEN: usize = 12;

    pub(super) fn decode(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        Ok(Self {
            item_id: reader.read_u32_le()?,
            item_count: reader.read_u32_le()?,
            item_display_id: reader.read_u32_le()?,
        })
    }

    pub(super) fn encode(&self, writer: &mut Writer) -> Result<(), QuestError> {
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.item_count)?;
        writer.write_u32_le(self.item_display_id)?;
        Ok(())
    }
}

/// One quest-query required-item record: item ID and count as two u32 words.
///
/// This record differs from [`QuestItemRequirement`], which includes an item
/// display ID in questgiver dialog messages.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[must_use]
pub struct QuestRequiredItem {
    /// Raw item identifier.
    pub item_id: u32,
    /// Raw required item count.
    pub item_count: u32,
}

impl QuestRequiredItem {
    /// Exact wire width in bytes.
    pub const ENCODED_LEN: usize = 8;

    pub(super) fn decode(reader: &mut Reader<'_>) -> Result<Self, QuestError> {
        Ok(Self {
            item_id: reader.read_u32_le()?,
            item_count: reader.read_u32_le()?,
        })
    }

    pub(super) fn encode(self, writer: &mut Writer) -> Result<(), QuestError> {
        writer.write_u32_le(self.item_id)?;
        writer.write_u32_le(self.item_count)?;
        Ok(())
    }
}
