//! Wire message: `CMSG_GUILD_BANK_SWAP_ITEMS`, C→S, opcode `0x03E9`.

use super::super::GuildError;
use super::super::wire::{read_bool, read_guid, write_bool, write_guid};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;
use crate::types::Guid;

/// Bank-to-bank branch of `CMSG_GUILD_BANK_SWAP_ITEMS`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct BankToBankSwap {
    /// Destination tab.
    pub destination_tab: u8,
    /// Destination slot.
    pub destination_slot: u8,
    /// Destination item ID field.
    pub destination_item_id: u32,
    /// Source tab.
    pub source_tab: u8,
    /// Source slot.
    pub source_slot: u8,
    /// Source item ID field.
    pub source_item_id: u32,
    /// Raw bank-branch byte; its meaning is unresolved and native sender emits zero.
    pub unknown2: u8,
    /// Raw u32 transfer amount.
    pub amount: u32,
}

/// Inventory-source branch of `CMSG_GUILD_BANK_SWAP_ITEMS`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct InventoryBankSwap {
    /// Bank tab.
    pub bank_tab: u8,
    /// Bank slot.
    pub bank_slot: u8,
    /// Item ID in the bank slot.
    pub item_id: u32,
    /// Manual or automatic store tail.
    pub mode: InventoryBankSwapMode,
}

/// Selector-dependent tail of an inventory-source swap.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum InventoryBankSwapMode {
    /// Mode zero: bag, bag slot, transfer bool, and split amount.
    Manual {
        /// Player bag/container index.
        player_bag: u8,
        /// Slot in player bag/container.
        player_bag_slot: u8,
        /// Whether transfer goes from bank to character.
        bank_to_character_transfer: bool,
        /// Raw split amount.
        split_amount: u32,
    },
    /// Mode one: automatic count and two raw trailing fields.
    Automatic {
        /// Automatic item count.
        auto_count: u32,
        /// Raw byte retained without interpretation.
        unknown3: u8,
        /// Raw u32 retained without interpretation.
        unknown4: u32,
    },
}

/// Source-selected branch of a guild-bank item swap.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub enum GuildBankSwap {
    /// Source selector one: bank-to-bank layout.
    Bank(BankToBankSwap),
    /// Source selector zero: inventory/manual-or-automatic layout.
    Inventory(InventoryBankSwap),
}

/// Client `0x03E9`: conditional guild-bank item swap request.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildBankSwapItems {
    bank: Guid,
    swap: GuildBankSwap,
}

impl CmsgGuildBankSwapItems {
    /// World opcode.
    pub const OPCODE: u32 = 0x03E9;

    /// Creates a swap request with an explicit source branch.
    pub const fn new(bank: Guid, swap: GuildBankSwap) -> Self {
        Self { bank, swap }
    }

    /// Banker GUID.
    pub const fn bank(&self) -> Guid {
        self.bank
    }

    /// Source-selected swap branch.
    pub const fn swap(&self) -> GuildBankSwap {
        self.swap
    }

    /// Returns exact body length for the selected branch.
    ///
    /// # Errors
    /// The reviewed fixed-width branches cannot fail length calculation.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        match self.swap {
            GuildBankSwap::Bank(_) => Ok(26),
            GuildBankSwap::Inventory(InventoryBankSwap {
                mode: InventoryBankSwapMode::Manual { .. },
                ..
            }) => Ok(23),
            GuildBankSwap::Inventory(InventoryBankSwap {
                mode: InventoryBankSwapMode::Automatic { .. },
                ..
            }) => Ok(25),
        }
    }

    /// Encodes exactly one native source/mode branch with no suffix.
    ///
    /// # Errors
    /// Returns [`GuildError::Write`] if output allocation fails.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        write_guid(&mut writer, self.bank)?;
        match self.swap {
            GuildBankSwap::Bank(swap) => {
                writer.write_u8(1)?;
                writer.write_u8(swap.destination_tab)?;
                writer.write_u8(swap.destination_slot)?;
                writer.write_u32_le(swap.destination_item_id)?;
                writer.write_u8(swap.source_tab)?;
                writer.write_u8(swap.source_slot)?;
                writer.write_u32_le(swap.source_item_id)?;
                writer.write_u8(swap.unknown2)?;
                writer.write_u32_le(swap.amount)?;
            }
            GuildBankSwap::Inventory(swap) => {
                writer.write_u8(0)?;
                writer.write_u8(swap.bank_tab)?;
                writer.write_u8(swap.bank_slot)?;
                writer.write_u32_le(swap.item_id)?;
                match swap.mode {
                    InventoryBankSwapMode::Manual {
                        player_bag,
                        player_bag_slot,
                        bank_to_character_transfer,
                        split_amount,
                    } => {
                        writer.write_u8(0)?;
                        writer.write_u8(player_bag)?;
                        writer.write_u8(player_bag_slot)?;
                        write_bool(&mut writer, bank_to_character_transfer)?;
                        writer.write_u32_le(split_amount)?;
                    }
                    InventoryBankSwapMode::Automatic {
                        auto_count,
                        unknown3,
                        unknown4,
                    } => {
                        writer.write_u8(1)?;
                        writer.write_u32_le(auto_count)?;
                        writer.write_u8(unknown3)?;
                        writer.write_u32_le(unknown4)?;
                    }
                }
            }
        }
        Ok(writer.finish())
    }

    /// Decodes one complete swap, rejecting unknown selectors and noncanonical manual bools.
    ///
    /// # Errors
    /// Returns [`GuildError::Read`] for truncation/trailing bytes,
    /// [`GuildError::InvalidSelector`] for source/mode without a native branch,
    /// or [`GuildError::InvalidBoolean`] for a manual bool byte other than zero or one.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let bank = read_guid(&mut reader)?;
        let source = reader.read_u8()?;
        let swap = match source {
            1 => {
                let destination_tab = reader.read_u8()?;
                let destination_slot = reader.read_u8()?;
                let destination_item_id = reader.read_u32_le()?;
                let source_tab = reader.read_u8()?;
                let source_slot = reader.read_u8()?;
                let source_item_id = reader.read_u32_le()?;
                let unknown2 = reader.read_u8()?;
                let amount = reader.read_u32_le()?;
                GuildBankSwap::Bank(BankToBankSwap {
                    destination_tab,
                    destination_slot,
                    destination_item_id,
                    source_tab,
                    source_slot,
                    source_item_id,
                    unknown2,
                    amount,
                })
            }
            0 => {
                let bank_tab = reader.read_u8()?;
                let bank_slot = reader.read_u8()?;
                let item_id = reader.read_u32_le()?;
                let mode = reader.read_u8()?;
                let mode = match mode {
                    0 => InventoryBankSwapMode::Manual {
                        player_bag: reader.read_u8()?,
                        player_bag_slot: reader.read_u8()?,
                        bank_to_character_transfer: read_bool(
                            &mut reader,
                            "guild-bank character-transfer",
                        )?,
                        split_amount: reader.read_u32_le()?,
                    },
                    1 => InventoryBankSwapMode::Automatic {
                        auto_count: reader.read_u32_le()?,
                        unknown3: reader.read_u8()?,
                        unknown4: reader.read_u32_le()?,
                    },
                    value => {
                        return Err(GuildError::InvalidSelector {
                            field: "guild-bank inventory store mode",
                            value,
                        });
                    }
                };
                GuildBankSwap::Inventory(InventoryBankSwap {
                    bank_tab,
                    bank_slot,
                    item_id,
                    mode,
                })
            }
            value => {
                return Err(GuildError::InvalidSelector {
                    field: "guild-bank swap source",
                    value,
                });
            }
        };
        reader.finish()?;
        Ok(Self::new(bank, swap))
    }
}
