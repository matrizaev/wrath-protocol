//! Provisional loot request, response, and item bodies owned by SPEC-036.

pub use self::autostore_item::CmsgAutostoreLootItem;
pub use self::error::LootError;
pub use self::item_removed::SmsgLootRemoved;
pub use self::loot_request::CmsgLoot;
pub use self::loot_response::{LootItem, LootResponseBody, SmsgLootResponse};
pub use self::release_request::CmsgLootRelease;
pub use self::release_response::SmsgLootReleaseResponse;

mod autostore_item;
mod error;
mod item_removed;
mod loot_request;
mod loot_response;
mod release_request;
mod release_response;
