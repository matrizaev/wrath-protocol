# SPEC-022: World transfers, teleports and bind metadata

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-021](SPEC-021-monster-and-spline-movement.md). Numeric implementation order still applies.

## Goal

Cover map-transfer notifications, teleport ACKs, bind/location records and related world-entry packets.

## Scope

Own the following 19 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0008` | `CMSG_WORLD_TELEPORT` | C→S | gt-layout; native writer |
| `0x0009` | `CMSG_TELEPORT_TO_UNIT` | C→S | gt-layout |
| `0x003E` | `SMSG_NEW_WORLD` | S→C | gt-layout |
| `0x003F` | `SMSG_TRANSFER_PENDING` | S→C | gt-layout |
| `0x0040` | `SMSG_TRANSFER_ABORTED` | S→C | gt-layout |
| `0x00C5` | `MSG_MOVE_TELEPORT` | conflict; S candidate | direction-conflict |
| `0x00C6` | `MSG_MOVE_TELEPORT_CHEAT` | S→C | gt-layout; MSG review |
| `0x00C7` | `MSG_MOVE_TELEPORT_ACK` | C↔S | gt-layout; MSG review |
| `0x00DC` | `MSG_MOVE_WORLDPORT_ACK` | C↔S | gt-layout; MSG review |
| `0x0154` | `CMSG_SETDEATHBINDPOINT` | C→S | catalog-only |
| `0x0155` | `SMSG_BINDPOINTUPDATE` | S→C | gt-layout |
| `0x0156` | `CMSG_GETDEATHBINDZONE` | C→S | catalog-only |
| `0x0157` | `SMSG_BINDZONEREPLY` | S→C | catalog-only |
| `0x0158` | `SMSG_PLAYERBOUND` | S→C | gt-layout |
| `0x01B5` | `CMSG_BINDER_ACTIVATE` | C→S | gt-layout |
| `0x0200` | `SMSG_LFG_TELEPORT_DENIED` | S→C | gt-layout |
| `0x02EB` | `SMSG_BINDER_CONFIRM` | S→C | gt-layout |
| `0x032E` | `MSG_DELAY_GHOST_TELEPORT` | unresolved MSG | catalog-only |
| `0x0370` | `CMSG_LFG_TELEPORT` | C→S | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Transfer-pending optional transport data is selected by the actual payload contract; transfer-aborted reasons select different tails. New-world map/position/orientation fields use fixed Wrath widths.
- `CMSG_WORLD_TELEPORT` (`0x0008`) emits u32 milliseconds, u32 map, raw u64 unknown (native writer emits eight zero octets), then four f32 XYZO values: 32 bytes. Native `CCommand_WorldTeleport` writer and wow_messages agree. AzerothCore's reader consumes only 24 bytes and therefore shifts position interpretation; record server divergence, do not adopt that shorter shape.
- Teleport request/ACK forms have direction-specific packed GUID, sequence, timestamp and movement fields. MSG_MOVE_WORLDPORT_ACK is separately evidenced as opcode-only, not a teleport structure with zeros.
- Blocking direction issue at MSG_MOVE_TELEPORT 0x00C5: the gtker name/comment describes server data but its declaration/dispatch is client-side. Inspect matching client captures and server send sites before admitting a direction.
- No destination-map availability, transfer state machine, bind eligibility, transport route selection or permission checks. World teleports and unit teleports preserve valid wire metadata regardless of application authorization.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Test transport-present/absent transfer-pending packets and every abort-reason tail with exact independent bytes.
- Freeze distinct client/server teleport ACK fixtures; test counter/timestamp order and no tail for worldport ACK.
- Test the 32-byte native `CMSG_WORLD_TELEPORT` writer fixture independently; retain the 24-byte AC-reader shape only as a documented source-divergence candidate. Add an explicit direction-resolution regression for 0x00C5. Old-build comments and handler STATUS_NEVER cannot settle it alone.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/MovementHandler.cpp`
- Original client `CCommand_WorldTeleport` at `0x00407210–0x00407511` serializes milliseconds, map, two zero u32 words and four f32s, then sends through `NetClient::Send`; native client SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- `src/server/game/Entities/Player/Player.cpp`
- `wow_message_parser/wowm/world/movement/msg/msg_move_teleport.wowm`

Blocking rows (5):

- `0x00C5` `MSG_MOVE_TELEPORT` — direction-conflict; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0154` `CMSG_SETDEATHBINDPOINT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0156` `CMSG_GETDEATHBINDZONE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0157` `SMSG_BINDZONEREPLY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x032E` `MSG_DELAY_GHOST_TELEPORT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `CMSG_WORLD_TELEPORT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_world_teleport_3_3_5.wowm:5–12`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_world_teleport.rs`.

Attached source fixture cases: 2; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
time: Milliseconds
map: Map<u32; numeric catalog>
unknown: u64
position: Vector4d
```

### `CMSG_TELEPORT_TO_UNIT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_teleport_to_unit.wowm:2–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
name: CString<NUL>
```

### `SMSG_NEW_WORLD` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_new_world.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_new_world.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
map: Map<u32; numeric catalog>
position: Vector4d
```

### `SMSG_TRANSFER_PENDING` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_transfer_pending.wowm:1–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_transfer_pending.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
map: Map<u32; numeric catalog>
optional tail has_transport (review presence selector):
    transport: u32
    transport_map: Map<u32; numeric catalog>
```

### `SMSG_TRANSFER_ABORTED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_transfer_aborted.wowm:91–102`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_transfer_aborted.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
map: Map<u32; numeric catalog>
reason: TransferAbortReason<u8; numeric catalog>
if selector(reason; INSUFFICIENT_EXPANSION_LEVEL, DIFFICULTY_NOT_AVAILABLE, UNIQUE_MESSAGE):
    difficulty: DungeonDifficulty<u8; numeric catalog>
```

### `MSG_MOVE_TELEPORT_Server` (C→S declaration)

**Direction disputed; declaration is not admitted direction evidence.**

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_teleport.wowm:2–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_teleport_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_TELEPORT_CHEAT_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_teleport_cheat.wowm:2–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
position: Vector4d
```

### `MSG_MOVE_TELEPORT_ACK_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_teleport_ack.wowm:2–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
movement_counter: u32
time: Milliseconds
```

### `MSG_MOVE_TELEPORT_ACK_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_teleport_ack.wowm:12–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_teleport_ack_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
movement_counter: u32
info: MovementInfo
```

### `MSG_MOVE_WORLDPORT_ACK` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_worldport_ack.wowm:6–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_BINDPOINTUPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_bindpointupdate.wowm:2–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_bindpointupdate.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
position: Vector3d
map: Map<u32; numeric catalog>
area: Area<u32; numeric catalog>
```

### `SMSG_PLAYERBOUND` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_playerbound.wowm:3–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_playerbound.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
area: Area<u32; numeric catalog>
```

### `CMSG_BINDER_ACTIVATE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/item/cmsg_binder_activate.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_LFG_TELEPORT_DENIED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/lfg/smsg_lfg_teleport_denied.wowm:13–17`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_lfg_teleport_denied.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
error: LfgTeleportError<u32; numeric catalog>
```

### `SMSG_BINDER_CONFIRM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/item/smsg_binder_confirm.wowm:7–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_binder_confirm.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
area: Area<u32; numeric catalog>
```

### `CMSG_LFG_TELEPORT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/lfg/cmsg_lfg_teleport.wowm:8–12`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_lfg_teleport.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
location: LfgTeleportLocation<u8; numeric catalog>
```
