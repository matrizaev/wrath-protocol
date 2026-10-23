//! Guild membership, roster, rank, query, event, and permission bodies.

pub use self::accept::CmsgGuildAccept;
pub use self::add_rank::CmsgGuildAddRank;
pub use self::bank::{
    BankToBankSwap, CmsgGuildBankBuyTab, CmsgGuildBankDepositMoney, CmsgGuildBankLogQuery,
    CmsgGuildBankMoneyWithdrawn, CmsgGuildBankQueryTab, CmsgGuildBankSwapItems,
    CmsgGuildBankTextQuery, CmsgGuildBankUpdateTab, CmsgGuildBankWithdrawMoney,
    CmsgGuildBankerActivate, CmsgSetGuildBankText, GuildBankItem, GuildBankLogEntry,
    GuildBankLogEntryData, GuildBankSlotUpdate, GuildBankSocket, GuildBankSwap, GuildBankTab,
    InventoryBankSwap, InventoryBankSwapMode, SmsgGuildBankList, SmsgGuildBankLogQuery,
    SmsgGuildBankMoneyWithdrawn, SmsgGuildBankTextQuery,
};
pub use self::command_result::SmsgGuildCommandResult;
pub use self::decline::CmsgGuildDecline;
pub use self::decline_result::SmsgGuildDecline;
pub use self::del_rank::CmsgGuildDelRank;
pub use self::disband::CmsgGuildDisband;
pub use self::error::GuildError;
pub use self::event::SmsgGuildEvent;
pub use self::event_log_query_client::CmsgGuildEventLogQuery;
pub use self::event_log_query_server::SmsgGuildEventLogQuery;
pub use self::info::SmsgGuildInfo;
pub use self::info_request::CmsgGuildInfo;
pub use self::info_text::CmsgGuildInfoText;
pub use self::invite::SmsgGuildInvite;
pub use self::invite_request::CmsgGuildInvite;
pub use self::leader::CmsgGuildLeader;
pub use self::leave::CmsgGuildLeave;
pub use self::motd::CmsgGuildMotd;
pub use self::permissions_client::CmsgGuildPermissions;
pub use self::permissions_server::SmsgGuildPermissions;
pub use self::petition::{
    CmsgOfferPetition, CmsgPetitionBuy, CmsgPetitionQuery, CmsgPetitionShowSignatures,
    CmsgPetitionShowlist, CmsgPetitionSign, CmsgTurnInPetition, MsgPetitionDecline,
    MsgPetitionRename, MsgTabardVendorActivate, PetitionBodyText, PetitionChoiceText,
    PetitionEmblem, PetitionRecord, PetitionShowlistEntry, PetitionSignature, PetitionTitle,
    SmsgOfferPetitionError, SmsgPetitionQueryResponse, SmsgPetitionShowSignatures,
    SmsgPetitionShowlist, SmsgPetitionSignResults, SmsgTurnInPetitionResults,
};
pub use self::promote::CmsgGuildPromote;
pub use self::query::CmsgGuildQuery;
pub use self::query_response::SmsgGuildQueryResponse;
pub use self::rank::CmsgGuildRank;
pub use self::remove::CmsgGuildRemove;
pub use self::roster::SmsgGuildRoster;
pub use self::roster_request::CmsgGuildRoster;
pub use self::save_emblem_client::CmsgSaveGuildEmblem;
pub use self::save_emblem_server::SmsgSaveGuildEmblem;
pub use self::set_officer_note::CmsgGuildSetOfficerNote;
pub use self::set_public_note::CmsgGuildSetPublicNote;
pub use self::types::{
    GUILD_BANK_TAB_COUNT, GUILD_EVENT_STRING_COUNT_MAX, GUILD_MAX_RANKS, GuildBankRights,
    GuildCommandResult, GuildEvent, GuildInfoRecord, GuildLogEvent, GuildMemberActivity, GuildRank,
    GuildRankPermissions, GuildRoster, GuildRosterMember,
};
pub use self::types_permissions::GuildPermissions;

pub mod bank;
/// Petition, charter, and tabard payloads.
pub mod petition;

mod accept;
mod add_rank;
mod command_result;
mod decline;
mod decline_result;
mod del_rank;
mod disband;
mod error;
mod event;
mod event_log_query_client;
mod event_log_query_server;
mod info;
mod info_request;
mod info_text;
mod invite;
mod invite_request;
mod leader;
mod leave;
mod motd;
mod permissions_client;
mod permissions_server;
mod promote;
mod query;
mod query_response;
mod rank;
mod remove;
mod roster;
mod roster_request;
mod save_emblem_client;
mod save_emblem_server;
mod set_officer_note;
mod set_public_note;
mod types;
mod types_permissions;
mod wire;
