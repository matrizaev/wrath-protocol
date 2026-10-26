//! Social, who, contact, stand-state, and player-metadata bodies for SPEC-043.

pub use self::complaints::{CmsgComplain, ComplaintDetails, SmsgComplainResult};
pub use self::contact_list::{
    CmsgContactList, ContactFriendDetails, ContactFriendState, ContactRelation, SmsgContactList,
};
pub use self::error::SocialError;
pub use self::friend_status::{FriendStatusPayload, SmsgFriendStatus};
pub use self::player_metadata::{
    CmsgPlayedTime, CmsgSetPlayerDeclinedNames, CmsgSetTitle, SmsgCrossedInebriationThreshold,
    SmsgFeatureSystemStatus, SmsgInvalidatePlayer, SmsgPlayedTime,
    SmsgSetPlayerDeclinedNamesResult, SmsgTitleEarned,
};
pub use self::requests::{
    CmsgAddFriend, CmsgAddIgnore, CmsgDelFriend, CmsgDelIgnore, CmsgSetContactNotes,
};
pub use self::stand_state::{CmsgStandStateChange, SmsgStandStateUpdate};
pub use self::who::{
    CmsgWho, MAX_WHO_GUILD_NAME_BYTES, MAX_WHO_PLAYER_NAME_BYTES, MAX_WHO_SEARCH_STRINGS,
    MAX_WHO_ZONES, SmsgWho, WhoFilters, WhoPlayer,
};
pub use self::whois::{
    CmsgWhois, MAX_WHOIS_RESPONSE_BYTES, RWhoisAccount, RWhoisResponse, SmsgRWhois, SmsgWhois,
};

mod complaints;
mod contact_list;
mod error;
mod friend_status;
mod player_metadata;
mod requests;
mod stand_state;
mod who;
mod whois;
mod wire;
