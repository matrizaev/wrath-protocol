use super::types::{GUILD_BANK_TAB_COUNT, GuildBankRights};
use super::{GuildError, GuildPermissions};
use crate::codec::reader::Reader;
use crate::codec::writer::Writer;

/// Server-to-client `MSG_GUILD_PERMISSIONS` response body (`0x03FD`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct SmsgGuildPermissions {
    permissions: GuildPermissions,
}

impl SmsgGuildPermissions {
    /// Native server opcode.
    pub const OPCODE: u16 = 0x03FD;

    /// Creates a response with raw rank, flags, limits, and six bank-tab pairs.
    pub const fn new(permissions: GuildPermissions) -> Self {
        Self { permissions }
    }

    /// Raw permission response fields.
    pub const fn permissions(&self) -> GuildPermissions {
        self.permissions
    }

    /// Decodes the fixed 61-byte body; bitmasks and IDs remain raw.
    ///
    /// # Errors
    /// Returns typed truncation or trailing-byte errors.
    pub fn decode_body(input: &[u8]) -> Result<Self, GuildError> {
        let mut reader = Reader::new(input);
        let message = Self::decode_from_reader(&mut reader)?;
        reader.finish()?;
        Ok(message)
    }

    pub(crate) fn decode_from_reader(reader: &mut Reader<'_>) -> Result<Self, GuildError> {
        let rank_id = reader.read_u32_le()?;
        let rights = reader.read_u32_le()?;
        let money_per_day = reader.read_u32_le()?;
        let purchased_bank_tabs = reader.read_u8()?;
        let mut bank_tabs = [GuildBankRights::default(); GUILD_BANK_TAB_COUNT];
        for bank_tab in &mut bank_tabs {
            let tab_rights = reader.read_u32_le()?;
            let slots_per_day = reader.read_u32_le()?;
            *bank_tab = GuildBankRights {
                rights: tab_rights,
                slots_per_day,
            };
        }
        Ok(Self::new(GuildPermissions {
            rank_id,
            rights,
            money_per_day,
            purchased_bank_tabs,
            bank_tabs,
        }))
    }

    /// Exact fixed body length: 4+4+4+1+6×8 bytes.
    ///
    /// # Errors
    /// This fixed-width body has no length failure and always returns `Ok`.
    pub const fn encoded_body_len(&self) -> Result<usize, GuildError> {
        Ok(61)
    }

    /// Encodes raw fields and six bank-tab pairs without a frame header.
    ///
    /// # Errors
    /// Returns output allocation errors.
    pub fn encode_body(&self) -> Result<Vec<u8>, GuildError> {
        let mut writer = Writer::with_capacity(61)?;
        writer.write_u32_le(self.permissions.rank_id)?;
        writer.write_u32_le(self.permissions.rights)?;
        writer.write_u32_le(self.permissions.money_per_day)?;
        writer.write_u8(self.permissions.purchased_bank_tabs)?;
        for bank_tab in &self.permissions.bank_tabs {
            writer.write_u32_le(bank_tab.rights)?;
            writer.write_u32_le(bank_tab.slots_per_day)?;
        }
        Ok(writer.finish())
    }
}
