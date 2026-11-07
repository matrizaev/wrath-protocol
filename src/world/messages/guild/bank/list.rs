//! Wire message: `SMSG_GUILD_BANK_LIST`, S→C, opcode `0x03E8`.

use super::super::GuildError;
use super::super::wire::{
    add_length, count_u8, minimum_count_bytes, read_native_bounded_string, reserve_vec, string_len,
    write_string,
};
use super::types::{GuildBankItem, GuildBankSlotUpdate, GuildBankSocket, GuildBankTab};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server `0x03E8`: bank balance, optional tab metadata, and slot updates.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGuildBankList {
    balance: u64,
    tab_id: u8,
    withdrawals_remaining: u32,
    full_update_selector: u8,
    tabs: Option<Vec<GuildBankTab>>,
    slot_updates: Vec<GuildBankSlotUpdate>,
}

impl SmsgGuildBankList {
    /// World opcode.
    pub const OPCODE: u16 = 0x03E8;

    /// Native name `GetString` capacity for each guild-bank tab name.
    pub const TAB_NAME_BUFFER_CAPACITY: usize = 0x40;

    /// Native icon `GetString` capacity for each guild-bank tab icon.
    pub const TAB_ICON_BUFFER_CAPACITY: usize = 0x100;

    /// Constructs a bank-list body after validating selector-dependent tabs,
    /// native client string capacities, and u8 counts.
    ///
    /// Tabs are present exactly when selector is nonzero and tab ID is zero.
    /// Slot updates are always present, including an empty list.
    ///
    /// # Errors
    /// Returns [`GuildError::ConditionalField`] for tabs on the wrong branch,
    /// or [`GuildError::OutOfRange`] when a native u8 count or tab-string
    /// capacity is exceeded.
    pub fn try_new(
        balance: u64,
        tab_id: u8,
        withdrawals_remaining: u32,
        full_update_selector: u8,
        tabs: Option<Vec<GuildBankTab>>,
        slot_updates: Vec<GuildBankSlotUpdate>,
    ) -> Result<Self, GuildError> {
        let tabs_expected = full_update_selector != 0 && tab_id == 0;
        if tabs_expected != tabs.is_some() {
            return Err(GuildError::ConditionalField {
                field: "guild-bank tab metadata",
                selector: full_update_selector,
            });
        }
        if let Some(tabs) = &tabs {
            count_u8("guild-bank tab count", tabs.len())?;
            for tab in tabs {
                string_len("guild-bank tab name", &tab.name, Some(63))?;
                string_len("guild-bank tab icon", &tab.icon, Some(255))?;
            }
        }
        count_u8("guild-bank slot update count", slot_updates.len())?;
        for update in &slot_updates {
            if let Some(item) = update.item() {
                count_u8("guild-bank socket count", item.sockets().len())?;
            }
        }
        Ok(Self {
            balance,
            tab_id,
            withdrawals_remaining,
            full_update_selector,
            tabs,
            slot_updates,
        })
    }

    /// Bank balance in copper.
    #[must_use]
    pub const fn balance(&self) -> u64 {
        self.balance
    }

    /// Raw bank tab index.
    #[must_use]
    pub const fn tab_id(&self) -> u8 {
        self.tab_id
    }

    /// Remaining-withdrawal count.
    #[must_use]
    pub const fn withdrawals_remaining(&self) -> u32 {
        self.withdrawals_remaining
    }

    /// Raw full-update selector; native tests zero versus nonzero.
    #[must_use]
    pub const fn full_update_selector(&self) -> u8 {
        self.full_update_selector
    }

    /// Optional tab metadata, present only on the native full-update tab-zero branch.
    #[must_use]
    pub fn tabs(&self) -> Option<&[GuildBankTab]> {
        self.tabs.as_deref()
    }

    /// Ordered slot updates; count field is always present on wire.
    #[must_use]
    pub fn slot_updates(&self) -> &[GuildBankSlotUpdate] {
        &self.slot_updates
    }

    /// Returns checked complete body length. Tab names are limited to 63
    /// content bytes and icons to 255, matching native client `GetString`
    /// capacities including NUL.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for an over-capacity string or a
    /// count wider than u8, [`GuildError::Primitive`] for invalid `CString` storage, or
    /// [`GuildError::LengthOverflow`] for checked size overflow.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        count_u8("guild-bank slot update count", self.slot_updates.len())?;
        let mut length = 14_usize;
        if let Some(tabs) = &self.tabs {
            count_u8("guild-bank tab count", tabs.len())?;
            length = add_length(length, 1, "guild-bank tab count")?;
            for tab in tabs {
                length = add_length(
                    length,
                    string_len("guild-bank tab name", &tab.name, Some(63))?,
                    "guild-bank tab name",
                )?;
                length = add_length(
                    length,
                    string_len("guild-bank tab icon", &tab.icon, Some(255))?,
                    "guild-bank tab icon",
                )?;
            }
        }
        length = add_length(length, 1, "guild-bank slot update count")?;
        for update in &self.slot_updates {
            length = add_length(length, 5, "guild-bank slot header")?;
            if let Some(item) = update.item() {
                count_u8("guild-bank socket count", item.sockets().len())?;
                length = add_length(length, 18, "guild-bank item fields")?;
                if item.random_property_seed().is_some() {
                    length = add_length(length, 4, "random-property seed")?;
                }
                let socket_bytes =
                    item.sockets()
                        .len()
                        .checked_mul(5)
                        .ok_or(GuildError::LengthOverflow {
                            field: "guild-bank socket byte length",
                        })?;
                length = add_length(length, socket_bytes, "guild-bank socket records")?;
            }
        }
        Ok(length)
    }

    /// Encodes the complete bank-list body.
    ///
    /// All counts, conditional fields, native client string capacities, and
    /// total size are validated before output allocation. Failed encoding
    /// exposes no partial output.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for over-capacity strings/counts,
    /// [`GuildError::Primitive`], [`GuildError::LengthOverflow`], or
    /// [`GuildError::Write`].
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let body_len = self.encoded_body_len()?;
        let mut writer = Writer::with_capacity(body_len)?;
        writer.write_u64_le(self.balance)?;
        writer.write_u8(self.tab_id)?;
        writer.write_u32_le(self.withdrawals_remaining)?;
        writer.write_u8(self.full_update_selector)?;
        if let Some(tabs) = &self.tabs {
            writer.write_u8(count_u8("guild-bank tab count", tabs.len())?)?;
            for tab in tabs {
                write_string(&mut writer, "guild-bank tab name", &tab.name, Some(63))?;
                write_string(&mut writer, "guild-bank tab icon", &tab.icon, Some(255))?;
            }
        }
        writer.write_u8(count_u8(
            "guild-bank slot update count",
            self.slot_updates.len(),
        )?)?;
        for update in &self.slot_updates {
            writer.write_u8(update.slot())?;
            writer.write_u32_le(update.item_id())?;
            if let Some(item) = update.item() {
                writer.write_u32_le(item.flags())?;
                writer.write_u32_le(item.random_property_id())?;
                if let Some(seed) = item.random_property_seed() {
                    writer.write_u32_le(seed)?;
                }
                writer.write_u32_le(item.count())?;
                writer.write_u32_le(item.enchant_id())?;
                writer.write_u8(item.charges())?;
                writer.write_u8(count_u8("guild-bank socket count", item.sockets().len())?)?;
                for socket in item.sockets() {
                    writer.write_u8(socket.socket_index)?;
                    writer.write_u32_le(socket.gem_id)?;
                }
            }
        }
        Ok(writer.finish())
    }

    /// Decodes a complete native bank-list body with checked nested counts.
    ///
    /// Count feasibility is checked against remaining bytes before vector
    /// reservation. Native `GetString` capacities include the NUL byte, so
    /// strings may contain at most capacity minus one content bytes. A missing
    /// NUL within capacity is rejected before later fields are parsed.
    /// Re-encoding writes canonical NULs.
    /// No application tab, text, or item policy is applied.
    ///
    /// # Errors
    /// Returns [`GuildError::Read`] for truncation/trailing bytes,
    /// [`GuildError::Allocation`] for fallible vector allocation,
    /// [`GuildError::Primitive`] for string ownership failure, or a typed
    /// conditional/count/length error.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let balance = reader.read_u64_le()?;
        let tab_id = reader.read_u8()?;
        let withdrawals_remaining = reader.read_u32_le()?;
        let full_update_selector = reader.read_u8()?;
        let tabs = if full_update_selector != 0 && tab_id == 0 {
            let count = usize::from(reader.read_u8()?);
            minimum_count_bytes(reader, count, 2, 1, "guild-bank tab count")?;
            let mut tabs = Vec::new();
            reserve_vec(&mut tabs, count)?;
            for _ in 0..count {
                let name = read_native_bounded_string(reader, Self::TAB_NAME_BUFFER_CAPACITY)?;
                let icon = read_native_bounded_string(reader, Self::TAB_ICON_BUFFER_CAPACITY)?;
                tabs.push(GuildBankTab { name, icon });
            }
            Some(tabs)
        } else {
            None
        };
        let slot_count = usize::from(reader.read_u8()?);
        minimum_count_bytes(reader, slot_count, 5, 0, "guild-bank slot update count")?;
        let mut slot_updates = Vec::new();
        reserve_vec(&mut slot_updates, slot_count)?;
        for _ in 0..slot_count {
            let slot = reader.read_u8()?;
            let item_id = reader.read_u32_le()?;
            let item = if item_id == 0 {
                None
            } else {
                let flags = reader.read_u32_le()?;
                let random_property_id = reader.read_u32_le()?;
                let random_property_seed = if random_property_id == 0 {
                    None
                } else {
                    Some(reader.read_u32_le()?)
                };
                let count = reader.read_u32_le()?;
                let enchant_id = reader.read_u32_le()?;
                let charges = reader.read_u8()?;
                let socket_count = usize::from(reader.read_u8()?);
                minimum_count_bytes(reader, socket_count, 5, 0, "guild-bank socket count")?;
                let mut sockets = Vec::new();
                reserve_vec(&mut sockets, socket_count)?;
                for _ in 0..socket_count {
                    sockets.push(GuildBankSocket {
                        socket_index: reader.read_u8()?,
                        gem_id: reader.read_u32_le()?,
                    });
                }
                Some(GuildBankItem::try_new(
                    flags,
                    random_property_id,
                    random_property_seed,
                    count,
                    enchant_id,
                    charges,
                    sockets,
                )?)
            };
            slot_updates.push(GuildBankSlotUpdate::try_new(slot, item_id, item)?);
        }
        Self::try_new(
            balance,
            tab_id,
            withdrawals_remaining,
            full_update_selector,
            tabs,
            slot_updates,
        )
    }
}
