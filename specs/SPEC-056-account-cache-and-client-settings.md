# SPEC-056: Account cache and client settings

Status: **unimplemented as canonical full feature**. Eight SPEC-070-selected
codecs have provisional implementations; remaining owned rows and full
compatibility stay open.

**Planning/evidence status:** source-backed contracts for selected rows, with
remaining feature-wide research obligations; this is not a compatibility claim.

Prerequisites: [SPEC-055](SPEC-055-calendar.md). Numeric implementation order still applies.

## Goal

Cover account-data timestamps/request/update/ack, cache version, action bars/tutorials and assigned client preferences.

## Scope

Own the following 19 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x00FD` | `SMSG_TUTORIAL_FLAGS` | S→C | gt-layout |
| `0x00FE` | `CMSG_TUTORIAL_FLAG` | C→S | gt-layout |
| `0x00FF` | `CMSG_TUTORIAL_CLEAR` | C→S | gt-layout |
| `0x0100` | `CMSG_TUTORIAL_RESET` | C→S | gt-layout |
| `0x0128` | `CMSG_SET_ACTION_BUTTON` | C→S | gt-layout |
| `0x0129` | `SMSG_ACTION_BUTTONS` | S→C | gt-layout |
| `0x013D` | `CMSG_SET_SELECTION` | C→S | gt-layout |
| `0x013E` | `CMSG_DELETEEQUIPMENT_SET` | C→S | gt-layout |
| `0x015A` | `CMSG_REPOP_REQUEST` | C→S | gt-layout |
| `0x01E0` | `CMSG_SET_SHEATHED`, `CMSG_SETSHEATHED` | C→S | gt-layout |
| `0x01F4` | `CMSG_ZONEUPDATE` | C→S | gt-layout |
| `0x0209` | `SMSG_ACCOUNT_DATA_TIMES` | S→C | gt-layout |
| `0x020A` | `CMSG_REQUEST_ACCOUNT_DATA` | C→S | gt-layout |
| `0x020B` | `CMSG_UPDATE_ACCOUNT_DATA` | C→S | gt-layout |
| `0x020C` | `SMSG_UPDATE_ACCOUNT_DATA` | S→C | gt-layout |
| `0x02BF` | `CMSG_SET_ACTIONBAR_TOGGLES` | C→S | gt-layout |
| `0x0463` | `SMSG_UPDATE_ACCOUNT_DATA_COMPLETE` | S→C | gt-layout |
| `0x04AB` | `SMSG_CLIENTCACHE_VERSION` | S→C | gt-layout |
| `0x04FF` | `CMSG_READY_FOR_ACCOUNT_DATA_TIMES` | C→S | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Account data identifies type, owner where present, timestamp and inflated byte length; compressed binary contents use bounded SPEC-013 operations and preserve original data semantics.
- Account-data timestamp masks preserve every raw u32 bit. Build-12340 selects timestamp words only from low eight bits; see [ORACLE-056-ACCOUNT-DATA-MASK](KNOWN-ORACLE-BUGS.md#oracle-056-account-data-mask-native-timestamp-count-uses-low-eight-mask-bits). Action button words contain action/type fields; tutorial flag arrays and toggles have fixed Wrath sizes.
- Settings such as zone/selection/sheath and equipment-set deletion retain message-specific IDs/GUIDs; aliases at 0x01E0 must not create another numeric opcode.
- No cache storage, client-option interpretation, action eligibility or tutorial progress rules. Zero-sized data and acknowledgement forms require explicit empty-versus-compressed behavior.

## SPEC-070 provisional subset

Eight selected bodies are implemented provisionally under `src/world/messages/client_settings/`
with public tests in `tests/spec_056.rs`: tutorial flags, selection, account
times, account-data request/update/response/acknowledgement, and ready-for-times.
Independent literals and pinned-source comparisons are indexed in
[`tests/fixtures/spec_056/README.md`](../tests/fixtures/spec_056/README.md).
Compressed update decoders require caller-selected output limits and compare
actual inflation with native declared size; `prepare_body(level)` returns owned
encoded bytes with exact length. A zero declared size skips inflation and
preserves remainder bytes per native paths. These rows remain provisional;
full SPEC-056, captures and fuzz assurance are open.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze global/per-character data forms, zero and nonempty binary data, each timestamp mask bit and mixed masks.
- Test action/type packing with high bits, fixed tutorial-word arrays, wrong decompressed length and stale timestamp values without policy rejection.
- Count all codec directions and explicit acknowledgements; merely storing compressed bytes is insufficient if typed decompressed behavior is promised.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/MiscHandler.cpp`
- `src/server/game/Handlers/CharacterHandler.cpp`
- `src/server/game/Server/WorldSession.cpp`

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

### `SMSG_TUTORIAL_FLAGS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_tutorial_flags.wowm:6–10`.

Rust codec/re-export: `wow_world_messages/src/world/shared/smsg_tutorial_flags_vanilla_tbc_wrath.rs`.

Attached source fixture cases: 1; not an independent local fixture. Local
fixture `TUT-32` checks exact eight-word server output. Native receiver accepts
remaining bytes; this does not widen server output.

```text
tutorial_data: u32[8]
```

### `CMSG_TUTORIAL_FLAG` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_tutorial_flag.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
tutorial_flag: u32
```

### `CMSG_TUTORIAL_CLEAR` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_tutorial_clear.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_TUTORIAL_RESET` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_tutorial_reset.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_SET_ACTION_BUTTON` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_set_action_button.wowm:1–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
button: u8
action: u16
misc: u8
action_type: u8
```

### `SMSG_ACTION_BUTTONS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_action_buttons.wowm:29–36`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_action_buttons.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
behavior: ActionBarBehavior<u8; numeric catalog>
if selector(behavior; INITIAL, SET):
    data: ActionButton[144]
```

### `CMSG_SET_SELECTION` (C→S declaration)

Definition: `wow_message_parser/wowm/world/client_set/cmsg_set_selection.wowm:2–6`.

Rust codec/re-export: `wow_world_messages/src/world/shared/cmsg_set_selection_vanilla_tbc_wrath.rs`.

Attached source fixture cases: 1; not an independent local fixture. Local
fixture `SELECT-FULL-GUID` checks full u64 GUID and exact eight-byte body.

```text
target: Guid<u64>
```

Native `CGGameUI__SendTarget`, `CGGameUI__ClearTarget`, and
`CGGameUI__EnterWorld` send this opcode with full u64 GUID. AzerothCore
`HandleSetSelectionOpcode`, `MiscHandler.cpp:534–537`, reads one `ObjectGuid`.
Matches pinned wow_messages. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `CMSG_DELETEEQUIPMENT_SET` (C→S declaration)

Definition: `wow_message_parser/wowm/world/client_set/cmsg_deleteequipment_set.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_deleteequipment_set.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
set: PackedGuid
```

### `CMSG_REPOP_REQUEST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/client_set/cmsg_repop_request.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_SETSHEATHED` (C→S declaration)

Definition: `wow_message_parser/wowm/world/client_set/cmsg_setsheathed.wowm:12–16`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
sheathed: SheathState<u32; numeric catalog>
```

### `CMSG_ZONEUPDATE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/client_set/cmsg_zoneupdate.wowm:3–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_zoneupdate.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
area: Area<u32; numeric catalog>
```

### `SMSG_ACCOUNT_DATA_TIMES` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_account_data_times.wowm:45–53`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_account_data_times.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unix_time: u32
unknown1: raw u8
mask: raw u32; retain all bits
timestamps: u32[popcount(mask & 0xFF)]
```

Local fixtures cover zero, one, mixed, all-eight, and upper-mask-only cases;
`ORACLE-056-ACCOUNT-DATA-MASK` records the native/AzerothCore correction.

### `CMSG_REQUEST_ACCOUNT_DATA` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_request_account_data.wowm:2–7`.

Rust codec/re-export: `wow_world_messages/src/world/shared/cmsg_request_account_data_vanilla_tbc_wrath.rs`.

Attached source fixture cases: 1; not an independent local fixture. Local
fixture `REQUEST-TYPE-RAW` checks one raw u32 body.

```text
data_type: raw u32
```

Native `DownloadAccountData` sends opcode plus one u32 at
`0x006B92C0..0x006B933D`; AzerothCore `HandleRequestAccountData`,
`MiscHandler.cpp:863–866`, reads one u32. Matches pinned wow_messages. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `CMSG_UPDATE_ACCOUNT_DATA` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_update_account_data.wowm:27–38`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_update_account_data.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
data_type: raw u32
unix_time: raw u32
decompressed_size: u32
compressed_data: remainder bytes; zlib when size > 0; opaque when size = 0
```

Native `UploadAccountData` writes three u32 fields followed by compressed
bytes; AzerothCore `HandleUpdateAccountData`, `MiscHandler.cpp:810–815`, reads
type, timestamp, decompressed size, then compressed remainder. The wow_messages
compressed field encoding supplies decompressed-size u32 prefix. Native middle
u32 is emitted from a pre-incremented global counter; preserve as raw u32 and
do not treat native value provenance as proof of timestamp semantics. Local
fixtures `UPLOAD-ABC`, both zero-size branches, zlib truncation/trailing bytes,
and declared-size mismatches are indexed under `tests/fixtures/spec_056/`.
See [SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `SMSG_UPDATE_ACCOUNT_DATA` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_update_account_data.wowm:2–11`.

Rust codec/re-export: `wow_world_messages/src/world/shared/smsg_update_account_data_tbc_wrath.rs`.

Attached source fixture cases: 0; not independent local fixtures. Local fixtures
`UPDATE-RESPONSE-ABC` and `UPDATE-RESPONSE-ZERO-OPAQUE-TAIL` check both size branches.

```text
guid: Guid<u64>
data_type: raw u32
unix_time: raw u32
decompressed_size: u32
compressed_data: remainder bytes; zlib when size > 0; opaque when size = 0
```

Native `UpdateAccountData` reads full u64 GUID, three u32 values, then
compressed remainder; AzerothCore `MiscHandler.cpp:890–895` writes the same
layout. Matches pinned wow_messages. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).

### `CMSG_SET_ACTIONBAR_TOGGLES` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_set_actionbar_toggles.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
action_bar: u8
```

### `SMSG_UPDATE_ACCOUNT_DATA_COMPLETE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_update_account_data_complete.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_update_account_data_complete.rs`.

Attached source fixture cases: 0; not an independent local fixture. Local
fixture `UPDATE-COMPLETE-RAW` checks both raw u32 words.

```text
data_type: raw u32
unknown1: raw u32
```

### `SMSG_CLIENTCACHE_VERSION` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_clientcache_version.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_clientcache_version.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
version: u32
```

### `CMSG_READY_FOR_ACCOUNT_DATA_TIMES` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_ready_for_account_data_times.wowm:4–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_ready_for_account_data_times.rs`.

Attached source fixture cases: 0; not an independent local fixture. Local
fixture `READY-EMPTY` verifies exact zero-byte body and trailing-byte rejection.

```text
(empty body)
```

Native `Script_ReadyForAccountDataTimes` sends the opcode with no body writes;
AzerothCore `HandleReadyForAccountDataTimes`, `MiscHandler.cpp:1624–1629`,
ignores body. Matches pinned wow_messages. See
[SPEC-070 native review](../docs/evidence/spec-070-native-review.md).
