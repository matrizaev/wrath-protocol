# SPEC-056: Account cache and client settings

Status: **unimplemented as canonical full feature**. Eighteen selected codecs
have provisional implementations: eight SPEC-070 codecs plus ten
SPEC-071 client-settings codecs. Remaining owned rows and full compatibility
stay open.

**Planning/evidence status:** source-backed contracts for selected rows, with
remaining feature-wide research obligations; this is not a compatibility claim.

Prerequisites: [SPEC-055](implemented/SPEC-055-archived.md). Numeric implementation order still applies.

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
- Settings such as zone/selection/sheath and equipment-set deletion retain message-specific IDs/GUIDs; source spellings at 0x01E0 refer to one numeric slot, with one canonical runtime name.
- No cache storage, client-option interpretation, action eligibility or tutorial progress rules. Zero-sized data and acknowledgement forms require explicit empty-versus-compressed behavior.

## Provisional selected subset (SPEC-070 and SPEC-071)

Eighteen selected bodies are implemented provisionally under
`src/world/messages/client_settings/` with public tests in `tests/spec_056.rs`:
tutorial flags and requests, selection, repop request, equipment-set deletion,
sheathed state, action-button request/update/toggles, zone update, account times,
account-data request/update/response/acknowledgement, and ready-for-times.
Independent literals and pinned-source comparisons are indexed in
[`tests/fixtures/spec_056/README.md`](../tests/fixtures/spec_056/README.md).
Compressed update decoders require caller-selected output limits and compare
actual inflation with native declared size; `prepare_body(level)` returns owned
encoded bytes with exact length. A zero declared size skips inflation and
preserves remainder bytes per native paths. Action-bar codecs preserve raw
packed words and native behavior-specific body boundaries; the generated
wow_messages `ActionButton` split is corrected in
[ORACLE-056-ACTION-BUTTONS-RAW-LAYOUT](KNOWN-ORACLE-BUGS.md#oracle-056-action-buttons-raw-layout).
These rows remain provisional; full SPEC-056, captures and fuzz assurance are
open.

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

### `CMSG_TUTORIAL_FLAG` (C→S)

Provisional codec: `CmsgTutorialFlag` in
`src/world/messages/client_settings/tutorial.rs`. Native
`CGTutorial__FlagTutorial` writes raw u32; AzerothCore reads u32 and wowm
agrees. The handler's index/bit interpretation is application policy. Fixture
IDs `S056-00FE-TUTORIAL-FLAG-ZERO/RAW/MAX` and native/source limits are recorded
in [SPEC-071 client-settings review](../docs/evidence/spec-071-client-settings-review.md).

```text
tutorial_flag: raw u32
```

### `CMSG_TUTORIAL_CLEAR` (C→S)

Provisional codec: `CmsgTutorialClear` in
`src/world/messages/client_settings/tutorial.rs`. Native
`CGTutorial__ClearTutorials` sends opcode `0x00FF` with no body-field writes;
AzerothCore handler ignores body and pinned wowm declares empty body. Fixture
`S056-00FF-TUTORIAL-CLEAR-EMPTY`; native limits in the
[SPEC-071 client-settings review](../docs/evidence/spec-071-client-settings-review.md).

```text
(empty body)
```

### `CMSG_TUTORIAL_RESET` (C→S)

Provisional codec: `CmsgTutorialReset` in
`src/world/messages/client_settings/tutorial.rs`. Native
`CGTutorial__ResetTutorials` sends opcode `0x0100` with no body-field writes;
AzerothCore handler ignores body and pinned wowm declares empty body. Fixture
`S056-0100-TUTORIAL-RESET-EMPTY`; native limits in the
[SPEC-071 client-settings review](../docs/evidence/spec-071-client-settings-review.md).

```text
(empty body)
```

### `CMSG_SET_ACTION_BUTTON` (C→S)

Provisional codec: `src/world/messages/client_settings/action_bar.rs`,
`CmsgSetActionButton`. Native `CGActionBar__SlotChanged` writes one u8 button
then one u32 packed action word; AzerothCore reads the same two fields at
`MiscHandler.cpp:899–903`. The pinned wowm declaration splits the latter word
as `action:u16, misc:u8, action_type:u8`. Exact comparison, field meanings and
limits are in [`SPEC-071 client-settings review`](../docs/evidence/spec-071-client-settings-review.md).
Independent fixture: `S056-0128-ACTION-BUTTON-PACKED`.

```text
button: u8
action: ActionButton (raw packed u32)
```

The pinned wowm declaration splits those four action bytes as
`action:u16, misc:u8, action_type:u8`; the codec preserves the complete word.

### `SMSG_ACTION_BUTTONS` (S→C)

Provisional codec: `src/world/messages/client_settings/action_bar.rs`,
`SmsgActionButtons`; independent fixtures `S056-0129-ACTION-BUTTONS-CLEAR`,
`S056-0129-ACTION-BUTTONS-SET-144`, and
`S056-0129-ACTION-BUTTONS-UNKNOWN`. Native `OnActionButtons` reads one raw
behavior byte; values 0/1 select 144 u32 words, value 2 selects none, and
other values return before record reads. AzerothCore `Player::SendActionButtons`,
`Player.cpp:5717–5744`, writes raw `packedData` words for states 0/1 and none
for state 2, but its generic non-2 branch differs for unknown selectors.
Pinned wow_messages rejects unknown behavior values and splits each word with
`action_type` in byte 2 and `misc` in byte 3; native and AzerothCore establish
raw u32 words with protocol type in high byte. See
[`ORACLE-056-ACTION-BUTTONS-RAW-LAYOUT`](KNOWN-ORACLE-BUGS.md#oracle-056-action-buttons-raw-layout).

```text
behavior: raw u8
if behavior in {0, 1}:
    data: u32[144] (preserve each packed word)
else:
    no data read by native handler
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

### `CMSG_DELETEEQUIPMENT_SET` (C→S)

Definition: `wow_message_parser/wowm/world/client_set/cmsg_deleteequipment_set.wowm:1–5`.

Provisional Rust codec: `src/world/messages/client_settings/equipment_set.rs` (`CmsgDeleteEquipmentSet`). Native sender, AzerothCore reader and wow_messages agree on one packed GUID; review and independent fixtures are indexed in [`SPEC-071 client-settings review`](../docs/evidence/spec-071-client-settings-review.md) and [`fixture table`](../tests/fixtures/spec_056/README.md).

```text
set: PackedGuid
```

### `CMSG_REPOP_REQUEST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/client_set/cmsg_repop_request.wowm:3–5`.

Provisional Rust codec: `src/world/messages/client_settings/repop_request.rs` (`CmsgRepopRequest`).

Pinned wow_messages declares an empty body, but native sender and AzerothCore
reader establish one byte. See
[`SPEC-071 client-settings review`](../docs/evidence/spec-071-client-settings-review.md).
Independent local fixtures are `S056-015A-REPOP-ZERO/ONE/RAW`.

```text
unknown: raw u8 (native sender emits boolean-normalized 0/1)
```

### `CMSG_SETSHEATHED` (C→S declaration)

Definition: `wow_message_parser/wowm/world/client_set/cmsg_setsheathed.wowm:12–16`.

Provisional Rust codec: `src/world/messages/client_settings/sheath.rs` (`CmsgSetSheathed`).

Native, AzerothCore and wow_messages establish one raw u32. The codec preserves
values outside the generated enum; independent local fixtures are
`S056-01E0-SHEATH-ZERO/RAW`. See
[`SPEC-071 client-settings review`](../docs/evidence/spec-071-client-settings-review.md).

```text
state: raw u32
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

### `CMSG_SET_ACTIONBAR_TOGGLES` (C→S)

Provisional codec: `CmsgSetActionbarToggles` in
`src/world/messages/client_settings/action_bar.rs`. Native
`Script_SetActionBarToggles` emits one u8; AzerothCore reader and wowm agree.
Preserve whole octet without the native UI helper's low-four-bit construction
rule. Fixtures `S056-02BF-ACTIONBAR-TOGGLES-ZERO/RAW`; see the
[SPEC-071 client-settings review](../docs/evidence/spec-071-client-settings-review.md).

```text
action_bar: raw u8
```

### `CMSG_ZONEUPDATE` (C→S)

Provisional codec: `CmsgZoneUpdate` in
`src/world/messages/client_settings/zone_update.rs`. Native
`AreaListSendZoneUpdate` (`0x0078EE30..0x0078EEA2`) writes the opcode and one
raw u32 zone ID before sending; AzerothCore reads one u32. Pinned wowm declares
one `Area`, but attached tests are tagged 1.12-only. Preserve raw u32 without
area-catalog validation. Native server receive/EOF remains untraced; see the
[SPEC-071 client-settings review](../docs/evidence/spec-071-client-settings-review.md).

```text
area: raw u32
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
