# SPEC-019: Player movement messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-018](implemented/SPEC-018-movement-info.md). Numeric implementation order still applies.

## Goal

Cover start/stop, strafe/turn/pitch, jump/fall, swim/ascend/descend and heartbeat packet directions.

## Scope

Own the following 24 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x00B5` | `MSG_MOVE_START_FORWARD` | C↔S | gt-layout; MSG review |
| `0x00B7` | `MSG_MOVE_STOP` | C↔S | gt-layout; MSG review |
| `0x00B8` | `MSG_MOVE_START_STRAFE_LEFT` | C↔S | gt-layout; MSG review |
| `0x00B9` | `MSG_MOVE_START_STRAFE_RIGHT` | C↔S | gt-layout; MSG review |
| `0x00BA` | `MSG_MOVE_STOP_STRAFE` | C↔S | gt-layout; MSG review |
| `0x00BB` | `MSG_MOVE_JUMP` | C↔S | gt-layout; MSG review |
| `0x00BC` | `MSG_MOVE_START_TURN_LEFT` | C↔S | gt-layout; MSG review |
| `0x00BD` | `MSG_MOVE_START_TURN_RIGHT` | C↔S | gt-layout; MSG review |
| `0x00BE` | `MSG_MOVE_STOP_TURN` | C↔S | gt-layout; MSG review |
| `0x00BF` | `MSG_MOVE_START_PITCH_UP` | C↔S | gt-layout; MSG review |
| `0x00C0` | `MSG_MOVE_START_PITCH_DOWN` | C↔S | gt-layout; MSG review |
| `0x00C1` | `MSG_MOVE_STOP_PITCH` | C↔S | gt-layout; MSG review |
| `0x00C2` | `MSG_MOVE_SET_RUN_MODE` | C↔S | gt-layout; MSG review |
| `0x00C3` | `MSG_MOVE_SET_WALK_MODE` | C↔S | gt-layout; MSG review |
| `0x00C9` | `MSG_MOVE_FALL_LAND` | C↔S | gt-layout; MSG review |
| `0x00CA` | `MSG_MOVE_START_SWIM` | C↔S | gt-layout; MSG review |
| `0x00CB` | `MSG_MOVE_STOP_SWIM` | C↔S | gt-layout; MSG review |
| `0x00DA` | `MSG_MOVE_SET_FACING` | C↔S | gt-layout; MSG review |
| `0x00DB` | `MSG_MOVE_SET_PITCH` | C↔S | gt-layout; MSG review |
| `0x00EE` | `MSG_MOVE_HEARTBEAT` | C↔S | gt-layout; MSG review |
| `0x034A` | `MSG_MOVE_UPDATE_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY` | unresolved MSG | catalog-only |
| `0x0359` | `MSG_MOVE_START_ASCEND` | C↔S | gt-layout; MSG review |
| `0x035A` | `MSG_MOVE_STOP_ASCEND` | C↔S | gt-layout; MSG review |
| `0x03A7` | `MSG_MOVE_START_DESCEND` | C↔S | gt-layout; MSG review |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Apply the reviewed SPEC-018 movement structure and message-specific GUID placement to every assigned opcode. Identical layouts still need distinct public opcode identity and fixtures.
- Client and server versions of MSG packets are validated separately. Do not assume an echo body is byte-identical or that every MSG opcode is bidirectional.
- No movement simulation, timestamp plausibility checks, speed enforcement, map/transport lookup, or position normalization. Framing distinguishes concatenated movement messages without shared cursor overread.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent client and server fixtures for each opcode family use a nontrivial packed GUID and conditional movement state.
- Swap only the opcode across otherwise identical payloads; verify the public variant and encoded opcode without changing movement bytes.
- Test wrong-direction dispatch, optional-branch truncation, preservation of multiple movement bits, and heartbeat with asymmetric timestamp/coordinates.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/MovementHandler.cpp`

Blocking rows (1):

- `0x034A` `MSG_MOVE_UPDATE_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `MSG_MOVE_START_FORWARD` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_start_forward.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_start_forward.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_STOP` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_stop.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_stop.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_START_STRAFE_LEFT` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_start_strafe_left.wowm:39–44`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_start_strafe_left.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_START_STRAFE_RIGHT` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_start_strafe_right.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_start_strafe_right.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_STOP_STRAFE` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_stop_strafe.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_stop_strafe.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_JUMP` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_jump.wowm:47–52`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_jump.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_START_TURN_LEFT` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_start_turn_left.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_start_turn_left.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_START_TURN_RIGHT` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_start_turn_right.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_start_turn_right.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_STOP_TURN` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_stop_turn.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_stop_turn.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_START_PITCH_UP` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_start_pitch_up.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_start_pitch_up.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_START_PITCH_DOWN` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_start_pitch_down.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_start_pitch_down.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_STOP_PITCH` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_stop_pitch.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_stop_pitch.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_SET_RUN_MODE` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_set_run_mode.wowm:39–44`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_set_run_mode.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_SET_WALK_MODE` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_set_walk_mode.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_set_walk_mode.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_FALL_LAND` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_fall_land.wowm:39–44`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_fall_land.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_START_SWIM` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_start_swim.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_start_swim.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_STOP_SWIM` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_stop_swim.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_stop_swim.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_SET_FACING` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_set_facing.wowm:39–44`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_set_facing.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_SET_PITCH` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_set_pitch.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_set_pitch.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_HEARTBEAT` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_heartbeat.wowm:39–44`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_heartbeat.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_START_ASCEND` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_start_ascend.wowm:7–12`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_start_ascend.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_STOP_ASCEND` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_stop_ascend.wowm:7–12`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_stop_ascend.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_START_DESCEND` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_start_descend.wowm:7–12`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_start_descend.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```
