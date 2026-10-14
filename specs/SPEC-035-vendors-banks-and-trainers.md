# SPEC-035: Vendors, banks and trainers

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-034](SPEC-034-inventory-and-equipment.md). Numeric implementation order still applies.

## Goal

Cover inventory/trainer lists, buy/sell/buyback/repair, personal bank and training transaction payloads.

## Scope

Own the following 21 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x019E` | `CMSG_LIST_INVENTORY` | C→S | gt-layout |
| `0x019F` | `SMSG_LIST_INVENTORY` | S→C | gt-layout |
| `0x01A0` | `CMSG_SELL_ITEM` | C→S | gt-layout |
| `0x01A1` | `SMSG_SELL_ITEM` | S→C | gt-layout |
| `0x01A2` | `CMSG_BUY_ITEM` | C→S | gt-layout |
| `0x01A3` | `CMSG_BUY_ITEM_IN_SLOT` | C→S | gt-layout |
| `0x01A4` | `SMSG_BUY_ITEM` | S→C | gt-layout |
| `0x01B0` | `CMSG_TRAINER_LIST` | C→S | gt-layout |
| `0x01B1` | `SMSG_TRAINER_LIST` | S→C | gt-layout |
| `0x01B2` | `CMSG_TRAINER_BUY_SPELL` | C→S | gt-layout |
| `0x01B3` | `SMSG_TRAINER_BUY_SUCCEEDED` | S→C | gt-layout |
| `0x01B4` | `SMSG_TRAINER_BUY_FAILED` | S→C | gt-layout |
| `0x01B7` | `CMSG_BANKER_ACTIVATE` | C→S | gt-layout |
| `0x01B8` | `SMSG_SHOW_BANK` | S→C | gt-layout |
| `0x01B9` | `CMSG_BUY_BANK_SLOT` | C→S | gt-layout |
| `0x01BA` | `SMSG_BUY_BANK_SLOT_RESULT` | S→C | gt-layout |
| `0x0256` | `CMSG_AUCTION_SELL_ITEM` | C→S | gt-layout |
| `0x0282` | `CMSG_AUTOSTORE_BANK_ITEM` | C→S | gt-layout |
| `0x0283` | `CMSG_AUTOBANK_ITEM` | C→S | gt-layout |
| `0x0290` | `CMSG_BUYBACK_ITEM` | C→S | gt-layout |
| `0x02A8` | `CMSG_REPAIR_ITEM` | C→S | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- List records preserve full NPC GUID, count, slot/entry/display/availability/price/durability/stack/condition fields according to their Wrath shape; trainer list strings/counts and spell records are distinct.
- Result-selected buy/sell/training failures carry different metadata. Bank activation/slot purchase and auto-bank/store operations preserve bag-slot representations and empty/result forms.
- Money, quantity, spell IDs and signed availability sentinels use exact wire widths. Do not calculate prices, authorize bank use, check trainer eligibility or transfer inventory here.
- Inspect the assigned list/read/write helpers for count widths; no universal vendor-record structure may erase trainer or buy-in-slot differences.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze zero and multiple vendor/trainer entries, including an unlimited-availability sentinel, unequal prices and nonempty list text.
- Test all transaction result tails, bank bag sentinels, quantity overflow on encode and u32 money boundaries.
- Check buy versus buy-in-slot and auto-bank versus auto-store bytes independently, not only round trips through a shared implementation.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/NPCHandler.cpp`
- `src/server/game/Handlers/BankHandler.cpp`
- `src/server/game/Handlers/ItemHandler.cpp`
- `src/server/game/Server/Packets/BankPackets.cpp`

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

### `CMSG_LIST_INVENTORY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_list_inventory.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_LIST_INVENTORY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_list_inventory.wowm:39–46`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
vendor: Guid<u64>
amount_of_items: u8; count/length for items
items: ListInventoryItem[amount_of_items]
```

### `CMSG_SELL_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_sell_item.wowm:9–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_sell_item.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
vendor: Guid<u64>
item: Guid<u64>
amount: u32
```

### `SMSG_SELL_ITEM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_sell_item.wowm:48–54`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_sell_item.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
item: Guid<u64>
result: SellItemResult<u8; numeric catalog>
```

### `CMSG_BUY_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_buy_item.wowm:11–19`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_buy_item.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
vendor: Guid<u64>
item: Item
slot: u32
amount: u32
unknown1: u8
```

### `CMSG_BUY_ITEM_IN_SLOT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_buy_item_in_slot.wowm:11–21`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_buy_item_in_slot.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
vendor: Guid<u64>
item: Item
vendor_slot: u32
bag: Guid<u64>
bag_slot: u8
amount: u32
```

### `SMSG_BUY_ITEM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_buy_item.wowm:3–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
vendor_slot: u32
amount_for_sale: u32
amount_bought: u32
```

### `CMSG_TRAINER_LIST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_trainer_list.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_TRAINER_LIST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_trainer_list.wowm:28–36`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_trainer_list.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
trainer_type: u32
amount_of_spells: u32; count/length for spells
spells: TrainerSpell[amount_of_spells]
greeting: CString<NUL>
```

### `CMSG_TRAINER_BUY_SPELL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_trainer_buy_spell.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
id: Spell
```

### `SMSG_TRAINER_BUY_SUCCEEDED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_trainer_buy_succeeded.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
id: Spell
```

### `SMSG_TRAINER_BUY_FAILED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/spell/smsg_trainer_buy_failed.wowm:15–20`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
id: Spell
error: TrainingFailureReason<u32; numeric catalog>
```

### `CMSG_BANKER_ACTIVATE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_banker_activate.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_SHOW_BANK` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_show_bank.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `CMSG_BUY_BANK_SLOT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_buy_bank_slot.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_BUY_BANK_SLOT_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_buy_bank_slot_result.wowm:10–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: BuyBankSlotResult<u32; numeric catalog>
```

### `CMSG_AUCTION_SELL_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_sell_item.wowm:11–21`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_auction_sell_item.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
auctioneer: Guid<u64>
unknown1: u32
item: Guid<u64>
unknown2: u32
starting_bid: u32
buyout: u32
auction_duration_in_minutes: u32
```

### `CMSG_AUTOSTORE_BANK_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_autostore_bank_item.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
bag_index: u8
slot_index: u8
```

### `CMSG_AUTOBANK_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_autobank_item.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
bag_index: u8
slot_index: u8
```

### `CMSG_BUYBACK_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_buyback_item.wowm:43–48`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_buyback_item.rs`.

Attached source fixture cases: 2; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
slot: BuybackSlot<u32; numeric catalog>
```

### `CMSG_REPAIR_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_repair_item.wowm:8–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
npc: Guid<u64>
item: Guid<u64>
from_guild_bank: Bool<u8>
```
