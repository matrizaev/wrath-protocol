# SPEC-036: Loot and rolls

Status: unimplemented as a full owner spec; six SPEC-070 provisional codecs exist.

**Planning/evidence status:** selected loot request/response rows have
native-first source review, independent literals and public tests. Other loot,
roll, and catalog-only rows plus full owner completion matrix remain open; this
is not a claim of full SPEC-036 or build-12340 compatibility.

Prerequisites: [SPEC-035](implemented/SPEC-035-vendors-banks-and-trainers.md). Numeric implementation order still applies.

## Goal

Cover loot opening/release/items/money, master-loot assignment and group roll notifications/results.

## Scope

Own the following 23 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0108` | `CMSG_AUTOSTORE_LOOT_ITEM` | C→S | gt-layout |
| `0x0109` | `CMSG_STORE_LOOT_IN_SLOT` | C→S | catalog-only |
| `0x015D` | `CMSG_LOOT` | C→S | gt-layout |
| `0x015E` | `CMSG_LOOT_MONEY` | C→S | gt-layout |
| `0x015F` | `CMSG_LOOT_RELEASE` | C→S | gt-layout |
| `0x0160` | `SMSG_LOOT_RESPONSE` | S→C | gt-layout |
| `0x0161` | `SMSG_LOOT_RELEASE_RESPONSE` | S→C | gt-layout |
| `0x0162` | `SMSG_LOOT_REMOVED` | S→C | gt-layout |
| `0x0163` | `SMSG_LOOT_MONEY_NOTIFY` | S→C | gt-layout |
| `0x0164` | `SMSG_LOOT_ITEM_NOTIFY` | S→C | catalog-only |
| `0x0165` | `SMSG_LOOT_CLEAR_MONEY` | S→C | gt-layout |
| `0x01FB` | `MSG_RANDOM_ROLL` | C↔S | gt-layout; MSG review |
| `0x029E` | `SMSG_LOOT_ALL_PASSED` | S→C | gt-layout |
| `0x029F` | `SMSG_LOOT_ROLL_WON` | S→C | gt-layout |
| `0x02A0` | `CMSG_LOOT_ROLL` | C→S | gt-layout |
| `0x02A1` | `SMSG_LOOT_START_ROLL` | S→C | gt-layout |
| `0x02A2` | `SMSG_LOOT_ROLL` | S→C | gt-layout |
| `0x02A3` | `CMSG_LOOT_MASTER_GIVE` | C→S | gt-layout |
| `0x02A4` | `SMSG_LOOT_MASTER_LIST` | S→C | gt-layout |
| `0x03F9` | `SMSG_LOOT_LIST` | S→C | gt-layout |
| `0x0409` | `CMSG_OPT_OUT_OF_LOOT` | C→S | gt-layout |
| `0x0469` | `SMSG_DYNAMIC_DROP_ROLL_RESULT` | S→C | catalog-only |
| `0x04FD` | `SMSG_LOOT_SLOT_CHANGED` | S→C | catalog-only |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- `SMSG_LOOT_RESPONSE` uses raw method byte zero for an error-only tail (`guid + method + error`, 10 bytes); any nonzero method carries u32 gold, u8 count and 22-byte records, with total length `14 + 22 * count`. Empty non-error loot is valid. Native and AzerothCore establish this against wow_messages' unconditional success tail; see `ORACLE-036-LOOT-ERROR`. The native 18-item display clamp is not a wire bound.
- Loot responses preserve full source GUID, raw loot method/error, money, counted item records and per-record slot/type/quantity/display/random-property bits.
- Roll packets retain source/item identifiers, player GUIDs, choice/status/countdown/roll values and their exact widths. Catalog-only dynamic-roll/slot-change/item-notify forms need evidence.
- No loot generation, ownership, threshold/round-robin decision, roll winner selection or inventory mutation. A valid item slot/value need not be currently available in gameplay.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent fixtures cover failed loot, empty successful loot, multiple normal/quest records, money removal and release response forms.
- Test every roll result/choice branch with distinct source/player GUIDs and time values; verify master-loot count arithmetic.
- Regression: a zero item count is not an error; wrong count, missing random-property tail and trailing records must fail structurally.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/LootHandler.cpp`
- `src/server/game/Loot`
- `src/server/game/Groups/Group.cpp`

Blocking rows (4):

- `0x0109` `CMSG_STORE_LOOT_IN_SLOT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0164` `SMSG_LOOT_ITEM_NOTIFY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0469` `SMSG_DYNAMIC_DROP_ROLL_RESULT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04FD` `SMSG_LOOT_SLOT_CHANGED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `CMSG_AUTOSTORE_LOOT_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/loot/cmsg_autostore_loot_item.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item_slot: u8
```

Build-12340 `CGPlayer_C__AutoStoreLootItem` writes one u8 loot-slot byte;
AzerothCore `WorldSession::HandleAutostoreLootItemOpcode`,
`LootHandler.cpp:33–42`, reads one u8. Matches pinned wow_messages. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `CMSG_LOOT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/loot/cmsg_loot.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

Build-12340 senders `CGPlayer_C__LootCorpse` and `CGPlayer_C__LootUnit` both
write one full u64 GUID. AzerothCore `WorldSession::HandleLootOpcode`,
`LootHandler.cpp:287–311`, reads full `ObjectGuid`; this matches the pinned
wow_messages layout. See [SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `CMSG_LOOT_MONEY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/loot/cmsg_loot_money.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_LOOT_RELEASE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/loot/cmsg_loot_release.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

Build-12340 `CGGameUI__CloseLoot` and `CGPlayer_C__OnLootResponse` send one full
u64 GUID. AzerothCore `WorldSession::HandleLootReleaseOpcode`,
`LootHandler.cpp:313–323`, reads full `ObjectGuid`; this matches the pinned
wow_messages layout. See [SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_LOOT_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/loot/smsg_loot_response.wowm:131–142`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_loot_response.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
loot_method: LootMethod<u8; numeric catalog>
if selector(loot_method; ERROR):
    loot_error: LootMethodError<u8; numeric catalog>
else:
    gold: Gold
    amount_of_items: u8; count/length for items
    items: LootItem[amount_of_items]
```

Pinned wow_messages places gold/count/items after the error conditional, but
AzerothCore `Player::SendLootError`, `Player.cpp:8379–8385`, emits only GUID,
ERROR method, and error byte. Native `CGPlayer_C__OnLootResponse`
(`0x006D53B0..0x006D5827`) reads error byte and returns through error handling
without reading a success tail. Use success-only gold/count/items; track source
correction as ORACLE-036-LOOT-ERROR. The native handler does not establish
strict trailing-byte rejection; no packet capture claimed. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_LOOT_RELEASE_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/loot/smsg_loot_release_response.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
unknown1: u8
```

Native `OnLootEvent` routes this opcode to a handler that reads full u64 GUID
then raw u8; AzerothCore `Player::SendLootRelease`, `Player.cpp:7968–7972`,
writes GUID then 1. Preserve byte without imposing that observed sender value.
See [SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_LOOT_REMOVED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/loot/smsg_loot_removed.wowm:4–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
slot: u8
```

Native `OnLootEvent` routes this opcode to a handler that reads one u8 slot;
AzerothCore `Player::SendNotifyLootItemRemoved`, `Player.cpp:8394–8398`,
writes one u8. Matches pinned wow_messages. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_LOOT_MONEY_NOTIFY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/loot/smsg_loot_money_notify.wowm:7–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_loot_money_notify.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount: u32
alone: Bool<u8>
```

### `SMSG_LOOT_CLEAR_MONEY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/loot/smsg_loot_clear_money.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `MSG_RANDOM_ROLL_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/loot/msg_random_roll_client.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
minimum: u32
maximum: u32
```

### `MSG_RANDOM_ROLL_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/loot/msg_random_roll_server.wowm:3–10`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
minimum: u32
maximum: u32
actual_roll: u32
guid: Guid<u64>
```

### `SMSG_LOOT_ALL_PASSED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/loot/smsg_loot_all_passed.wowm:3–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
looted_target: Guid<u64>
loot_slot: u32
item: Item
item_random_property_id: u32
item_random_suffix_id: u32
```

### `SMSG_LOOT_ROLL_WON` (S→C declaration)

Definition: `wow_message_parser/wowm/world/loot/smsg_loot_roll_won.wowm:17–31`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
looted_target: Guid<u64>
loot_slot: u32
item: Item
item_random_suffix: u32
item_random_property_id: u32
winning_player: Guid<u64>
winning_roll: u8
vote: RollVote<u8; numeric catalog>
```

### `CMSG_LOOT_ROLL` (C→S declaration)

Definition: `wow_message_parser/wowm/world/loot/cmsg_loot_roll.wowm:9–15`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Guid<u64>
item_slot: u32
vote: RollVote<u8; numeric catalog>
```

### `SMSG_LOOT_START_ROLL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/loot/smsg_loot_start_roll.wowm:22–34`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_loot_start_roll.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
creature: Guid<u64>
map: Map<u32; numeric catalog>
loot_slot: u32
item: Item
item_random_suffix: u32
item_random_property_id: u32
countdown_time: Milliseconds
flags: RollFlags<u8; mask>
```

### `SMSG_LOOT_ROLL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/loot/smsg_loot_roll.wowm:17–36`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
creature: Guid<u64>
loot_slot: u32
player: Guid<u64>
item: Item
item_random_suffix: u32
item_random_property_id: u32
roll_number: u8
vote: RollVote<u8; numeric catalog>
auto_pass: u8
```

### `CMSG_LOOT_MASTER_GIVE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/loot/cmsg_loot_master_give.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
loot: Guid<u64>
slot_id: u8
player: Guid<u64>
```

### `SMSG_LOOT_MASTER_LIST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/loot/smsg_loot_master_list.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_players: u8; count/length for guids
guids: Guid<u64>[amount_of_players]
```

### `SMSG_LOOT_LIST` (S→C declaration)

Definition: `wow_message_parser/wowm/world/loot/smsg_loot_list.wowm:9–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_loot_list.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
creature: Guid<u64>
master_looter: PackedGuid
group_looter: PackedGuid
```

### `CMSG_OPT_OUT_OF_LOOT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/loot/cmsg_opt_out_of_loot.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_opt_out_of_loot.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
pass_on_loot: Bool<u32>
```
