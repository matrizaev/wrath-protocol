//! Nested wire records used by guild-bank list and log messages.

use super::super::GuildError;
use super::super::wire::count_u8;
use crate::types::WireCString;

/// One name/icon pair in a guild-bank tab list.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildBankTab {
    /// Tab name as uninterpreted wire bytes.
    pub name: WireCString,
    /// Tab icon identifier as uninterpreted wire bytes.
    pub icon: WireCString,
}

/// One socket-index and gem-ID pair in a bank item update.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildBankSocket {
    /// Raw socket index.
    pub socket_index: u8,
    /// Raw gem identifier.
    pub gem_id: u32,
}

/// Conditional item data for a nonempty guild-bank slot.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildBankItem {
    flags: u32,
    random_property_id: u32,
    random_property_seed: Option<u32>,
    count: u32,
    enchant_id: u32,
    charges: u8,
    sockets: Vec<GuildBankSocket>,
}

impl GuildBankItem {
    /// Constructs item data and validates random-property seed presence.
    ///
    /// A nonzero random-property ID has a seed; zero ID has no seed. Socket
    /// count must fit native u8 count field.
    ///
    /// # Errors
    /// Returns [`GuildError::ConditionalField`] for a mismatched seed and ID,
    /// or [`GuildError::OutOfRange`] when socket count exceeds u8 width.
    pub fn try_new(
        flags: u32,
        random_property_id: u32,
        random_property_seed: Option<u32>,
        count: u32,
        enchant_id: u32,
        charges: u8,
        sockets: Vec<GuildBankSocket>,
    ) -> Result<Self, GuildError> {
        if (random_property_id != 0) != random_property_seed.is_some() {
            return Err(GuildError::ConditionalField {
                field: "random-property seed",
                selector: u8::from(random_property_id != 0),
            });
        }
        count_u8("guild-bank socket count", sockets.len())?;
        Ok(Self {
            flags,
            random_property_id,
            random_property_seed,
            count,
            enchant_id,
            charges,
            sockets,
        })
    }

    /// Raw item flags, including unknown bits.
    #[must_use]
    pub const fn flags(&self) -> u32 {
        self.flags
    }

    /// Raw random-property identifier.
    #[must_use]
    pub const fn random_property_id(&self) -> u32 {
        self.random_property_id
    }

    /// Conditional random-property seed.
    #[must_use]
    pub const fn random_property_seed(&self) -> Option<u32> {
        self.random_property_seed
    }

    /// Raw stack count.
    #[must_use]
    pub const fn count(&self) -> u32 {
        self.count
    }

    /// Raw enchantment identifier.
    #[must_use]
    pub const fn enchant_id(&self) -> u32 {
        self.enchant_id
    }

    /// Raw charges byte.
    #[must_use]
    pub const fn charges(&self) -> u8 {
        self.charges
    }

    /// Ordered socket records.
    #[must_use]
    pub fn sockets(&self) -> &[GuildBankSocket] {
        &self.sockets
    }
}

/// One slot update, with item data present exactly when item ID is nonzero.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildBankSlotUpdate {
    slot: u8,
    item_id: u32,
    item: Option<GuildBankItem>,
}

impl GuildBankSlotUpdate {
    /// Constructs a slot update while enforcing the empty-item sentinel.
    ///
    /// # Errors
    /// Returns [`GuildError::ConditionalField`] when item-data presence does
    /// not match whether item ID is zero.
    pub fn try_new(
        slot: u8,
        item_id: u32,
        item: Option<GuildBankItem>,
    ) -> Result<Self, GuildError> {
        if (item_id != 0) != item.is_some() {
            return Err(GuildError::ConditionalField {
                field: "guild-bank item data",
                selector: u8::from(item_id != 0),
            });
        }
        Ok(Self {
            slot,
            item_id,
            item,
        })
    }

    /// Raw slot index.
    #[must_use]
    pub const fn slot(&self) -> u8 {
        self.slot
    }

    /// Raw item identifier; zero denotes an empty slot.
    #[must_use]
    pub const fn item_id(&self) -> u32 {
        self.item_id
    }

    /// Item data, absent exactly when item ID is zero.
    #[must_use]
    pub const fn item(&self) -> Option<&GuildBankItem> {
        self.item.as_ref()
    }
}
