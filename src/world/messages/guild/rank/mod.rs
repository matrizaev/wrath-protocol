use super::GuildError;
use super::types::{GUILD_BANK_TAB_COUNT, GuildBankRights, GuildRank};
use super::wire::{add_length, read_string, string_len, write_string};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Client guild-rank permission update (`0x0231`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct CmsgGuildRank {
    rank: GuildRank,
}

impl CmsgGuildRank {
    /// Native client opcode.
    pub const OPCODE: u32 = 0x0231;

    /// Creates a rank permission update.
    pub const fn new(rank: GuildRank) -> Self {
        Self { rank }
    }

    /// Rank fields in native wire order.
    #[must_use]
    pub const fn rank(&self) -> &GuildRank {
        &self.rank
    }

    /// Decodes rank ID, rights, name, money limit, and six bank-tab pairs.
    ///
    /// # Errors
    /// Returns typed truncation, missing-terminator, allocation, or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let rank_id = reader.read_u32_le()?;
        let rights = reader.read_u32_le()?;
        let name = read_string(&mut reader, Some(63))?;
        let money_per_day = reader.read_u32_le()?;
        let mut bank_tabs = [GuildBankRights::default(); GUILD_BANK_TAB_COUNT];
        for bank_tab in &mut bank_tabs {
            let tab_rights = reader.read_u32_le()?;
            let slots_per_day = reader.read_u32_le()?;
            *bank_tab = GuildBankRights {
                rights: tab_rights,
                slots_per_day,
            };
        }
        reader.finish()?;
        Ok(Self::new(GuildRank::try_new(
            rank_id,
            rights,
            name,
            money_per_day,
            bank_tabs,
        )?))
    }

    /// Exact variable body length including rank-name `CString`.
    ///
    /// # Errors
    /// Returns [`GuildError::OutOfRange`] for a name over 63 bytes or
    /// [`GuildError::LengthOverflow`] if combined length cannot fit `usize`.
    pub fn encoded_body_len(&self) -> Result<usize, GuildError> {
        add_length(
            60,
            string_len("rank name", self.rank.name(), Some(63))?,
            "CMSG_GUILD_RANK body",
        )
    }

    /// Encodes all rank fields and six bank-tab pairs without a frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(self.encoded_body_len()?)?;
        writer.write_u32_le(self.rank.rank_id())?;
        writer.write_u32_le(self.rank.rights())?;
        write_string(&mut writer, "rank name", self.rank.name(), Some(63))?;
        writer.write_u32_le(self.rank.money_per_day())?;
        for bank_tab in self.rank.bank_tabs() {
            writer.write_u32_le(bank_tab.rights)?;
            writer.write_u32_le(bank_tab.slots_per_day)?;
        }
        Ok(writer.finish())
    }
}
