//! Chat, emote, notice, and user-list message bodies owned by SPEC-044.

pub use self::defense_message::SmsgDefenseMessage;
pub use self::emote::CmsgEmote;
pub use self::error::ChatError;
pub use self::expected_spam_records::SmsgExpectedSpamRecords;
pub use self::filtered::CmsgChatFiltered;
pub use self::guild_demote::CmsgGuildDemote;
pub use self::ignored::CmsgChatIgnored;
pub use self::join_channel::CmsgJoinChannel;
pub use self::leave_channel::CmsgLeaveChannel;
pub use self::message::CmsgMessageChat;
pub use self::motd::SmsgMotd;
pub use self::not_in_party::SmsgChatNotInParty;
pub use self::notification::SmsgNotification;
pub use self::player_not_found::SmsgChatPlayerNotFound;
pub use self::restricted::{ChatRestrictionType, SmsgChatRestricted};
pub use self::server_emote::SmsgEmote;
pub use self::server_message::SmsgGmMessageChat;
pub use self::server_message::{SmsgMessageChat, SmsgMessageChatRoute};
pub use self::server_notice::SmsgServerMessage;
pub use self::server_text_emote::{SmsgTextEmote, TextEmoteNameLength};
pub use self::text_emote::CmsgTextEmote;
pub use self::userlist_add::SmsgUserlistAdd;
pub use self::userlist_remove::SmsgUserlistRemove;
pub use self::userlist_update::SmsgUserlistUpdate;
pub use self::wrong_faction::SmsgChatWrongFaction;
use crate::types::WireCString;

mod defense_message;
mod emote;
mod error;
mod expected_spam_records;
mod filtered;
mod guild_demote;
mod ignored;
mod join_channel;
mod leave_channel;
mod message;
mod motd;
mod not_in_party;
mod notification;
mod player_not_found;
mod restricted;
mod server_emote;
mod server_message;
mod server_notice;
mod server_text_emote;
mod text_emote;
mod userlist_add;
mod userlist_remove;
mod userlist_update;
mod wrong_faction;

fn validate_native_c_string(
    value: &WireCString,
    field: &'static str,
    maximum_wire_len: usize,
) -> Result<(), ChatError> {
    let actual = value.encoded_nul_len()?;
    if actual > maximum_wire_len {
        return Err(ChatError::NativeCStringTooLong {
            field,
            actual,
            maximum: maximum_wire_len,
        });
    }
    Ok(())
}
