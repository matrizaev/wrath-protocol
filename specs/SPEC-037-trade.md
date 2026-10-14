# SPEC-037: Trade messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-036](SPEC-036-loot-and-rolls.md). Numeric implementation order still applies.

## Goal

Cover trade invitations/control, money/item changes and all trade status/update result shapes.

## Scope

Own the following 12 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0116` | `CMSG_INITIATE_TRADE` | C→S | gt-layout |
| `0x0117` | `CMSG_BEGIN_TRADE` | C→S | gt-layout |
| `0x0118` | `CMSG_BUSY_TRADE` | C→S | gt-layout |
| `0x0119` | `CMSG_IGNORE_TRADE` | C→S | gt-layout |
| `0x011A` | `CMSG_ACCEPT_TRADE` | C→S | gt-layout |
| `0x011B` | `CMSG_UNACCEPT_TRADE` | C→S | gt-layout |
| `0x011C` | `CMSG_CANCEL_TRADE` | C→S | gt-layout |
| `0x011D` | `CMSG_SET_TRADE_ITEM` | C→S | gt-layout |
| `0x011E` | `CMSG_CLEAR_TRADE_ITEM` | C→S | gt-layout |
| `0x011F` | `CMSG_SET_TRADE_GOLD` | C→S | gt-layout |
| `0x0120` | `SMSG_TRADE_STATUS` | S→C | gt-layout |
| `0x0121` | `SMSG_TRADE_STATUS_EXTENDED` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Trade status selects partner GUID, slot/item information, currency/limit/error fields or an empty status-only tail. Resolve every admitted status value rather than assuming one constant reply length.
- Extended trade updates preserve trader identity, trade counters, fixed/variable item records, enchantment/socket/gift-creator fields and full GUIDs according to Wrath.
- Client accept/control requests can be opcode-only or carry a counter; derive this per opcode. No transaction state machine, item eligibility, funds check or exchange commit.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze each trade-status tail and an extended update with unequal items/enchants/currency; assert fixed slot count and record lengths.
- Test empty control requests, accept counters, high item GUID bytes and every truncated extended-record boundary.
- Do not infer codec success from successful application-level exchange logic.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/TradeHandler.cpp`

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

### `CMSG_INITIATE_TRADE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/trade/cmsg_initiate_trade.wowm:1–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `CMSG_BEGIN_TRADE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/trade/cmsg_begin_trade.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_BUSY_TRADE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/trade/cmsg_busy_trade.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_IGNORE_TRADE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/trade/cmsg_ignore_trade.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_ACCEPT_TRADE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/trade/cmsg_accept_trade.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown1: u32
```

### `CMSG_UNACCEPT_TRADE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/trade/cmsg_unaccept_trade.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_CANCEL_TRADE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/trade/cmsg_cancel_trade.wowm:2–4`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_SET_TRADE_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/trade/cmsg_set_trade_item.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
trade_slot: u8
bag: u8
slot: u8
```

### `CMSG_CLEAR_TRADE_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/trade/cmsg_clear_trade_item.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
trade_slot: u8
```

### `CMSG_SET_TRADE_GOLD` (C→S declaration)

Definition: `wow_message_parser/wowm/world/trade/cmsg_set_trade_gold.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
gold: Gold
```

### `SMSG_TRADE_STATUS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/trade/smsg_trade_status.wowm:283–302`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_trade_status.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
status: TradeStatus<u32; numeric catalog>
if selector(status; BEGIN_TRADE):
    unknown1: Guid<u64>
else if selector(status; CLOSE_WINDOW):
    inventory_result: InventoryResult<u32; numeric catalog>
    target_error: Bool<u8>
    item_limit_category_id: u32
else if selector(status; ONLY_CONJURED, NOT_ON_TAPLIST):
    slot: u8
```

### `SMSG_TRADE_STATUS_EXTENDED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/trade/smsg_trade_status_extended.wowm:61–80`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
self_player: Bool<u8>
trade_id: u32
trade_slot_count1: u32
trade_slot_count2: u32
money_in_trade: Gold
spell_on_lowest_slot: Spell
trade_slots: TradeSlot[7]
```
