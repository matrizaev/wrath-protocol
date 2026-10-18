//! Gossip-open request and gossip-close notification body codecs.

pub use self::close_notification::SmsgGossipComplete;
pub use self::error::GossipError;
pub use self::open_request::CmsgGossipHello;

mod close_notification;
mod error;
mod open_request;
