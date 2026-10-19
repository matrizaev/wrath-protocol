//! Build-12340 query and template-response bodies.
//!
//! Includes name/page/item-name/item-text/corpse/corpse-map request/reply,
//! gameobject/creature requests and templates, item single/batch templates, inspect updates,
//! item/NPC-text requests, server/UI time, instance warning and spirit-healer
//! request. Reviewed catalog-only query slots deliberately have no body codec.
//! Complete body
//! decoders reject trailing bytes; native reader EOF behavior is not established.
//! Neither operation changes framing, header crypto, or caller-owned state.

pub use self::area_spirit_healer_request::CmsgAreaSpiritHealerQuery;
pub use self::corpse_map_request::CmsgCorpseMapPositionQuery;
pub use self::corpse_map_response::SmsgCorpseMapPositionQueryResponse;
pub use self::corpse_request::CmsgCorpseQuery;
pub use self::corpse_response::SmsgCorpseQuery;
pub use self::creature_request::CmsgCreatureQuery;
pub use self::creature_response::{CreatureTemplate, SmsgCreatureQueryResponse};
pub use self::error::QueryError;
pub use self::gameobject_request::CmsgGameobjectQuery;
pub use self::gameobject_response::{GameObjectTemplate, SmsgGameobjectQueryResponse};
pub use self::inspect_response::{InspectItem, SmsgInspectResultsUpdate};
pub use self::instance_lock_warning::SmsgInstanceLockWarningQuery;
pub use self::item_name_request::CmsgItemNameQuery;
pub use self::item_name_response::SmsgItemNameQueryResponse;
pub use self::item_request::CmsgItemQuerySingle;
pub use self::item_response::{
    ItemDamage, ItemRequirements, ItemSocket, ItemSpell, ItemStat, ItemStats, ItemTemplate,
    ItemTextLinks, SmsgItemQueryMultipleResponse, SmsgItemQuerySingleResponse,
};
pub use self::item_text_request::CmsgItemTextQuery;
pub use self::item_text_response::SmsgItemTextQueryResponse;
pub use self::name_request::CmsgNameQuery;
pub use self::name_response::{NameQueryFields, SmsgNameQueryResponse};
pub use self::npc_text_request::CmsgNpcTextQuery;
pub use self::page_text_request::CmsgPageTextQuery;
pub use self::page_text_response::SmsgPageTextQueryResponse;
pub use self::time_request::CmsgQueryTime;
pub use self::time_response::SmsgQueryTimeResponse;
pub use self::ui_time_request::CmsgWorldStateUiTimerUpdate;
pub use self::ui_time_response::SmsgWorldStateUiTimerUpdate;

mod area_spirit_healer_request;
mod corpse_map_request;
mod corpse_map_response;
mod corpse_request;
mod corpse_response;
mod creature_request;
mod creature_response;
mod error;
mod gameobject_request;
mod gameobject_response;
mod inspect_response;
mod instance_lock_warning;
mod item_name_request;
mod item_name_response;
mod item_request;
mod item_response;
mod item_text_request;
mod item_text_response;
mod name_request;
mod name_response;
mod npc_text_request;
mod page_text_request;
mod page_text_response;
mod time_request;
mod time_response;
mod ui_time_request;
mod ui_time_response;
