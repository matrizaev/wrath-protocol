# SPEC-017: Queries and template responses

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-009](implemented/SPEC-009-wire-primitives-and-bounds.md), [SPEC-010](implemented/SPEC-010-world-opcode-catalogs.md), [SPEC-011](implemented/SPEC-011-world-framing.md). Numeric implementation order still applies.

## Goal

Cover assigned name, creature, gameobject, item, page, quest, corpse, time and other query payloads and responses.

## Scope

Own the following 33 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0004` | `CMSG_QUERY_OBJECT_POSITION` | C→S | catalog-only |
| `0x0005` | `SMSG_QUERY_OBJECT_POSITION` | S→C | catalog-only |
| `0x0006` | `CMSG_QUERY_OBJECT_ROTATION` | C→S | catalog-only |
| `0x0007` | `SMSG_QUERY_OBJECT_ROTATION` | S→C | catalog-only |
| `0x0050` | `CMSG_NAME_QUERY` | C→S | gt-layout |
| `0x0051` | `SMSG_NAME_QUERY_RESPONSE` | S→C | gt-layout |
| `0x0056` | `CMSG_ITEM_QUERY_SINGLE` | C→S | gt-layout |
| `0x0058` | `SMSG_ITEM_QUERY_SINGLE_RESPONSE` | S→C | gt-layout |
| `0x005A` | `CMSG_PAGE_TEXT_QUERY` | C→S | gt-layout |
| `0x005B` | `SMSG_PAGE_TEXT_QUERY_RESPONSE` | S→C | gt-layout |
| `0x005E` | `CMSG_GAMEOBJECT_QUERY` | C→S | gt-layout |
| `0x005F` | `SMSG_GAMEOBJECT_QUERY_RESPONSE` | S→C | gt-layout |
| `0x0060` | `CMSG_CREATURE_QUERY` | C→S | gt-layout |
| `0x0061` | `SMSG_CREATURE_QUERY_RESPONSE` | S→C | gt-layout |
| `0x0115` | `SMSG_INSPECT_RESULTS_UPDATE` | S→C | catalog-only |
| `0x0147` | `SMSG_INSTANCE_LOCK_WARNING_QUERY` | S→C | gt-layout |
| `0x017F` | `CMSG_NPC_TEXT_QUERY` | C→S | gt-layout |
| `0x01CE` | `CMSG_QUERY_TIME` | C→S | gt-layout |
| `0x01CF` | `SMSG_QUERY_TIME_RESPONSE` | S→C | gt-layout |
| `0x0216` | `MSG_CORPSE_QUERY` | C↔S | gt-layout; MSG review |
| `0x0243` | `CMSG_ITEM_TEXT_QUERY` | C→S | gt-layout |
| `0x0244` | `SMSG_ITEM_TEXT_QUERY_RESPONSE` | S→C | gt-layout |
| `0x02C4` | `CMSG_ITEM_NAME_QUERY` | C→S | gt-layout |
| `0x02C5` | `SMSG_ITEM_NAME_QUERY_RESPONSE` | S→C | gt-layout |
| `0x02E2` | `CMSG_AREA_SPIRIT_HEALER_QUERY` | C→S | gt-layout |
| `0x04A0` | `CMSG_SERVER_INFO_QUERY` | C→S | catalog-only |
| `0x04A1` | `SMSG_SERVER_INFO_RESPONSE` | S→C | catalog-only |
| `0x04B6` | `CMSG_CORPSE_MAP_POSITION_QUERY` | C→S | gt-layout |
| `0x04B7` | `SMSG_CORPSE_MAP_POSITION_QUERY_RESPONSE` | S→C | gt-layout |
| `0x04F4` | `CMSG_SERVERINFO` | C→S | catalog-only |
| `0x04F5` | `SMSG_SERVERINFO` | S→C | catalog-only |
| `0x04F6` | `CMSG_WORLD_STATE_UI_TIMER_UPDATE` | C→S | gt-layout |
| `0x04F7` | `SMSG_WORLD_STATE_UI_TIMER_UPDATE` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Each response has its own not-found marker or conditional tail. High-bit ID sentinels, packed versus full GUIDs, localized strings, and fixed repeated fields must be field-table facts, not a generic found boolean inferred from object presence.
- Item/creature/gameobject/quest templates retain all Wrath stat, resistance, spell, socket, duration, model, flag, and localized-name fields in wire order. Do not import shorter vanilla/TBC tails.
- NUL strings and explicit-length strings are distinct; preserve integer IDs without requiring corresponding DBC rows. Query success does not establish application content validity.
- Catalog-only multiple-query/object-position/server-info forms require evidence for count, terminators and response shape before coding. Shared structures are listed in WIRE-TYPES.md.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze found/not-found fixtures for every response family, including a high-bit missing-entry marker and an empty but present string.
- Use full nonzero template tails to catch omitted Wrath fields; test each fixed array's exact element count and every count/string truncation.
- Named regressions cover signed sentinels carried in unsigned words, packed/full GUID differences, localized string slots, and trailing-data rejection.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/QueryHandler.cpp`
- `src/server/game/Server/Packets/QueryPackets.cpp`

Blocking rows (9):

- `0x0004` `CMSG_QUERY_OBJECT_POSITION` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0005` `SMSG_QUERY_OBJECT_POSITION` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0006` `CMSG_QUERY_OBJECT_ROTATION` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0007` `SMSG_QUERY_OBJECT_ROTATION` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0115` `SMSG_INSPECT_RESULTS_UPDATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04A0` `CMSG_SERVER_INFO_QUERY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04A1` `SMSG_SERVER_INFO_RESPONSE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04F4` `CMSG_SERVERINFO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04F5` `SMSG_SERVERINFO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `CMSG_NAME_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_name_query.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_NAME_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_name_query_response.wowm:39–56`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_name_query_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
early_terminate: u8; reference constant 0
character_name: CString<NUL>
realm_name: CString<NUL>
race: Race<u8; numeric catalog>
gender: Gender<u8; numeric catalog>
class: Class<u8; numeric catalog>
has_declined_names: DeclinedNames<u8; numeric catalog>
if selector(has_declined_names; YES):
    declined_names: CString<NUL>[5]
```

### `CMSG_ITEM_QUERY_SINGLE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_item_query_single.wowm:8–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Item
```

### `SMSG_ITEM_QUERY_SINGLE_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_item_query_single_response.wowm:836–922`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_item_query_single_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Item
optional tail found (review presence selector):
    class_and_sub_class: ItemClassAndSubClass<u64; numeric catalog>
    sound_override_sub_class: u32
    name1: CString<NUL>
    name2: CString<NUL>
    name3: CString<NUL>
    name4: CString<NUL>
    display_id: u32
    quality: ItemQuality<u32; numeric catalog>
    flags: ItemFlag<u32; mask>
    flags2: ItemFlag2<u32; mask>
    buy_price: Gold
    sell_price: Gold
    inventory_type: InventoryType<u32; numeric catalog>
    allowed_class: AllowedClass<u32; mask>
    allowed_race: AllowedRace<u32; mask>
    item_level: u32
    required_level: Level32
    required_skill: Skill<u32; numeric catalog>
    required_skill_rank: u32
    required_spell: Spell
    required_honor_rank: u32
    required_city_rank: u32
    required_faction: Faction<u32; numeric catalog>
    required_faction_rank: u32
    max_count: u32
    stackable: u32
    container_slots: u32
    amount_of_stats: u32; count/length for stats
    stats: ItemStat[amount_of_stats]
    scaling_stats_entry: u32
    scaling_stats_flag: u32
    damages: ItemDamageType[2]
    armor: i32
    holy_resistance: i32
    fire_resistance: i32
    nature_resistance: i32
    frost_resistance: i32
    shadow_resistance: i32
    arcane_resistance: i32
    delay: u32
    ammo_type: u32
    ranged_range_modification: f32 bits
    spells: ItemSpells[5]
    bonding: Bonding<u32; numeric catalog>
    description: CString<NUL>
    page_text: u32
    language: Language<u32; numeric catalog>
    page_text_material: PageTextMaterial<u32; numeric catalog>
    start_quest: u32
    lock_id: u32
    material: u32
    sheathe_type: SheatheType<u32; numeric catalog>
    random_property: u32
    random_suffix: u32
    block: u32
    item_set: ItemSet<u32; numeric catalog>
    max_durability: u32
    area: Area<u32; numeric catalog>
    map: Map<u32; numeric catalog>
    bag_family: BagFamily<u32; mask>
    totem_category: u32
    sockets: ItemSocket[3]
    socket_bonus: u32
    gem_properties: u32
    required_disenchant_skill: u32
    armor_damage_modifier: f32 bits
    duration: Seconds
    item_limit_category: u32
    holiday_id: u32
```

### `CMSG_PAGE_TEXT_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_page_text_query.wowm:7–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
page_id: u32
guid: Guid<u64>
```

### `SMSG_PAGE_TEXT_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_page_text_query_response.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
page_id: u32
text: CString<NUL>
next_page_id: u32
```

### `CMSG_GAMEOBJECT_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_gameobject_query.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
entry_id: u32
guid: Guid<u64>
```

### `SMSG_GAMEOBJECT_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_gameobject_query_response.wowm:38–57`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_gameobject_query_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
entry_id: u32
optional tail found (review presence selector):
    info_type: u32
    display_id: u32
    name1: CString<NUL>
    name2: CString<NUL>
    name3: CString<NUL>
    name4: CString<NUL>
    icon_name: CString<NUL>
    cast_bar_caption: CString<NUL>
    unknown: CString<NUL>
    raw_data: u32[6]
    gameobject_size: f32 bits
    gameobject_quest_items: u32[6]
```

### `CMSG_CREATURE_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_creature_query.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
creature: u32
guid: Guid<u64>
```

### `SMSG_CREATURE_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_creature_query_response.wowm:61–92`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_creature_query_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
creature_entry: u32
optional tail found (review presence selector):
    name1: CString<NUL>
    name2: CString<NUL>
    name3: CString<NUL>
    name4: CString<NUL>
    sub_name: CString<NUL>
    description: CString<NUL>
    type_flags: u32
    creature_type: u32
    creature_family: CreatureFamily<u32; numeric catalog>
    creature_rank: u32
    kill_credit1: u32
    kill_credit2: u32
    display_ids: u32[4]
    health_multiplier: f32 bits
    mana_multiplier: f32 bits
    racial_leader: u8
    quest_items: u32[6]
    movement_id: u32
```

### `SMSG_INSTANCE_LOCK_WARNING_QUERY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_instance_lock_warning_query.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_instance_lock_warning_query.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
time: Milliseconds
encounter_mask: u32
unknown: u8
```

### `CMSG_NPC_TEXT_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_npc_text_query.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
text_id: u32
guid: Guid<u64>
```

### `CMSG_QUERY_TIME` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_query_time.wowm:5–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_QUERY_TIME_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_query_time_response.wowm:22–29`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
time: u32
time_until_daily_quest_reset: u32
```

### `MSG_CORPSE_QUERY_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/msg_corpse_query_client.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `MSG_CORPSE_QUERY_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/msg_corpse_query_server.wowm:19–29`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_corpse_query_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: CorpseQueryResult<u8; numeric catalog>
if selector(result; FOUND):
    map: Map<u32; numeric catalog>
    position: Vector3d
    corpse_map: Map<u32; numeric catalog>
unknown: u32
```

### `CMSG_ITEM_TEXT_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_item_text_query.wowm:11–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_item_text_query.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Guid<u64>
```

### `SMSG_ITEM_TEXT_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_item_text_query_response.wowm:16–24`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_item_text_query_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
query: ItemTextQuery<u8; numeric catalog>
if selector(query; HAS_TEXT):
    item: Guid<u64>
    text: CString<NUL>
```

### `CMSG_ITEM_NAME_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_item_name_query.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Item
guid: Guid<u64>
```

### `SMSG_ITEM_NAME_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_item_name_query_response.wowm:8–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Item
item_name: CString<NUL>
inventory_type: InventoryType<u8; numeric catalog>
```

### `CMSG_AREA_SPIRIT_HEALER_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_area_spirit_healer_query.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `CMSG_CORPSE_MAP_POSITION_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_corpse_map_position_query.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_corpse_map_position_query.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown: u32
```

### `SMSG_CORPSE_MAP_POSITION_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_corpse_map_position_query_response.wowm:2–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_corpse_map_position_query_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown1: f32 bits
unknown2: f32 bits
unknown3: f32 bits
unknown4: f32 bits
```

### `CMSG_WORLD_STATE_UI_TIMER_UPDATE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_world_state_ui_timer_update.wowm:3–4`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_world_state_ui_timer_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_WORLD_STATE_UI_TIMER_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_world_state_ui_timer_update.wowm:3–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_world_state_ui_timer_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
time: u32
```
