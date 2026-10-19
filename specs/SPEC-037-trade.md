# SPEC-037: Trade messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-036](implemented/SPEC-036-loot-and-rolls.md). Numeric implementation order still applies.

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

- Trade status is a u32 layout selector. Status 1 adds full GUID (12 body bytes); status 2 OPEN_WINDOW adds u32 trade ID (**8 body bytes**, not the defective reference's 4); status 12 CLOSE_WINDOW adds raw u32 inventory result, raw u8 target-error and u32 category (13); statuses 22/23 add raw u8 slot (5); remaining known statuses 0..23 have no tail (4). Unsupported status errors retain all 32 bits. See [ORACLE-037](KNOWN-ORACLE-BUGS.md#oracle-037-open-window-tail-and-close-result-width).
- CLOSE_WINDOW inventory result is not a layout selector. Preserve its full u32 and target-error octet, including noncanonical values; do not use the reference's `as u8` conversion or its Bool helper, which panics on non-0/1 octets. Trade-ID matching and slot/content eligibility remain caller policy.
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

- Exercise every reviewed trade-status tail and an extended update with unequal items/enchants/currency. Assert each evidenced count and record length without assuming AC's standard seven output slots are a universal native validity rule.
- Test empty control requests, accept counters, high item GUID bytes and every truncated extended-record boundary.
- Do not infer codec success from successful application-level exchange logic.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

[Tracked status dossier](../tests/fixtures/spec_037/README.md) freezes all 24
known status values, exact tail classes and 30 independent positive/error files,
with source functions and comparison findings. Other eleven messages still need
complete review, especially EXTENDED native slot-list boundaries: gtker fixes
seven records; AC emits seven; applicable WPP reads to enclosing end. A typical
532-byte server output does not decide shorter/longer native applicability.
All local codecs and executable compatibility tests remain unimplemented.

Source-entry locations:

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
status: u32 LE; known selector values 0..23
if status == 1 (BEGIN_TRADE):
    partner: full Guid<u64>
else if status == 2 (OPEN_WINDOW):
    trade_id: u32
else if status == 12 (CLOSE_WINDOW):
    inventory_result: raw u32 (not narrowed to u8)
    target_error: raw u8
    item_limit_category_id: u32
else if status == 22 or status == 23:
    slot: raw u8
else if status is known:
    (no tail)
else:
    (unsupported layout; retain full status)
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
