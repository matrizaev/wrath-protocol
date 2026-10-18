//! Provisional SPEC-070 inventory message bodies owned by SPEC-034.

pub use self::auto_equip::CmsgAutoEquipItem;
pub use self::auto_equip_to_slot::CmsgAutoEquipItemSlot;
pub use self::auto_store_bag::CmsgAutoStoreBagItem;
pub use self::buy_failure::SmsgBuyFailed;
pub use self::destroy_item::CmsgDestroyItem;
pub use self::error::InventoryError;
pub use self::inventory_failure::{
    InventoryFailureDetails, InventoryFailureExtra, SmsgInventoryChangeFailure,
    SmsgInventoryChangeFailureFields,
};
pub use self::item_push_result::SmsgItemPushResult;
pub use self::split_item::CmsgSplitItem;
pub use self::swap_inventory_item::CmsgSwapInvItem;
pub use self::swap_item::CmsgSwapItem;

mod auto_equip;
mod auto_equip_to_slot;
mod auto_store_bag;
mod buy_failure;
mod destroy_item;
mod error;
mod inventory_failure;
mod item_push_result;
mod split_item;
mod swap_inventory_item;
mod swap_item;
