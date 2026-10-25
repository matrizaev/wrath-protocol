# SPEC-056: Account cache and client settings

Status: **complete; all 19 owned opcode slots implemented**. Every row has a
resolved directional body contract, independent fixtures, and public tests.
Eight codecs were first delivered under SPEC-070, ten under SPEC-071, and
`SMSG_CLIENTCACHE_VERSION` is closed by this owner spec.

**Evidence status:** native-first four-source review complete for every row.
Packet captures, native EOF behavior, fuzz assurance, and hosted-CI execution
are not claimed; these evidence limits do not block the body contracts.

Prerequisites: [SPEC-055](SPEC-055-archived.md). Numeric implementation order still applies.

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

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Account data identifies type, owner where present, timestamp and inflated byte length; compressed binary contents use bounded SPEC-013 operations and preserve original data semantics.
- Account-data timestamp masks preserve every raw u32 bit. Build-12340 selects timestamp words only from low eight bits; see [ORACLE-056-ACCOUNT-DATA-MASK](../KNOWN-ORACLE-BUGS.md#oracle-056-account-data-mask-native-timestamp-count-uses-low-eight-mask-bits). Action button words contain action/type fields. `SMSG_TUTORIAL_FLAGS` consumes the complete body remainder as packed bitmap bytes; pinned server output uses eight u32 words (32 bytes), but native reader establishes no fixed-length restriction. Action-bar toggles are one raw u8.
- Settings such as zone/selection/sheath and equipment-set deletion retain message-specific IDs/GUIDs; source spellings at 0x01E0 refer to one numeric slot, with one canonical runtime name.
- No cache storage, client-option interpretation, action eligibility or tutorial progress rules. Zero-sized data and acknowledgement forms require explicit empty-versus-compressed behavior.
- Public `OPCODE` constants follow frame direction width: client-to-server uses `u32`; server-to-client uses `u16`. `tests/spec_056.rs` checks all 13 client and six server message constants with typed compile-time arrays.

## Implemented codecs and evidence

All nineteen directional bodies are implemented under
`src/world/messages/client_settings/` with public tests in `tests/spec_056.rs`:
tutorial flags and requests, selection, repop request, equipment-set deletion,
sheathed state, action-button request/update/toggles, zone update, account
cache version/times, account-data request/update/response/acknowledgement, and
ready-for-times. Independent literals are indexed in
[`tests/fixtures/spec_056/README.md`](../../tests/fixtures/spec_056/README.md).

Compressed update decoders require caller-selected output limits and compare
actual inflation with native declared size; `prepare_body(level)` returns owned
encoded bytes with exact length. A zero declared size skips inflation and
preserves remainder bytes per native paths. Action-bar codecs preserve raw
packed words and native behavior-specific body boundaries; the generated
wow_messages `ActionButton` split is corrected in
[ORACLE-056-ACTION-BUTTONS-RAW-LAYOUT](../KNOWN-ORACLE-BUGS.md#oracle-056-action-buttons-raw-layout).
Per-row native, wowdecomp, wow_messages, and AzerothCore findings are in the
[final SPEC-056 review](../../docs/evidence/spec-056-review.md). Captures and fuzz
assurance remain unclaimed.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze global/per-character data forms, zero and nonempty binary data, each timestamp mask bit and mixed masks.
- Test action/type packing with high bits, standard 32-byte tutorial output plus empty, unaligned, and variable tutorial bitmap remainders, wrong decompressed length and stale timestamp values without policy rejection.
- Count all codec directions and explicit acknowledgements; merely storing compressed bytes is insufficient if typed decompressed behavior is promised.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Pinned AzerothCore implementation locations referenced by this review:

- `src/server/game/Handlers/MiscHandler.cpp`
- `src/server/game/Handlers/CharacterHandler.cpp`
- `src/server/game/Server/WorldSession.cpp`

Implementation, four-source review, independent expected bytes, and the
required local gates are recorded in this archived delivery. Do not infer
capture behavior, packet boundaries, or native EOF policy from static sources.

## Per-message wire contracts

Field order below is frozen by native-first review. Scalars are little-endian
unless framing/field evidence says otherwise. Corrected source disagreements
and exact source locators are summarized in the
[final evidence dossier](../../docs/evidence/spec-056-review.md). The
account-data timestamp selector uses `popcount(mask & 0xFF)` while preserving
upper mask bits without corresponding timestamp words. Other selectors
and flags follow the message-specific branches below; no generic any/all-bit
interpretation applies. Optional tails and self-size coverage require
field-specific review. Specialized types and nested records are indexed in
[WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are observations, not
automatically valid input restrictions.

### `SMSG_TUTORIAL_FLAGS` (S→C declaration)

Definition: `wow_message_parser/wowm/world/character_screen/smsg_tutorial_flags.wowm:6–10`.

Rust codec/re-export: `wow_world_messages/src/world/shared/smsg_tutorial_flags_vanilla_tbc_wrath.rs`.

Native `WowClientInit` registration at `0x00404192` routes `0x00FD` to
`0x00530920..0x005309B5`. The receiver takes the complete remaining body via
`CDataStore::GetDataInSitu` (`0x0047B6B0`), computes bitmap bits as remaining
bytes × 8, sizes u32 storage to `ceil(bits / 32)`, and copies all bytes into
both tutorial bitfields. Native does not require eight words or a word-aligned
remainder. AzerothCore `WorldSession::SendTutorialsData` and pinned wowm each
define the conventional server output as eight u32 words (32 bytes); this
source-emitted form is retained as fixture `TUT-32`, not imposed as native
validity bound. Independent `S056-00FD-SC-TUTORIAL-EMPTY`,
`S056-00FD-SC-TUTORIAL-ONE-BYTE`, and
`S056-00FD-SC-TUTORIAL-33-BYTES` fixtures cover zero, unaligned and
beyond-conventional-length native remainders.

```text
tutorial_data: remainder bytes (packed tutorial bitmap; no count prefix)
```

### `CMSG_TUTORIAL_FLAG` (C→S)

Implemented codec: `CmsgTutorialFlag` in
`src/world/messages/client_settings/tutorial.rs`. Native
`CGTutorial__FlagTutorial` writes raw u32; AzerothCore reads u32 and wowm
agrees. The handler's index/bit interpretation is application policy. Fixture
IDs `S056-00FE-TUTORIAL-FLAG-ZERO/RAW/MAX` and native/source limits are recorded
in [SPEC-071 client-settings review](../../docs/evidence/spec-071-client-settings-review.md).

```text
tutorial_flag: raw u32
```

### `CMSG_TUTORIAL_CLEAR` (C→S)

Implemented codec: `CmsgTutorialClear` in
`src/world/messages/client_settings/tutorial.rs`. Native
`CGTutorial__ClearTutorials` sends opcode `0x00FF` with no body-field writes;
AzerothCore handler ignores body and pinned wowm declares empty body. Fixture
`S056-00FF-TUTORIAL-CLEAR-EMPTY`; native limits in the
[SPEC-071 client-settings review](../../docs/evidence/spec-071-client-settings-review.md).

```text
(empty body)
```

### `CMSG_TUTORIAL_RESET` (C→S)

Implemented codec: `CmsgTutorialReset` in
`src/world/messages/client_settings/tutorial.rs`. Native
`CGTutorial__ResetTutorials` sends opcode `0x0100` with no body-field writes;
AzerothCore handler ignores body and pinned wowm declares empty body. Fixture
`S056-0100-TUTORIAL-RESET-EMPTY`; native limits in the
[SPEC-071 client-settings review](../../docs/evidence/spec-071-client-settings-review.md).

```text
(empty body)
```

### `CMSG_SET_ACTION_BUTTON` (C→S)

Implemented codec: `src/world/messages/client_settings/action_bar.rs`,
`CmsgSetActionButton`. Native `CGActionBar__SlotChanged` writes one u8 button
then one u32 packed action word; AzerothCore reads the same two fields at
`MiscHandler.cpp:899–903`. The pinned wowm declaration splits the latter word
as `action:u16, misc:u8, action_type:u8`. Exact comparison, field meanings and
limits are in [`SPEC-071 client-settings review`](../../docs/evidence/spec-071-client-settings-review.md).
Independent fixture: `S056-0128-ACTION-BUTTON-PACKED`.

```text
button: u8
action: ActionButton (raw packed u32)
```

The pinned wowm declaration splits those four action bytes as
`action:u16, misc:u8, action_type:u8`; the codec preserves the complete word.

### `SMSG_ACTION_BUTTONS` (S→C)

Implemented codec: `src/world/messages/client_settings/action_bar.rs`,
`SmsgActionButtons`; independent fixtures `S056-0129-ACTION-BUTTONS-CLEAR`,
`S056-0129-ACTION-BUTTONS-INITIAL-144`,
`S056-0129-ACTION-BUTTONS-SET-144`, and
`S056-0129-ACTION-BUTTONS-UNKNOWN`. Native `OnActionButtons` reads one raw
behavior byte; values 0/1 select 144 u32 words, value 2 selects none, and
other values return before record reads. AzerothCore `Player::SendActionButtons`,
`Player.cpp:5717–5744`, writes raw `packedData` words for states 0/1 and none
for state 2, but its generic non-2 branch differs for unknown selectors.
Pinned wow_messages rejects unknown behavior values and splits each word with
`action_type` in byte 2 and `misc` in byte 3; native and AzerothCore establish
raw u32 words with protocol type in high byte. See
[`ORACLE-056-ACTION-BUTTONS-RAW-LAYOUT`](../KNOWN-ORACLE-BUGS.md#oracle-056-action-buttons-raw-layout).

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

Independent local fixture `SELECT-FULL-GUID` checks full u64 GUID and exact
eight-byte body; the source-attached fixture is corroborative only.

```text
target: Guid<u64>
```

Native `CGGameUI__SendTarget`, `CGGameUI__ClearTarget`, and
`CGGameUI__EnterWorld` send this opcode with full u64 GUID. AzerothCore
`HandleSetSelectionOpcode`, `MiscHandler.cpp:534–537`, reads one `ObjectGuid`.
Matches pinned wow_messages. See
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `CMSG_DELETEEQUIPMENT_SET` (C→S)

Definition: `wow_message_parser/wowm/world/client_set/cmsg_deleteequipment_set.wowm:1–5`.

Implemented Rust codec: `src/world/messages/client_settings/equipment_set.rs` (`CmsgDeleteEquipmentSet`). Native sender, AzerothCore reader and wow_messages agree on one packed GUID; review and independent fixtures are indexed in [`SPEC-071 client-settings review`](../../docs/evidence/spec-071-client-settings-review.md) and [`fixture table`](../../tests/fixtures/spec_056/README.md).

```text
set: PackedGuid
```

### `CMSG_REPOP_REQUEST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/client_set/cmsg_repop_request.wowm:3–5`.

Implemented Rust codec: `src/world/messages/client_settings/repop_request.rs` (`CmsgRepopRequest`).

Pinned wow_messages declares an empty body, but native sender and AzerothCore
reader establish one byte. See
[`SPEC-071 client-settings review`](../../docs/evidence/spec-071-client-settings-review.md).
Independent local fixtures are `S056-015A-REPOP-ZERO/ONE/RAW`.

```text
unknown: raw u8 (native sender emits boolean-normalized 0/1)
```

### `CMSG_SETSHEATHED` (C→S declaration)

Definition: `wow_message_parser/wowm/world/client_set/cmsg_setsheathed.wowm:12–16`.

Implemented Rust codec: `src/world/messages/client_settings/sheath.rs` (`CmsgSetSheathed`).

Native, AzerothCore and wow_messages establish one raw u32. The codec preserves
values outside the generated enum; independent local fixtures are
`S056-01E0-SHEATH-ZERO/RAW`. See
[`SPEC-071 client-settings review`](../../docs/evidence/spec-071-client-settings-review.md).

```text
state: raw u32
```

### `CMSG_ZONEUPDATE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/client_set/cmsg_zoneupdate.wowm:3–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_zoneupdate.rs`.

No upstream source fixture is used as build-12340 byte evidence. Independent
local fixtures `S056-01F4-ZONE-ZERO/RAW/MAX` cover raw u32 values.

```text
area: raw u32
```

### `SMSG_ACCOUNT_DATA_TIMES` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_account_data_times.wowm:45–53`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_account_data_times.rs`.

No upstream source fixture is used as build-12340 byte evidence. Independent
local fixtures cover zero, one, mixed, all-eight, and each singleton low-mask
bit. `S056-0209-SC-MASK-BIT-1` through `S056-0209-SC-MASK-BIT-7` cover bits
1–7; the `0x80000001` case preserves bit 31 while bit 0 selects one timestamp.

```text
unix_time: u32
unknown1: raw u8
mask: raw u32; retain all bits
timestamps: u32[popcount(mask & 0xFF)]
```

Local fixtures cover zero, each singleton mask bit 0–7 (bits 1–7 are
`S056-0209-SC-MASK-BIT-1` through `S056-0209-SC-MASK-BIT-7`), mixed masks,
all-eight, and `0x80000001`, where bit 31 is preserved and bit 0 selects one
timestamp; `ORACLE-056-ACCOUNT-DATA-MASK` records the native/AzerothCore correction.

### `CMSG_REQUEST_ACCOUNT_DATA` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_request_account_data.wowm:2–7`.

Rust codec/re-export: `wow_world_messages/src/world/shared/cmsg_request_account_data_vanilla_tbc_wrath.rs`.

Independent local fixture `REQUEST-TYPE-RAW` checks one raw u32 body; the
source-attached fixture is corroborative only.

```text
data_type: raw u32
```

Native `DownloadAccountData` sends opcode plus one u32 at
`0x006B92C0..0x006B933D`; AzerothCore `HandleRequestAccountData`,
`MiscHandler.cpp:863–866`, reads one u32. Matches pinned wow_messages. See
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `CMSG_UPDATE_ACCOUNT_DATA` (C→S declaration)

Definition: `wow_message_parser/wowm/world/login_logout/cmsg_update_account_data.wowm:27–38`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_update_account_data.rs`.

No upstream source fixture is used as build-12340 byte evidence. Independent
local fixtures cover ordinary zlib data, opaque zero-size remainder, malformed
zlib, declared-size mismatch, caller-limit exhaustion, and trailing bytes.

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
See [SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `SMSG_UPDATE_ACCOUNT_DATA` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_update_account_data.wowm:2–11`.

Rust codec/re-export: `wow_world_messages/src/world/shared/smsg_update_account_data_tbc_wrath.rs`.

Independent local fixtures `UPDATE-RESPONSE-ABC` and
`UPDATE-RESPONSE-ZERO-OPAQUE-TAIL` check both size branches.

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
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).

### `CMSG_SET_ACTIONBAR_TOGGLES` (C→S)

Implemented codec: `CmsgSetActionbarToggles` in
`src/world/messages/client_settings/action_bar.rs`. Native
`Script_SetActionBarToggles` emits one u8; AzerothCore reader and wowm agree.
Preserve whole octet without the native UI helper's low-four-bit construction
rule. Fixtures `S056-02BF-ACTIONBAR-TOGGLES-ZERO/RAW`; see the
[SPEC-071 client-settings review](../../docs/evidence/spec-071-client-settings-review.md).

```text
action_bar: raw u8
```

### `CMSG_ZONEUPDATE` (C→S)

Implemented as `CmsgZoneUpdate` in
`src/world/messages/client_settings/zone_update.rs`. Native
`AreaListSendZoneUpdate` (`0x0078EE30..0x0078EEA2`) and matching
`wowdecomp` reconstruction write one raw u32 zone ID; AzerothCore reads one
u32. Pinned wowm declares an `Area`, but attached tests are tagged 1.12-only.
Preserve raw u32 without area-catalog validation. The native client sender
establishes C→S direction/body; server-side native receive and EOF behavior
remain outside client evidence. See the
[SPEC-056 review](../../docs/evidence/spec-056-review.md).

```text
area: raw u32
```

### `SMSG_UPDATE_ACCOUNT_DATA_COMPLETE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/login_logout/smsg_update_account_data_complete.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_update_account_data_complete.rs`.

Independent local fixture `UPDATE-COMPLETE-RAW` checks both raw u32 words.

```text
data_type: raw u32
unknown1: raw u32
```

### `SMSG_CLIENTCACHE_VERSION` (S→C)

Implemented as `SmsgClientcacheVersion` in
`src/world/messages/client_settings/cache_version.rs`. Native RealmConnection
registration at `0x004651F8` binds opcode `0x04AB`; dispatch at `0x00465038`
calls `HandleClientCacheVersion` at `0x00464730`, which reads one u32.
`wowdecomp` reproduces the handler at the same offset. AzerothCore
`Handlers/AuthHandler.cpp:56–60` writes one u32 into a four-byte packet;
pinned wow_messages `smsg_clientcache_version.wowm:1–5` declares one u32.
Independent fixtures `S056-04AB-SC-VERSION-ZERO/MIXED/MAX` check exact bytes,
length, every truncation point, and trailing data. See the
[final SPEC-056 review](../../docs/evidence/spec-056-review.md).

```text
version: raw u32
```

### `CMSG_READY_FOR_ACCOUNT_DATA_TIMES` (C→S declaration)

Definition: `wow_message_parser/wowm/world/character_screen/cmsg_ready_for_account_data_times.wowm:4–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_ready_for_account_data_times.rs`.

Independent local fixture `READY-EMPTY` verifies exact zero-byte body and
trailing-byte rejection.

```text
(empty body)
```

Native `Script_ReadyForAccountDataTimes` sends the opcode with no body writes;
AzerothCore `HandleReadyForAccountDataTimes`, `MiscHandler.cpp:1624–1629`,
ignores body. Matches pinned wow_messages. See
[SPEC-070 native review](../../docs/evidence/spec-070-native-review.md).
