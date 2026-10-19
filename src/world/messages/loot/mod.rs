//! Provisional loot request, response, and item bodies owned by SPEC-036.

pub use self::autostore_item::CmsgAutostoreLootItem;
pub use self::error::LootError;
pub use self::item_removed::SmsgLootRemoved;
pub use self::release_request::CmsgLootRelease;
pub use self::release_response::SmsgLootReleaseResponse;
pub use self::request::CmsgLoot;
pub use self::response::{LootItem, LootResponseBody, SmsgLootResponse};

mod autostore_item;
mod error;
mod item_removed;
mod release_request;
mod release_response;
mod request;
mod response;
