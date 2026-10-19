# SPEC-034: Inventory, equipment and item services

Status: implementation complete; all 37 admitted message bodies have codecs and reviewed native/source contracts. Ten bodies first delivered under SPEC-070 have since been promoted through this canonical-owner review. Four rows are reviewed catalog-only/nonblocking. No full compatibility claim.

**Planning/evidence status:** reviewed evidence admits all 37 layouts and fixtures and closes four candidates as catalog-only/nonblocking.

Prerequisites: [SPEC-033](SPEC-033-spellbooks-talents-and-skills.md). Numeric implementation order still applies.

## Goal

Cover item use/read/open, slot operations, inventory failures, equipment sets, sockets, refunds and timed item metadata.

## Scope

Own the following 41 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction. `0x0059` remains
SPEC-034-owned but its codec resides in canonical `world::messages::query`,
reusing query's validated item-template representation.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0013` | `CMSG_CREATEITEM` | C→S | reviewed catalog-only / nonblocking; [bounded review](../../docs/evidence/spec-034-catalog-review.md) |
| `0x0057` | `CMSG_ITEM_QUERY_MULTIPLE` | C→S | reviewed catalog-only / nonblocking; [bounded review](../../docs/evidence/spec-034-catalog-review.md) |
| `0x0059` | `SMSG_ITEM_QUERY_MULTIPLE_RESPONSE` | S→C | native u8 count; each u32 item key selects missing or full item-template record; codec implemented |
| `0x00AB` | `CMSG_USE_ITEM` | C→S | native `SendCast` body: three u8s, spell u32, full GUID, glyph u32, flags, targets, bit-02 trajectory; codec implemented |
| `0x00AC` | `CMSG_OPEN_ITEM` | C→S | native sender; two raw u8 fields |
| `0x00AD` | `CMSG_READ_ITEM` | C→S | native sender; two raw u8 fields |
| `0x00AE` | `SMSG_READ_ITEM_OK` | S→C | native reader; full u64 GUID |
| `0x00AF` | `SMSG_READ_ITEM_FAILED` | S→C | pinned writers emit one full GUID (8 bytes); native reader's subsequent selector read aliases its datastore-pointer argument and does not establish another reliable field; GUID-only codec implemented; see [ORACLE-034-READ-ITEM-FAILED](../KNOWN-ORACLE-BUGS.md#oracle-034-read-item-failed-native-selector-read-aliases-pointer-argument) |
| `0x00B0` | `SMSG_ITEM_COOLDOWN` | S→C | native reader; full u64 GUID + u32 spell ID |
| `0x00B2` | `CMSG_DESTROY_ITEMS` | C→S | reviewed catalog-only / nonblocking; [bounded review](../../docs/evidence/spec-034-catalog-review.md) |
| `0x0106` | `CMSG_AUTOEQUIP_GROUND_ITEM` | C→S | reviewed catalog-only / nonblocking; [bounded review](../../docs/evidence/spec-034-catalog-review.md) |
| `0x0107` | `CMSG_AUTOSTORE_GROUND_ITEM` | C→S | native sender; full u64 GUID |
| `0x010A` | `CMSG_AUTOEQUIP_ITEM` | C→S | native body reviewed; two u8 fields |
| `0x010B` | `CMSG_AUTOSTORE_BAG_ITEM` | C→S | native body reviewed; three u8 fields |
| `0x010C` | `CMSG_SWAP_ITEM` | C→S | native body reviewed; four ordered u8 fields |
| `0x010D` | `CMSG_SWAP_INV_ITEM` | C→S | native body reviewed; destination/source u8 |
| `0x010E` | `CMSG_SPLIT_ITEM` | C→S | native body reviewed; u32 amount |
| `0x010F` | `CMSG_AUTOEQUIP_ITEM_SLOT` | C→S | native full u64 GUID + u8 slot |
| `0x0111` | `CMSG_DESTROYITEM` | C→S | native sender; six raw u8 fields |
| `0x0112` | `SMSG_INVENTORY_CHANGE_FAILURE` | S→C | native result-selected base and tails |
| `0x0113` | `SMSG_OPEN_CONTAINER` | S→C | native receiver; full u64 GUID |
| `0x0114` | `CMSG_INSPECT` | C→S | native sender; full u64 GUID |
| `0x0137` | `SMSG_EQUIPMENT_SET_SAVED` | S→C | native receiver; u32 index + packed GUID |
| `0x0166` | `SMSG_ITEM_PUSH_RESULT` | S→C | native fixed 45-byte body |
| `0x01A5` | `SMSG_BUY_FAILED` | S→C | native fixed 13-byte body |
| `0x01D3` | `CMSG_WRAP_ITEM` | C→S | native `CGPlayer_C__GiftWrap`: four ordered u8 fields; codec implemented |
| `0x01EA` | `SMSG_ITEM_TIME_UPDATE` | S→C | native receiver; full GUID + u32 duration |
| `0x01EB` | `SMSG_ITEM_ENCHANT_TIME_UPDATE` | S→C | native receiver; GUID + slot/duration + GUID |
| `0x0268` | `CMSG_SET_AMMO` | C→S | native u32 item ID; 4-byte codec implemented |
| `0x02B9` | `CMSG_SHOWING_HELM`, `CMSG_TOGGLE_HELM` | C→S | native show/hide senders each write one u8 (1/0); codec implemented; empty wow_messages declaration contradicted |
| `0x02BA` | `CMSG_SHOWING_CLOAK`, `CMSG_TOGGLE_CLOAK` | C→S | native show/hide senders each write one u8 (1/0); codec implemented; empty wow_messages declaration contradicted |
| `0x0347` | `CMSG_SOCKET_GEMS` | C→S | native `CGItemSocketInfo__Accept`: full item GUID + three full gem GUIDs; 32-byte codec implemented |
| `0x04B2` | `SMSG_ITEM_REFUND_INFO_RESPONSE` | S→C | native full GUID + three cost u32s + five item/amount pairs + two tail u32s; 68-byte codec implemented |
| `0x04B3` | `CMSG_ITEM_REFUND_INFO` | C→S | native `CGItem_C__RequestItemPurchaseData`: one full GUID; 8-byte codec implemented |
| `0x04B4` | `CMSG_ITEM_REFUND` | C→S | native `Script_ContainerRefundItemPurchase`: one full GUID; 8-byte codec implemented |
| `0x04B5` | `SMSG_ITEM_REFUND_RESULT` | S→C | native u32 result; zero selects three costs + five item/amount pairs; nonzero preserves raw code and has no tail; 64/12-byte codec implemented |
| `0x04BC` | `SMSG_EQUIPMENT_SET_LIST` | S→C | native count u32; packed set GUID, u32 index, bounded NUL names (128/256 wire bytes), exactly 19 packed equipment GUIDs; codec implemented |
| `0x04BD` | `CMSG_EQUIPMENT_SET_SAVE` | C→S | native packed set GUID, u32 index, two NUL strings, exactly 19 packed equipment GUIDs; codec implemented |
| `0x04D5` | `CMSG_EQUIPMENT_SET_USE` | C→S | native exactly 19 records of packed item GUID plus two raw u8 fields; codec implemented |
| `0x04D6` | `SMSG_EQUIPMENT_SET_USE_RESULT` | S→C | native one-byte raw result selector; codec implemented |
| `0x050B` | `SMSG_SOCKET_GEMS_RESULT` | S→C | native full GUID plus four u32 enchantment values; 24-byte codec implemented; wow_messages omits fourth value |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Bag/slot octets, item GUIDs, quantities and result-dependent failure fields have message-specific ordering. Inventory errors may append two item GUIDs and optional limit/level/category fields depending on the result.
- Use-item includes the complete cast/target payload, not only bag/slot/spell. Equipment-set lists/use/save records include the exact equipment count and ignore/sentinel GUID semantics.
- `CMSG_USE_ITEM` follows native `SendCast`: three u8s, spell u32, full item GUID, glyph u32, raw flags, shared targets, then bit-02-selected elevation/speed and movement-selector branches. Targets precede trajectory; nonzero movement selectors preserve raw values and add nested opcode u32, packed GUID and `MovementInfo`. Native sender's opcode is 00B7; nested opcode remains raw. AzerothCore reader agrees on prefix/order and consumes flags as bitmask; wow_messages' extra spell-index byte, enum-equality flag check and trajectory-before-targets order are contradicted. Base zero-target size is 24 bytes. See [native review and fixtures](../../docs/evidence/spec-034-native-review.md) and [item-use fixture matrix](../../tests/fixtures/spec_034/README.md).
- `CMSG_WRAP_ITEM` is four raw u8s in gift bag/slot then item bag/slot order. Native `CGPlayer_C__GiftWrap` constructs opcode `0x01D3`, emits exactly those four bytes and sends; both pinned declarations/readers agree. No inventory-position validation belongs in codec.
- `CMSG_TOGGLE_HELM` and `CMSG_TOGGLE_CLOAK` each carry one raw visibility u8: native hide/show senders emit 0/1. Both wow_messages declarations incorrectly specify empty bodies; AzerothCore readers consume one-byte bools. Codec retains raw octets instead of narrowing them to application booleans.
- `CMSG_SOCKET_GEMS` contains one full item GUID followed by exactly three full gem GUIDs, for 32 bytes. Native sender, wow_messages and AzerothCore agree; sender's no-gems suppression is UI behavior, not codec validation.
- `SMSG_EQUIPMENT_SET_LIST` has a u32 record count; each record is packed set GUID, u32 index, name and icon-name C strings bounded to 128/256 wire bytes including NUL, then exactly 19 packed equipment GUIDs. Native client reads maximum string widths 0x80/0x100; content limits are therefore 127/255 bytes. Native's ten-record UI loop limit is not a wire count cap. The pinned wow_messages layout omits index and uses full GUIDs; native and AzerothCore writer evidence controls.
- `CMSG_EQUIPMENT_SET_SAVE` has packed set GUID, u32 index, two raw NUL strings, and exactly 19 packed equipment GUIDs. Native writer imposes no name/icon byte cap; AzerothCore's UTF-8 and 16/100-byte checks are handler policy. The pinned wow_messages record uses full-width equipment GUIDs; native and AzerothCore reader evidence controls. Both save and list codecs preserve zero and raw-one GUID sentinels without interpreting slot policy.
- `CMSG_EQUIPMENT_SET_USE` is exactly 19 records, each packed item GUID plus raw source-bag and source-slot u8s; no count field. Preserve zero/one sentinel GUIDs and all octets. Pinned wow_messages generates 190 full-GUID bytes; native and AzerothCore establish packed representation.
- `SMSG_EQUIPMENT_SET_USE_RESULT` is one raw u8. Native branches on zero/nonzero and special-cases 4 for UI; codec retains any octet without application outcome mapping.
- `SMSG_SOCKET_GEMS_RESULT` contains full item GUID plus four raw u32 enchantment values (three socket slots and bonus enchantment in AzerothCore's writer), for 24 bytes. Native reads all four; pinned wow_messages' 20-byte three-value layout is incomplete. Preserve each value in order without gameplay validation. See [ORACLE-034-SOCKET-GEMS-RESULT](../KNOWN-ORACLE-BUGS.md#oracle-034-socket-gems-result-missing-fourth-enchantment-word).
- Socket/refund/wrap/enchant-time messages retain all Wrath item metadata, flags and amounts. Duplicate/nonexistent slots and account refund eligibility are application policy.
- Appearance helm/cloak aliases retain their numeric opcodes and field representation. Vendor/bank transaction messages are owned by SPEC-035; templates by SPEC-017.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [../CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.
Every implemented body must resolve through matching directional opcode
resolver; opposite-direction resolution must fail. The independent
`tests/fixtures/spec_010/catalog.tsv` must report matching codec status.

- Fixture matrix covers each inventory-error tail and bag sentinel, split/swap variants, equipment GUID ignore values, item-use zero/object-target, trajectory, movement and raw-selector branches, raw-u32 ammo ID, wrap-item's four ordered raw octets, both 0/1 visibility bodies, all four full-GUID fields in the socket request, four raw socket-result u32s, refund request/info request/info response/result branches, including unknown nonzero u32 status, and equipment-set empty/packed/max-width list strings, save fields, all 19 use records, result octets, and all four socket-result values. Twenty-seven additional reviewed bodies have exact fixtures under `tests/fixtures/spec_034/`.
- Use nonzero socket/refund arrays and high GUID bytes; assert equipment fixed count, item quantity widths and timestamp/duration units.
- Test unknown item IDs, representable but gameplay-invalid slot values, contradictory counts, truncation and excessive strings/sets.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[../COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/ItemHandler.cpp`
- `src/server/game/Server/Packets/ItemPackets.cpp`

Open row contracts: none. `SMSG_READ_ITEM_FAILED` (`0x00AF`) is implemented as a full-GUID body based on both pinned writers; the native reader's unreliable post-GUID selector read is documented in [ORACLE-034-READ-ITEM-FAILED](../KNOWN-ORACLE-BUGS.md#oracle-034-read-item-failed-native-selector-read-aliases-pointer-argument). The exact-EOF behavior of the native client remains unestablished. All other admitted layouts and the four catalog-only dispositions are documented in the per-row native/source and catalog dossiers.

The four closed catalog-only rows retain metadata and bounded findings in
[the catalog review](../../docs/evidence/spec-034-catalog-review.md).

The completed review compared pinned wow_messages declarations/codecs/tests and
AzerothCore readers/writers against native build-12340 paths for all 37 admitted
bodies, and reviewed all four catalog-only dispositions. The twenty-seven
additional body contracts, the ten SPEC-070 promotions, source gaps, exact
instruction traces and fixture IDs are recorded in the
[SPEC-034 native dossier](../../docs/evidence/spec-034-native-review.md) and
[catalog dossier](../../docs/evidence/spec-034-catalog-review.md). The `0x00AF`
GUID-only decision and native EOF limitation are recorded in ORACLE-034. Focused
and full local gate results are in [docs/bootstrap.md](../../docs/bootstrap.md);
fuzz infrastructure, hosted CI, packet captures and client execution remain
unavailable. No round-trip-only compatibility claim is made.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [../WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `CMSG_USE_ITEM` (C→S)

Definition: `wow_message_parser/wowm/world/item/cmsg_use_item.wowm:36–59`;
its extra spell-index and trajectory-first layout is contradicted by native
`SendCast` and AzerothCore's reader.

Rust codec/re-export: `src/world/messages/inventory/use_item/mod.rs`.
Independent synthetic fixtures and tests are linked from
[`tests/fixtures/spec_034/README.md`](../../tests/fixtures/spec_034/README.md).

```text
bag_index: u8
bag_slot: u8
cast_count: u8
spell_id: u32
item_guid: Guid<u64>
glyph_index: u32
cast_flags: raw u8
targets: SpellCastTargets
if cast_flags & 0x02 != 0:
    elevation: f32 bits
    speed: f32 bits
    movement_selector: raw u8
    if movement_selector != 0:
        opcode: raw u32
        mover: PackedGuid
        info: MovementInfo
```

### `CMSG_OPEN_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_open_item.wowm:3–8`.

Implemented codec: `src/world/messages/inventory/open_item/mod.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
bag_index: u8
slot: u8
```

### `CMSG_READ_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_read_item.wowm:3–8`.

Implemented codec: `src/world/messages/inventory/read_item/mod.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
bag_index: u8
slot: u8
```

### `SMSG_READ_ITEM_OK` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_read_item_ok.wowm:3–7`.

Implemented codec: `src/world/messages/inventory/read_item_ok/mod.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_READ_ITEM_FAILED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_read_item_failed.wowm:4–8`.

Implemented codec: `src/world/messages/inventory/read_item_failed/mod.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_ITEM_COOLDOWN` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_item_cooldown.wowm:3–8`.

Implemented codec: `src/world/messages/inventory/item_cooldown/mod.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
id: Spell
```

### `CMSG_AUTOEQUIP_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_autoequip_item.wowm:1–6`.

Implemented codec: `src/world/messages/inventory/auto_equip.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
source_bag: u8
source_slot: u8
```

Build-12340 `CGPlayer_C__AutoEquipCursorItem` writes two u8 fields;
AzerothCore `WorldPackets::Item::AutoEquipItem::Read`,
`ItemPackets.cpp:49–53`, reads the same order and widths. Matches pinned
wow_messages. See [SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `CMSG_AUTOSTORE_BAG_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_autostore_bag_item.wowm:3–9`.

Implemented codec: `src/world/messages/inventory/auto_store_bag.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
source_bag: u8
source_slot: u8
destination_bag: u8
```

Build-12340 `CGPlayer_C__AutoStoreItemInBag` writes three u8 fields;
AzerothCore `WorldPackets::Item::AutoStoreBagItem::Read`,
`ItemPackets.cpp:108–113`, reads the same layout. Matches pinned wow_messages.
The unrelated `OnGuildEvent` literal candidate is not this packet sender. See
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `CMSG_SWAP_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_swap_item.wowm:3–10`.

Implemented codec: `src/world/messages/inventory/swap_item.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
destination_bag: u8
destionation_slot: u8
source_bag: u8
source_slot: u8
```

`CGPlayer_C__SwapItems` has a distinct native `0x010C` branch that emits four
byte values. AzerothCore `WorldPackets::Item::SwapItem::Read`,
`ItemPackets.cpp:41–47`, reads the same four-byte field sequence. Matches pinned
wow_messages. See [SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `CMSG_SWAP_INV_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_swap_inv_item.wowm:15–20`.

Rust codec/re-export: `src/world/messages/inventory/swap_inventory_item.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
destination_slot: ItemSlot<u8; numeric catalog>
source_slot: ItemSlot<u8; numeric catalog>
```

`CGPlayer_C__SwapItems` has a distinct native `0x010D` branch that emits two
byte values. AzerothCore `WorldPackets::Item::SwapInventoryItem::Read`,
`ItemPackets.cpp:29–33`, reads destination then source slot. Matches pinned
wow_messages 3.3.5 declaration. See
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `CMSG_SPLIT_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_split_item.wowm:13–23`.

Rust codec/re-export: `src/world/messages/inventory/split_item.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
source_bag: u8
source_slot: u8
destination_bag: u8
destination_slot: u8
amount: u32
```

Build-12340 `CGPlayer_C__SplitItem` sends four u8 bag/slot fields followed by
u32 amount; AzerothCore `WorldPackets::Item::SplitItem::Read`,
`ItemPackets.cpp:20–27`, reads same order and widths. The client sender's
1..255 count check is caller behavior, not a codec validity bound. See
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `CMSG_AUTOEQUIP_ITEM_SLOT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_autoequip_item_slot.wowm:1–6`.

Implemented codec: `src/world/messages/inventory/auto_equip_to_slot.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
destination_slot: u8
```

`CGPlayer_C__AutoEquipItemToSlot` sends opcode selector followed by full u64
item GUID and u8 destination slot. AzerothCore
`WorldPackets::Item::AutoEquipItemSlot::Read`, `ItemPackets.cpp:35–39`,
reads same fields. An earlier `0x010F` literal in that function signals a
FrameScript event, not packet data. See
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `CMSG_DESTROYITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_destroyitem.wowm:3–12`.

Implemented codec: `src/world/messages/inventory/destroy_item.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
bag: u8
slot: u8
amount: u8
unknown1: u8
unknown2: u8
unknown3: u8
```

Build-12340 `Script_DeleteCursorItem` writes a six-byte body as two u8 calls
and one little-endian u32 call; AzerothCore `DestroyItem::Read`,
`ItemPackets.cpp:55–63`, reads six u8 fields, matching wow_messages. Treat the
final four bytes as the four declared raw bytes; native helper grouping does not
make them one semantic u32. See [SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `SMSG_INVENTORY_CHANGE_FAILURE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_inventory_change_failure.wowm:17–31`.

Rust codec/re-export: `src/world/messages/inventory/inventory_failure.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: InventoryResult<u8; numeric catalog>
if selector(result; CANT_EQUIP_LEVEL_I, CANT_EQUIP_SKILL, ITEM_DOESNT_GO_TO_SLOT, BAG_FULL, NONEMPTY_BAG_OVER_OTHER_BAG, CANT_TRADE_EQUIP_BAGS, ONLY_AMMO_CAN_GO_HERE, NO_REQUIRED_PROFICIENCY, NO_EQUIPMENT_SLOT_AVAILABLE, YOU_CAN_NEVER_USE_THAT_ITEM, YOU_CAN_NEVER_USE_THAT_ITEM2, NO_EQUIPMENT_SLOT_AVAILABLE2, CANT_EQUIP_WITH_TWOHANDED, CANT_DUAL_WIELD, ITEM_DOESNT_GO_INTO_BAG, ITEM_DOESNT_GO_INTO_BAG2, CANT_CARRY_MORE_OF_THIS, NO_EQUIPMENT_SLOT_AVAILABLE3, ITEM_CANT_STACK, ITEM_CANT_BE_EQUIPPED, ITEMS_CANT_BE_SWAPPED, SLOT_IS_EMPTY, ITEM_NOT_FOUND, CANT_DROP_SOULBOUND, OUT_OF_RANGE, TRIED_TO_SPLIT_MORE_THAN_COUNT, COULDNT_SPLIT_ITEMS, MISSING_REAGENT, NOT_ENOUGH_MONEY, NOT_A_BAG, CAN_ONLY_DO_WITH_EMPTY_BAGS, DONT_OWN_THAT_ITEM, CAN_EQUIP_ONLY1_QUIVER, MUST_PURCHASE_THAT_BAG_SLOT, TOO_FAR_AWAY_FROM_BANK, ITEM_LOCKED, YOU_ARE_STUNNED, YOU_ARE_DEAD, CANT_DO_RIGHT_NOW, INT_BAG_ERROR, CAN_EQUIP_ONLY1_BOLT, CAN_EQUIP_ONLY1_AMMOPOUCH, STACKABLE_CANT_BE_WRAPPED, EQUIPPED_CANT_BE_WRAPPED, WRAPPED_CANT_BE_WRAPPED, BOUND_CANT_BE_WRAPPED, UNIQUE_CANT_BE_WRAPPED, BAGS_CANT_BE_WRAPPED, ALREADY_LOOTED, INVENTORY_FULL, BANK_FULL, ITEM_IS_CURRENTLY_SOLD_OUT, BAG_FULL3, ITEM_NOT_FOUND2, ITEM_CANT_STACK2, BAG_FULL4, ITEM_SOLD_OUT, OBJECT_IS_BUSY, NONE, NOT_IN_COMBAT, NOT_WHILE_DISARMED, BAG_FULL6, CANT_EQUIP_RANK, CANT_EQUIP_REPUTATION, TOO_MANY_SPECIAL_BAGS, LOOT_CANT_LOOT_THAT_NOW, ITEM_UNIQUE_EQUIPABLE, VENDOR_MISSING_TURNINS, NOT_ENOUGH_HONOR_POINTS, NOT_ENOUGH_ARENA_POINTS, ITEM_MAX_COUNT_SOCKETED, MAIL_BOUND_ITEM, NO_SPLIT_WHILE_PROSPECTING, ITEM_MAX_COUNT_EQUIPPED_SOCKETED, ITEM_UNIQUE_EQUIPPABLE_SOCKETED, TOO_MUCH_GOLD, NOT_DURING_ARENA_MATCH, CANNOT_TRADE_THAT, PERSONAL_ARENA_RATING_TOO_LOW, EVENT_AUTOEQUIP_BIND_CONFIRM, ARTEFACTS_ONLY_FOR_OWN_CHARACTERS, ITEM_MAX_LIMIT_CATEGORY_COUNT_EXCEEDED, ITEM_MAX_LIMIT_CATEGORY_SOCKETED_EXCEEDED, SCALING_STAT_ITEM_LEVEL_EXCEEDED, PURCHASE_LEVEL_TOO_LOW, CANT_EQUIP_NEED_TALENT, ITEM_MAX_LIMIT_CATEGORY_EQUIPPED_EXCEEDED):
    item1: Guid<u64>
    item2: Guid<u64>
    bag_type_subclass: u8
if selector(result; CANT_EQUIP_LEVEL_I):
    required_level: Level32
```

Native `OnPlayerEvent` and AzerothCore `Player::SendEquipError`,
`PlayerStorage.cpp:4098–4129`, add selector-dependent layouts omitted by pinned
wow_messages: results 1 and 87 append u32 required level; result 81 appends full
GUID, u32 slot, full GUID; results 84, 85, and 89 append u32 category. Every
nonzero result starts with two full GUIDs and u8 bag subclass; result zero has
only its u8. See `ORACLE-034-INVENTORY-CHANGE-FAILURE` and
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `CMSG_INSPECT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_inspect.wowm:3–7`.

Implemented codec: `src/world/messages/inventory/inspect/mod.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_ITEM_PUSH_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_item_push_result.wowm:69–86`.

Implemented codec: `src/world/messages/inventory/item_push_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
source: NewItemSource<u32; numeric catalog>
creation_type: NewItemCreationType<u32; numeric catalog>
alert_chat: NewItemChatAlert<u32; numeric catalog>
bag_slot: u8
item_slot: u32
item: Item
item_suffix_factor: u32
item_random_property_id: u32
item_count: u32
item_count_in_inventory: u32
```

Native `OnPlayerEvent` reads full GUID, three u32 fields, u8 bag slot, then six
u32 item/count fields. AzerothCore `Player::SendNewItem`,
`PlayerStorage.cpp:4828–4839`, writes same 45-byte body; matches pinned
wow_messages.

### `SMSG_BUY_FAILED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_buy_failed.wowm:16–21`.

Implemented codec: `src/world/messages/inventory/buy_failure.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
item: Item
result: BuyResult<u8; numeric catalog>
```

Native `OnVendorEvent` routes opcode `0x01A5` to
`CGPlayer_C__OnBuyFailed`, which reads u64 GUID, u32 item, and u8 result; no
optional u32. AzerothCore `Player::SendBuyError`, `PlayerStorage.cpp:4141–4150`,
writes that 13-byte body when `param == 0`; its generic helper can insert a u32
for `param > 0`, but reviewed call sites pass zero. Treat that extra value as an
emulator extension, not build-12340 layout. Matches wow_messages declaration.
See [SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `CMSG_WRAP_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_wrap_item.wowm:3–10`.

Implemented codec: `src/world/messages/inventory/wrap_item/mod.rs`.
Native sender `CGPlayer_C__GiftWrap` (`0x006DCF20..0x006DD053`) emits opcode
`0x01D3`, then four u8s in this order. AzerothCore `ItemPackets.cpp::WrapItem::Read`
corroborates the fields. Local synthetic fixture:
`S034-01D3-CS-WRAP-FOUR-RAW-BAG-SLOT-OCTETS`.

```text
gift_bag_index: u8
gift_slot: u8
item_bag_index: u8
item_slot: u8
```

### `SMSG_ITEM_TIME_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_item_time_update.wowm:3–8`.

Implemented codec: `src/world/messages/inventory/item_time_update/mod.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
duration: u32
```

### `SMSG_ITEM_ENCHANT_TIME_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_item_enchant_time_update.wowm:3–11`.

Implemented codec: `src/world/messages/inventory/enchant_time_update/mod.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Guid<u64>
slot: u32
duration: u32
player: Guid<u64>
```

### `CMSG_SET_AMMO` (C→S)

Definition: `wow_message_parser/wowm/world/item/cmsg_set_ammo.wowm:3–7`.

Implemented codec: `src/world/messages/inventory/set_ammo/mod.rs`.
Native `CGPlayer_C__AutoEquipCursorItem` (`0x006DFC40..0x006DFED6`) sends
opcode `0x0268` with one u32 item value. The pinned shared Rust codec and
AzerothCore reader agree on the four-byte raw `Item` ID. Fixture
`S034-0268-CS-SET-AMMO-RAW-ITEM-ID` is synthetic, not a capture.

```text
item_id: u32
```

### `CMSG_TOGGLE_HELM` / `CMSG_SHOWING_HELM` (C→S)

Definition: `wow_message_parser/wowm/world/item/cmsg_toggle_helm.wowm:3–5`;
pinned declaration is empty and contradicted by native senders.

Implemented codec: `src/world/messages/inventory/toggle_helm/mod.rs`.
Native `CGPlayer_C__HideHelm` and `CGPlayer_C__ShowHelm` send opcode `0x02B9`
with one u8, 0/1. AzerothCore's `ShowingHelm::Read` consumes one bool byte.
Local synthetic literals `S034-02B9-CS-HELM-HIDE` and
`S034-02B9-CS-HELM-SHOW` test exact bytes and boundaries.

```text
show_helm: raw u8
```

### `CMSG_TOGGLE_CLOAK` / `CMSG_SHOWING_CLOAK` (C→S)

Definition: `wow_message_parser/wowm/world/item/cmsg_toggle_cloak.wowm:3–4`;
pinned declaration is empty and contradicted by native senders.

Implemented codec: `src/world/messages/inventory/toggle_cloak/mod.rs`.
Native `CGPlayer_C__HideCloak` and `CGPlayer_C__ShowCloak` send opcode `0x02BA`
with one u8, 0/1. AzerothCore's `ShowingCloak::Read` consumes one bool byte.
Local synthetic literals `S034-02BA-CS-CLOAK-HIDE` and
`S034-02BA-CS-CLOAK-SHOW` test exact bytes and boundaries.

```text
show_cloak: raw u8
```

### `CMSG_SOCKET_GEMS` (C→S)

Definition: `wow_message_parser/wowm/world/item/cmsg_socket_gems.wowm:1–6`.

Implemented codec: `src/world/messages/inventory/socket_gems/mod.rs`.
Native `CGItemSocketInfo__Accept` (`0x005C4FF0..0x005C50DC`) writes one full
item GUID and three full gem GUIDs, 32 bytes. AzerothCore `SocketGems::Read`
uses the same fixed `MAX_GEM_SOCKETS` array; wow_messages declares `Guid[3]`.
Fixture `S034-0347-CS-SOCKET-GEMS-FOUR-FULL-GUIDS` covers exact field order.
Native UI suppression when no gems are selected is not a wire constraint.

```text
item_guid: Guid<u64>
gem_guids: Guid<u64>[3]
```

### `SMSG_ITEM_REFUND_INFO_RESPONSE` (S→C)

Definition: `wow_message_parser/wowm/world/item/smsg_item_refund_info_response.wowm:8–19`.

Implemented codec: `src/world/messages/inventory/item_refund_info_response/mod.rs`.
Native `OnVendorEvent` dispatches `0x04B2` to `0x006D1650`, which reads the
full GUID, three u32 cost words, five item-ID/amount pairs, and two trailing
u32 words. wow_messages and AzerothCore `Player::SendRefundInfo` agree with
this fixed 68-byte layout. Fixture `S034-04B2-SC-REFUND-INFO-FIVE-ITEM-PAIRS`
uses distinct values for every field; it is synthetic, not a capture.

```text
item_guid: Guid<u64>
money_cost: u32
honor_point_cost: u32
arena_point_cost: u32
extra_items: { item_id: u32, amount: u32 }[5]
unknown1: u32
time_since_loss: u32
```

### `CMSG_ITEM_REFUND_INFO` (C→S)

Definition: `wow_message_parser/wowm/world/item/cmsg_item_refund_info.wowm:1–5`.

Implemented codec: `src/world/messages/inventory/item_refund_info/mod.rs`.
Native `CGItem_C__RequestItemPurchaseData` (`0x007089E0..0x00708AB0`)
writes opcode `0x04B3`, one full item GUID, and sends the body. wow_messages and
AzerothCore `ItemRefundInfo::Read` agree on the eight-byte GUID; fixture
`S034-04B3-CS-REFUND-INFO-REQUEST-FULL-GUID` is synthetic, not a capture.

```text
item_guid: Guid<u64>
```

### `CMSG_ITEM_REFUND` (C→S)

Definition: `wow_message_parser/wowm/world/item/cmsg_item_refund.wowm:1–5`.

Implemented codec: `src/world/messages/inventory/item_refund/mod.rs`.
Native `Script_ContainerRefundItemPurchase` (`0x005D91B0..0x005D92F2`)
writes opcode `0x04B4` and one full item GUID before sending. wow_messages and
AzerothCore `ItemRefund::Read` agree on the eight-byte GUID; fixture
`S034-04B4-CS-ITEM-REFUND-FULL-GUID` is synthetic, not a capture.

```text
item_guid: Guid<u64>
```

### `SMSG_ITEM_REFUND_RESULT` (S→C)

Definition: `wow_message_parser/wowm/world/item/smsg_item_refund_result.wowm:8–19`.

Implemented codec: `src/world/messages/inventory/item_refund_result/mod.rs`.
Native `OnVendorEvent` routes `0x04B5` to `0x006D9B40`, which reads a full
GUID then u32 result. Zero reads three u32 costs plus five item/amount pairs
(64 bytes total); any nonzero result has no tail (12 bytes total). AzerothCore
writes the same u32 layout. The pinned wow_messages u8 enum is incorrect; see
[ORACLE-034-REFUND-RESULT-WIDTH](../KNOWN-ORACLE-BUGS.md#oracle-034-refund-result-width-enum-declaration-narrows-native-u32).

```text
item_guid: Guid<u64>
result: u32
if result == 0:
    money_cost: u32
    honor_point_cost: u32
    arena_point_cost: u32
    extra_items: { item_id: u32, amount: u32 }[5]
```

### `SMSG_EQUIPMENT_SET_LIST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_equipment_set_list.wowm:10–15`.

Rust codec/re-export: `src/world/messages/inventory/equipment_set_list/mod.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_equipment_sets: u32; count/length for equipment_sets
equipment_sets: EquipmentSetListItem[amount_of_equipment_sets]
```

### `CMSG_EQUIPMENT_SET_SAVE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_equipment_set_save.wowm:1–9`.

Rust codec/re-export: `src/world/messages/inventory/equipment_set_save/mod.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
index: u32
name: CString<NUL>
icon_name: CString<NUL>
equipment: Guid<u64>[19]
```

### `CMSG_EQUIPMENT_SET_USE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_equipment_set_use.wowm:9–13`.

Rust codec/re-export: `src/world/messages/inventory/equipment_set_use/mod.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
sets: EquipmentSet[19]
```

### `SMSG_EQUIPMENT_SET_USE_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_equipment_set_use_result.wowm:1–5`.

Rust codec/re-export: `src/world/messages/inventory/equipment_set_use_result/mod.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: u8
```

### `SMSG_SOCKET_GEMS_RESULT` (S→C; native correction controls)

Pinned wow_messages `wow_message_parser/wowm/world/item/smsg_socket_gems_result.wowm:1–6` and generated `wow_world_messages/src/world/wrath/smsg_socket_gems_result.rs` declare a 20-byte body with three u32 values. Native `OnItemEvent` reads four u32s after the full GUID; AzerothCore `Item::SendUpdateSockets` writes slots 2 through 5 inclusive. The source layout omits the fourth enchantment word; see [ORACLE-034-SOCKET-GEMS-RESULT](../KNOWN-ORACLE-BUGS.md#oracle-034-socket-gems-result-missing-fourth-enchantment-word).

Rust codec/re-export: `src/world/messages/inventory/socket_gems_result/mod.rs`, `SmsgSocketGemsResult`.

Independent synthetic literal: `S034-050B-SC-SOCKET-RESULT-FOUR-ENCHANTMENTS` in [`tests/fixtures/spec_034/README.md`](../../tests/fixtures/spec_034/README.md); not a capture.

```text
item_guid: Guid<u64>
enchantments: u32[4]
```
