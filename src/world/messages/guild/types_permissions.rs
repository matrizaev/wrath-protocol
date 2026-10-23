use super::types::GuildBankRights;

/// Current rank permissions returned by the guild permissions query.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[must_use]
pub struct GuildPermissions {
    /// Raw rank identifier.
    pub rank_id: u32,
    /// Raw guild permission bitmask, including unknown bits.
    pub rights: u32,
    /// Raw daily guild-bank money limit.
    pub money_per_day: u32,
    /// Raw purchased bank-tab count octet.
    pub purchased_bank_tabs: u8,
    /// Six ordered permission and per-day-limit records.
    pub bank_tabs: [GuildBankRights; super::types::GUILD_BANK_TAB_COUNT],
}
