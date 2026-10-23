# SPEC-047: Guild bank messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-046](implemented/SPEC-046-guilds.md). Numeric implementation order still applies.

## Goal

Cover guild-bank activation/query/content/swap/money/log/tab text/permissions payloads.

## Scope

Own the following 12 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x03E6` | `CMSG_GUILD_BANKER_ACTIVATE` | C→S | gt-layout |
| `0x03E7` | `CMSG_GUILD_BANK_QUERY_TAB` | C→S | gt-layout |
| `0x03E8` | `SMSG_GUILD_BANK_LIST` | S→C | gt-layout |
| `0x03E9` | `CMSG_GUILD_BANK_SWAP_ITEMS` | C→S | gt-layout |
| `0x03EA` | `CMSG_GUILD_BANK_BUY_TAB` | C→S | gt-layout |
| `0x03EB` | `CMSG_GUILD_BANK_UPDATE_TAB` | C→S | gt-layout |
| `0x03EC` | `CMSG_GUILD_BANK_DEPOSIT_MONEY` | C→S | gt-layout |
| `0x03ED` | `CMSG_GUILD_BANK_WITHDRAW_MONEY` | C→S | gt-layout |
| `0x03EE` | `MSG_GUILD_BANK_LOG_QUERY` | C↔S | gt-layout; MSG review |
| `0x03FE` | `MSG_GUILD_BANK_MONEY_WITHDRAWN` | C↔S | gt-layout; MSG review |
| `0x040A` | `MSG_QUERY_GUILD_BANK_TEXT` | C↔S | gt-layout; MSG review |
| `0x040B` | `CMSG_SET_GUILD_BANK_TEXT` | C→S | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Bank swap source/destination selectors and store modes choose different bag/tab/slot/count tails. Preserve every required GUID, item ID, autostore field and amount instead of inferring a single movement structure.
- Bank contents/list/log records have exact counts, item/random-property/enchantment fields and money/event selectors; tab name/icon/text and remaining-withdrawal metadata retain wire widths.
- No withdrawal quota, bank authorization, inventory mutation, rank eligibility or transaction execution. Representable money/count values remain valid at the wire layer.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Fixtures cover every bank-to-bank and bank-to-bag/manual/autostore selector branch, multiple tabs/items and each log-event tail.
- Test distinct source/destination slots and counts, enchantment arrays, text terminators and money boundaries.
- Reject a branch missing selected data or carrying unexplained extra data; never normalize it into another swap mode.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/GuildHandler.cpp`
- `src/server/game/Guilds`
- `src/server/game/Server/Packets/GuildPackets.cpp`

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

### `CMSG_GUILD_BANKER_ACTIVATE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild_bank/cmsg_guild_banker_activate.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_guild_banker_activate.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
bank: Guid<u64>
full_update: Bool<u8>
```

### `CMSG_GUILD_BANK_QUERY_TAB` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild_bank/cmsg_guild_bank_query_tab.wowm:9–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_guild_bank_query_tab.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
bank: Guid<u64>
tab: u8
full_update: Bool<u8>
```

### `SMSG_GUILD_BANK_LIST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/guild_bank/smsg_guild_bank_list.wowm:72–88`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_guild_bank_list.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
bank_balance: u64
tab_id: u8
amount_of_allowed_item_withdraws: u32
tab_result: GuildBankTabResult<u8; numeric catalog>
if selector(tab_result; PRESENT):
    amount_of_bank_tabs: u8; count/length for tabs
    tabs: GuildBankTab[amount_of_bank_tabs]
content_result: GuildBankContentResult<u8; numeric catalog>
if selector(content_result; PRESENT):
    amount_of_slot_updates: u8; count/length for slot_updates
    slot_updates: GuildBankSlot[amount_of_slot_updates]
```

### `CMSG_GUILD_BANK_SWAP_ITEMS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild_bank/cmsg_guild_bank_swap_items.wowm:49–81`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_guild_bank_swap_items.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
bank: Guid<u64>
source: BankSwapSource<u8; numeric catalog>
if selector(source; BANK):
    bank_destination_tab: u8
    bank_destination_slot: u8
    unknown1: u32
    bank_source_tab: u8
    bank_source_slot: u8
    item1: Item
    unknown2: u8
    amount: u32
else if selector(source; INVENTORY):
    bank_tab: u8
    bank_slot: u8
    item2: Item
    mode: BankSwapStoreMode<u8; numeric catalog>
    if selector(mode; AUTOMATIC):
        auto_count: u32
        unknown3: u8
        unknown4: u32
    else if selector(mode; MANUAL):
        player_bag: u8
        player_bag_slot: u8
        bank_to_character_transfer: Bool<u8>
        split_amount: u32
unknown5: u8[*payload remainder]
```

### `CMSG_GUILD_BANK_BUY_TAB` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild_bank/cmsg_guild_bank_buy_tab.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_guild_bank_buy_tab.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
banker: Guid<u64>
tab: u8
```

### `CMSG_GUILD_BANK_UPDATE_TAB` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild_bank/cmsg_guild_bank_update_tab.wowm:10–17`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_guild_bank_update_tab.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
bank: Guid<u64>
tab: u8
name: CString<NUL>
icon: CString<NUL>
```

### `CMSG_GUILD_BANK_DEPOSIT_MONEY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild_bank/cmsg_guild_bank_deposit_money.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_guild_bank_deposit_money.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
bank: Guid<u64>
money: Gold
```

### `CMSG_GUILD_BANK_WITHDRAW_MONEY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild_bank/cmsg_guild_bank_withdraw_money.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_guild_bank_withdraw_money.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
bank: Guid<u64>
money: Gold
```

### `MSG_GUILD_BANK_LOG_QUERY_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/msg_guild_bank_log_query.wowm:16–20`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_guild_bank_log_query_client.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
slot: u8
```

### `MSG_GUILD_BANK_LOG_QUERY_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/msg_guild_bank_log_query.wowm:31–38`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_guild_bank_log_query_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unix_time: u32
slot: u8
amount_of_money_logs: u8; count/length for money_logs
money_logs: MoneyLogItem[amount_of_money_logs]
```

### `MSG_GUILD_BANK_MONEY_WITHDRAWN_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild/msg_guild_bank_money_withdrawn.wowm:5–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_guild_bank_money_withdrawn_client.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `MSG_GUILD_BANK_MONEY_WITHDRAWN_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/guild/msg_guild_bank_money_withdrawn.wowm:15–19`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_guild_bank_money_withdrawn_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
remaining_withdraw_amount: u32
```

### `MSG_QUERY_GUILD_BANK_TEXT_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/msg_query_guild_bank_text.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_query_guild_bank_text_client.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
tab: u8
```

### `MSG_QUERY_GUILD_BANK_TEXT_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/msg_query_guild_bank_text.wowm:20–25`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_query_guild_bank_text_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
tab: u8
text: CString<NUL>
```

### `CMSG_SET_GUILD_BANK_TEXT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/guild_bank/cmsg_set_guild_bank_text.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_set_guild_bank_text.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
tab: u8
text: CString<NUL>
```
