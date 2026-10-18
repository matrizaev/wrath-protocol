//! Complete typed login message payloads and packet codecs.

pub use self::realm_list::{
    AdvertisedBuild, CmsgRealmListRequest, Realm, RealmFields, RealmListError, SmsgRealmListReply,
};
pub use self::result::{LoginFailure, LoginResult, LoginResultError};
pub use self::transfer::{
    CmsgTransferAccept, CmsgTransferCancel, CmsgTransferResume, SmsgTransferData,
    SmsgTransferInitiate, TransferError,
};

/// Client proofs, server proof results, and security-proof values.
pub mod logon_proof;
/// Client requests and server replies for protocol-8 realm lists.
pub mod realm_list;
/// Client survey-result packet and binary report.
pub mod survey;
/// Login patch-transfer messages in both native directions.
pub mod transfer;

/// Client-to-server logon and reconnect challenge requests.
pub mod challenge_request;
/// Server-to-client logon challenge replies and security extensions.
pub mod logon_challenge_reply;
/// Server reconnect replies and client reconnect proofs.
pub mod reconnect;
/// Lossless login result and failure values shared by login reply codecs.
pub mod result;
