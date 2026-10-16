# SPEC-020: Movement controls and acknowledgements

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-019](implemented/SPEC-019-player-movement.md). Numeric implementation order still applies.

## Goal

Cover forced speed/rate/root/gravity/fly/hover/water-walk/collision controls, acknowledgements and active-mover metadata.

## Scope

Own the following 98 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x000D` | `CMSG_MOVE_CHARACTER_CHEAT` | C→S | catalog-only |
| `0x000E` | `SMSG_MOVE_CHARACTER_CHEAT` | S→C | catalog-only |
| `0x00B6` | `MSG_MOVE_START_BACKWARD` | C↔S | gt-layout; MSG review |
| `0x00C4` | `MSG_MOVE_TOGGLE_LOGGING` | unresolved MSG | catalog-only |
| `0x00C8` | `MSG_MOVE_TOGGLE_FALL_LOGGING` | unresolved MSG | catalog-only |
| `0x00CC` | `MSG_MOVE_SET_RUN_SPEED_CHEAT` | unresolved MSG | catalog-only |
| `0x00CD` | `MSG_MOVE_SET_RUN_SPEED` | unresolved MSG | catalog-only |
| `0x00CE` | `MSG_MOVE_SET_RUN_BACK_SPEED_CHEAT` | unresolved MSG | catalog-only |
| `0x00CF` | `MSG_MOVE_SET_RUN_BACK_SPEED` | unresolved MSG | catalog-only |
| `0x00D0` | `MSG_MOVE_SET_WALK_SPEED_CHEAT` | unresolved MSG | catalog-only |
| `0x00D1` | `MSG_MOVE_SET_WALK_SPEED` | unresolved MSG | catalog-only |
| `0x00D2` | `MSG_MOVE_SET_SWIM_SPEED_CHEAT` | unresolved MSG | catalog-only |
| `0x00D3` | `MSG_MOVE_SET_SWIM_SPEED` | unresolved MSG | catalog-only |
| `0x00D4` | `MSG_MOVE_SET_SWIM_BACK_SPEED_CHEAT` | unresolved MSG | catalog-only |
| `0x00D5` | `MSG_MOVE_SET_SWIM_BACK_SPEED` | unresolved MSG | catalog-only |
| `0x00D6` | `MSG_MOVE_SET_ALL_SPEED_CHEAT` | unresolved MSG | catalog-only |
| `0x00D7` | `MSG_MOVE_SET_TURN_RATE_CHEAT` | unresolved MSG | catalog-only |
| `0x00D8` | `MSG_MOVE_SET_TURN_RATE` | unresolved MSG | catalog-only |
| `0x00D9` | `MSG_MOVE_TOGGLE_COLLISION_CHEAT` | unresolved MSG | catalog-only |
| `0x00DE` | `SMSG_MOVE_WATER_WALK` | S→C | gt-layout |
| `0x00DF` | `SMSG_MOVE_LAND_WALK` | S→C | gt-layout |
| `0x00E0` | `CMSG_MOVE_CHARM_PORT_CHEAT` | C→S | catalog-only |
| `0x00E1` | `CMSG_MOVE_SET_RAW_POSITION` | C→S | gt-layout |
| `0x00E2` | `SMSG_FORCE_RUN_SPEED_CHANGE` | S→C | gt-layout |
| `0x00E3` | `CMSG_FORCE_RUN_SPEED_CHANGE_ACK` | C→S | gt-layout |
| `0x00E4` | `SMSG_FORCE_RUN_BACK_SPEED_CHANGE` | S→C | gt-layout |
| `0x00E5` | `CMSG_FORCE_RUN_BACK_SPEED_CHANGE_ACK` | C→S | gt-layout |
| `0x00E6` | `SMSG_FORCE_SWIM_SPEED_CHANGE` | S→C | gt-layout |
| `0x00E7` | `CMSG_FORCE_SWIM_SPEED_CHANGE_ACK` | C→S | gt-layout |
| `0x00E8` | `SMSG_FORCE_MOVE_ROOT` | S→C | gt-layout |
| `0x00E9` | `CMSG_FORCE_MOVE_ROOT_ACK` | C→S | gt-layout |
| `0x00EA` | `SMSG_FORCE_MOVE_UNROOT` | S→C | gt-layout |
| `0x00EB` | `CMSG_FORCE_MOVE_UNROOT_ACK` | C→S | gt-layout |
| `0x00EC` | `MSG_MOVE_ROOT` | S→C | gt-layout; MSG review |
| `0x00ED` | `MSG_MOVE_UNROOT` | S→C | gt-layout; MSG review |
| `0x00EF` | `SMSG_MOVE_KNOCK_BACK` | S→C | gt-layout |
| `0x00F0` | `CMSG_MOVE_KNOCK_BACK_ACK` | C→S | gt-layout |
| `0x00F1` | `MSG_MOVE_KNOCK_BACK` | S→C | gt-layout; MSG review |
| `0x00F2` | `SMSG_MOVE_FEATHER_FALL` | S→C | gt-layout |
| `0x00F3` | `SMSG_MOVE_NORMAL_FALL` | S→C | gt-layout |
| `0x00F4` | `SMSG_MOVE_SET_HOVER` | S→C | gt-layout |
| `0x00F5` | `SMSG_MOVE_UNSET_HOVER` | S→C | gt-layout |
| `0x00F6` | `CMSG_MOVE_HOVER_ACK` | C→S | gt-layout |
| `0x00F7` | `MSG_MOVE_HOVER` | C↔S | gt-layout; MSG review |
| `0x0159` | `SMSG_CLIENT_CONTROL_UPDATE` | S→C | gt-layout |
| `0x0194` | `CMSG_QUESTLOG_REMOVE_QUEST` | C→S | gt-layout |
| `0x0257` | `CMSG_AUCTION_REMOVE_ITEM` | C→S | gt-layout |
| `0x026A` | `CMSG_SET_ACTIVE_MOVER` | C→S | gt-layout |
| `0x02B0` | `MSG_MOVE_FEATHER_FALL` | S→C | gt-layout; MSG review |
| `0x02B1` | `MSG_MOVE_WATER_WALK` | C↔S | gt-layout; MSG review |
| `0x02CA` | `CMSG_MOVE_FALL_RESET` | C→S | gt-layout |
| `0x02CE` | `CMSG_MOVE_TIME_SKIPPED` | C→S | gt-layout |
| `0x02CF` | `CMSG_MOVE_FEATHER_FALL_ACK` | C→S | gt-layout |
| `0x02D0` | `CMSG_MOVE_WATER_WALK_ACK` | C→S | gt-layout |
| `0x02D1` | `CMSG_MOVE_NOT_ACTIVE_MOVER` | C→S | gt-layout |
| `0x02D8` | `CMSG_MOVE_START_SWIM_CHEAT` | C→S | catalog-only |
| `0x02D9` | `CMSG_MOVE_STOP_SWIM_CHEAT` | C→S | catalog-only |
| `0x02DA` | `SMSG_FORCE_WALK_SPEED_CHANGE` | S→C | gt-layout |
| `0x02DB` | `CMSG_FORCE_WALK_SPEED_CHANGE_ACK` | C→S | gt-layout |
| `0x02DC` | `SMSG_FORCE_SWIM_BACK_SPEED_CHANGE` | S→C | gt-layout |
| `0x02DD` | `CMSG_FORCE_SWIM_BACK_SPEED_CHANGE_ACK` | C→S | gt-layout |
| `0x02DE` | `SMSG_FORCE_TURN_RATE_CHANGE` | S→C | gt-layout |
| `0x02DF` | `CMSG_FORCE_TURN_RATE_CHANGE_ACK` | C→S | gt-layout |
| `0x0319` | `MSG_MOVE_TIME_SKIPPED` | S→C | gt-layout; MSG review |
| `0x033E` | `SMSG_MOVE_SET_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY` | S→C | catalog-only |
| `0x033F` | `SMSG_MOVE_UNSET_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY` | S→C | catalog-only |
| `0x0340` | `CMSG_MOVE_SET_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY_ACK` | C→S | gt-layout |
| `0x0341` | `MSG_MOVE_START_SWIM_CHEAT` | unresolved MSG | catalog-only |
| `0x0342` | `MSG_MOVE_STOP_SWIM_CHEAT` | unresolved MSG | catalog-only |
| `0x0343` | `SMSG_MOVE_SET_CAN_FLY` | S→C | gt-layout |
| `0x0344` | `SMSG_MOVE_UNSET_CAN_FLY` | S→C | gt-layout |
| `0x0345` | `CMSG_MOVE_SET_CAN_FLY_ACK` | C→S | gt-layout |
| `0x0346` | `CMSG_MOVE_SET_FLY` | C→S | gt-layout |
| `0x037D` | `MSG_MOVE_SET_FLIGHT_SPEED_CHEAT` | unresolved MSG | catalog-only |
| `0x037E` | `MSG_MOVE_SET_FLIGHT_SPEED` | S→C | gt-layout; MSG review |
| `0x037F` | `MSG_MOVE_SET_FLIGHT_BACK_SPEED_CHEAT` | unresolved MSG | catalog-only |
| `0x0380` | `MSG_MOVE_SET_FLIGHT_BACK_SPEED` | C↔S | gt-layout; MSG review |
| `0x0381` | `SMSG_FORCE_FLIGHT_SPEED_CHANGE` | S→C | gt-layout |
| `0x0382` | `CMSG_FORCE_FLIGHT_SPEED_CHANGE_ACK` | C→S | gt-layout |
| `0x0383` | `SMSG_FORCE_FLIGHT_BACK_SPEED_CHANGE` | S→C | gt-layout |
| `0x0384` | `CMSG_FORCE_FLIGHT_BACK_SPEED_CHANGE_ACK` | C→S | gt-layout |
| `0x038D` | `CMSG_MOVE_CHNG_TRANSPORT` | C→S | gt-layout |
| `0x03AB` | `CMSG_MOVE_SET_RUN_SPEED` | C→S | catalog-only |
| `0x03AD` | `MSG_MOVE_UPDATE_CAN_FLY` | S→C | gt-layout; MSG review |
| `0x045A` | `MSG_MOVE_SET_PITCH_RATE_CHEAT` | unresolved MSG | catalog-only |
| `0x045B` | `MSG_MOVE_SET_PITCH_RATE` | S→C | gt-layout; MSG review |
| `0x045C` | `SMSG_FORCE_PITCH_RATE_CHANGE` | S→C | gt-layout |
| `0x045D` | `CMSG_FORCE_PITCH_RATE_CHANGE_ACK` | C→S | catalog-only |
| `0x048A` | `CMSG_REMOVE_GLYPH` | C→S | gt-layout |
| `0x04C5` | `CMSG_GM_REMOVE_ACHIEVEMENT` | C→S | catalog-only |
| `0x04CE` | `SMSG_MOVE_GRAVITY_DISABLE` | S→C | gt-layout |
| `0x04CF` | `CMSG_MOVE_GRAVITY_DISABLE_ACK` | C→S | gt-layout |
| `0x04D0` | `SMSG_MOVE_GRAVITY_ENABLE` | S→C | gt-layout |
| `0x04D1` | `CMSG_MOVE_GRAVITY_ENABLE_ACK` | C→S | gt-layout |
| `0x04D2` | `MSG_MOVE_GRAVITY_CHNG` | S→C | gt-layout; MSG review |
| `0x0516` | `SMSG_MOVE_SET_COLLISION_HGT` | S→C | gt-layout |
| `0x0517` | `CMSG_MOVE_SET_COLLISION_HGT_ACK` | C→S | gt-layout |
| `0x0518` | `MSG_MOVE_SET_COLLISION_HGT` | unresolved MSG | catalog-only |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Distinguish server command counters, client acknowledgement counters, GUIDs, and movement-info blocks. Similar speed opcodes may have different field order or empty/server-only forms.
- Speed/rate/height fields preserve f32 wire bits; acknowledge messages derive conditional movement fields from SPEC-018, not from a guessed common six-byte prefix.
- Movement permission masks and extra unknown bits remain raw-preserving. Matching counters, rejecting impossible speed, active-mover eligibility, and anticheat decisions are outside codecs.
- Catalog-only pitch/collision/swim-transition and historical logging/cheat slots remain explicit evidence obligations. A missing server handler does not prove a missing wire body.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Fixture matrix pairs every server control with each relevant client ACK, with different high GUID bytes and counters to detect accidental field exchange.
- Test each speed/rate/height scalar with signed zero and representative wire values, plus all movement conditional tails and wrong directions.
- Regression: fly/hover/root/gravity toggles are distinct opcodes, not one enum bit selecting an assumed shared payload.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/MovementHandler.cpp`
- `src/server/game/Entities/Unit/Unit.cpp`

Blocking rows (32):

- `0x000D` `CMSG_MOVE_CHARACTER_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x000E` `SMSG_MOVE_CHARACTER_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00C4` `MSG_MOVE_TOGGLE_LOGGING` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00C8` `MSG_MOVE_TOGGLE_FALL_LOGGING` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00CC` `MSG_MOVE_SET_RUN_SPEED_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00CD` `MSG_MOVE_SET_RUN_SPEED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00CE` `MSG_MOVE_SET_RUN_BACK_SPEED_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00CF` `MSG_MOVE_SET_RUN_BACK_SPEED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00D0` `MSG_MOVE_SET_WALK_SPEED_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00D1` `MSG_MOVE_SET_WALK_SPEED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00D2` `MSG_MOVE_SET_SWIM_SPEED_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00D3` `MSG_MOVE_SET_SWIM_SPEED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00D4` `MSG_MOVE_SET_SWIM_BACK_SPEED_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00D5` `MSG_MOVE_SET_SWIM_BACK_SPEED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00D6` `MSG_MOVE_SET_ALL_SPEED_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00D7` `MSG_MOVE_SET_TURN_RATE_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00D8` `MSG_MOVE_SET_TURN_RATE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00D9` `MSG_MOVE_TOGGLE_COLLISION_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x00E0` `CMSG_MOVE_CHARM_PORT_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x02D8` `CMSG_MOVE_START_SWIM_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x02D9` `CMSG_MOVE_STOP_SWIM_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x033E` `SMSG_MOVE_SET_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x033F` `SMSG_MOVE_UNSET_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0341` `MSG_MOVE_START_SWIM_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0342` `MSG_MOVE_STOP_SWIM_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x037D` `MSG_MOVE_SET_FLIGHT_SPEED_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x037F` `MSG_MOVE_SET_FLIGHT_BACK_SPEED_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x03AB` `CMSG_MOVE_SET_RUN_SPEED` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x045A` `MSG_MOVE_SET_PITCH_RATE_CHEAT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x045D` `CMSG_FORCE_PITCH_RATE_CHANGE_ACK` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04C5` `CMSG_GM_REMOVE_ACHIEVEMENT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0518` `MSG_MOVE_SET_COLLISION_HGT` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `MSG_MOVE_START_BACKWARD` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_start_backward.wowm:13–18`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_start_backward.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
info: MovementInfo
```

### `SMSG_MOVE_WATER_WALK` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_move_water_walk.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
counter: u32
```

### `SMSG_MOVE_LAND_WALK` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_move_land_walk.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
counter: u32
```

### `CMSG_MOVE_SET_RAW_POSITION` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_set_raw_position.wowm:4–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
position: Vector4d
```

### `SMSG_FORCE_RUN_SPEED_CHANGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_force_run_speed_change.wowm:32–43`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
move_event: u32
unknown: u8
speed: f32 bits
```

### `CMSG_FORCE_RUN_SPEED_CHANGE_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_force_run_speed_change_ack.wowm:55–62`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_force_run_speed_change_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
counter: u32
info: MovementInfo
new_speed: f32 bits
```

### `SMSG_FORCE_RUN_BACK_SPEED_CHANGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_force_run_back_speed_change.wowm:3–11`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
move_event: u32
speed: f32 bits
```

### `CMSG_FORCE_RUN_BACK_SPEED_CHANGE_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_force_run_back_speed_change_ack.wowm:19–26`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_force_run_back_speed_change_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
movement_counter: u32
info: MovementInfo
new_speed: f32 bits
```

### `SMSG_FORCE_SWIM_SPEED_CHANGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_force_swim_speed_change.wowm:3–11`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
move_event: u32
speed: f32 bits
```

### `CMSG_FORCE_SWIM_SPEED_CHANGE_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_force_swim_speed_change_ack.wowm:19–26`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_force_swim_speed_change_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
counter: u32
info: MovementInfo
new_speed: f32 bits
```

### `SMSG_FORCE_MOVE_ROOT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_force_move_root.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_force_move_root.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
counter: u32
```

### `CMSG_FORCE_MOVE_ROOT_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_force_move_root_ack.wowm:17–23`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_force_move_root_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
movement_counter: u32
info: MovementInfo
```

### `SMSG_FORCE_MOVE_UNROOT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_force_move_unroot.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_force_move_unroot.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
counter: u32
```

### `CMSG_FORCE_MOVE_UNROOT_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_force_move_unroot_ack.wowm:17–23`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_force_move_unroot_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
movement_counter: u32
info: MovementInfo
```

### `MSG_MOVE_ROOT_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_root.wowm:10–14`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_root_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
info: MovementInfo
```

### `MSG_MOVE_UNROOT_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_unroot.wowm:8–12`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_unroot_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
info: MovementInfo
```

### `SMSG_MOVE_KNOCK_BACK` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_move_knock_back.wowm:3–18`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
movement_counter: u32
v_cos: f32 bits
v_sin: f32 bits
horizontal_speed: f32 bits
vertical_speed: f32 bits
```

### `CMSG_MOVE_KNOCK_BACK_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_knock_back_ack.wowm:3–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_knock_back_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
counter: u32
info: MovementInfo
```

### `MSG_MOVE_KNOCK_BACK_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_knock_back.wowm:1–10`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_knock_back_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
info: MovementInfo
sin_angle: f32 bits
cos_angle: f32 bits
x_y_speed: f32 bits
velocity: f32 bits
```

### `SMSG_MOVE_FEATHER_FALL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_move_feather_fall.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
counter: u32
```

### `SMSG_MOVE_NORMAL_FALL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_move_normal_fall.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
counter: u32
```

### `SMSG_MOVE_SET_HOVER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_move_set_hover.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
counter: u32
```

### `SMSG_MOVE_UNSET_HOVER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_move_unset_hover.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
counter: u32
```

### `CMSG_MOVE_HOVER_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_hover_ack.wowm:3–10`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_hover_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
counter: u32
info: MovementInfo
is_applied: u32
```

### `MSG_MOVE_HOVER` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_hover.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_hover.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
info: MovementInfo
```

### `SMSG_CLIENT_CONTROL_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_client_control_update.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
allow_movement: Bool<u8>
```

### `CMSG_QUESTLOG_REMOVE_QUEST` (C→S declaration)

Definition: `wow_message_parser/wowm/world/quest/cmsg_questlog_remove_quest.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
slot: u8
```

### `CMSG_AUCTION_REMOVE_ITEM` (C→S declaration)

Definition: `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_remove_item.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
auctioneer: Guid<u64>
auction_id: u32
```

### `CMSG_SET_ACTIVE_MOVER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/client_set/cmsg_set_active_mover.wowm:2–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `MSG_MOVE_FEATHER_FALL_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_feather_fall.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_feather_fall_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_WATER_WALK` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_water_walk.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_water_walk.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
info: MovementInfo
```

### `CMSG_MOVE_FALL_RESET` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_fall_reset.wowm:13–17`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_fall_reset.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
info: MovementInfo
```

### `CMSG_MOVE_TIME_SKIPPED` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_time_skipped_3_3_5.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_time_skipped.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
lag: u32
```

### `CMSG_MOVE_FEATHER_FALL_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_feather_fall_ack.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_feather_fall_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
movement_counter: u32
info: MovementInfo
apply: u32
```

### `CMSG_MOVE_WATER_WALK_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_water_walk_ack.wowm:3–10`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_water_walk_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
movement_counter: u32
info: MovementInfo
apply: u32
```

### `CMSG_MOVE_NOT_ACTIVE_MOVER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_not_active_mover.wowm:3–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_not_active_mover.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
old_mover: Guid<u64>
info: MovementInfo
```

### `SMSG_FORCE_WALK_SPEED_CHANGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_force_walk_speed_change.wowm:3–11`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
move_event: u32
speed: f32 bits
```

### `CMSG_FORCE_WALK_SPEED_CHANGE_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_force_walk_speed_change_ack.wowm:19–26`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_force_walk_speed_change_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
counter: u32
info: MovementInfo
new_speed: f32 bits
```

### `SMSG_FORCE_SWIM_BACK_SPEED_CHANGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_force_swim_back_speed_change.wowm:3–11`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
move_event: u32
speed: f32 bits
```

### `CMSG_FORCE_SWIM_BACK_SPEED_CHANGE_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_force_swim_back_speed_change_ack.wowm:19–26`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_force_swim_back_speed_change_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
counter: u32
info: MovementInfo
new_speed: f32 bits
```

### `SMSG_FORCE_TURN_RATE_CHANGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_force_turn_rate_change.wowm:3–11`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
move_event: u32
speed: f32 bits
```

### `CMSG_FORCE_TURN_RATE_CHANGE_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_force_turn_rate_change_ack.wowm:19–26`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_force_turn_rate_change_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
counter: u32
info: MovementInfo
new_speed: f32 bits
```

### `MSG_MOVE_TIME_SKIPPED_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_time_skipped.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
time_skipped: u32
```

### `CMSG_MOVE_SET_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_set_can_transition_between_swim_and_fly_ack.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_set_can_transition_between_swim_and_fly_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
unknown1: u32
info: MovementInfo
unknown2: u32
```

### `SMSG_MOVE_SET_CAN_FLY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_move_set_can_fly.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
counter: u32
```

### `SMSG_MOVE_UNSET_CAN_FLY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_move_unset_can_fly.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
counter: u32
```

### `CMSG_MOVE_SET_CAN_FLY_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_set_can_fly_ack.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_set_can_fly_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
counter: u32
info: MovementInfo
applied: Bool<u32>
```

### `CMSG_MOVE_SET_FLY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_set_fly.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_set_fly.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
info: MovementInfo
```

### `MSG_MOVE_SET_FLIGHT_SPEED_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_set_flight_speed.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_set_flight_speed_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
info: MovementInfo
new_speed: f32 bits
```

### `MSG_MOVE_SET_FLIGHT_BACK_SPEED` (C↔S candidate declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_set_flight_back_speed.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_set_flight_back_speed.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
info: MovementInfo
new_speed: f32 bits
```

### `SMSG_FORCE_FLIGHT_SPEED_CHANGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_force_flight_speed_change.wowm:1–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
move_event: u32
speed: f32 bits
```

### `CMSG_FORCE_FLIGHT_SPEED_CHANGE_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_force_flight_speed_change_ack.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_force_flight_speed_change_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
counter: u32
info: MovementInfo
new_speed: f32 bits
```

### `SMSG_FORCE_FLIGHT_BACK_SPEED_CHANGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_force_flight_back_speed_change.wowm:1–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
move_event: u32
speed: f32 bits
```

### `CMSG_FORCE_FLIGHT_BACK_SPEED_CHANGE_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_force_flight_back_speed_change_ack.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_force_flight_back_speed_change_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
counter: u32
info: MovementInfo
new_speed: f32 bits
```

### `CMSG_MOVE_CHNG_TRANSPORT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_chng_transport.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_chng_transport.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
info: MovementInfo
```

### `MSG_MOVE_UPDATE_CAN_FLY_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_update_can_fly.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_update_can_fly_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
info: MovementInfo
```

### `MSG_MOVE_SET_PITCH_RATE_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_set_pitch_rate.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_set_pitch_rate_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
info: MovementInfo
new_speed: f32 bits
```

### `SMSG_FORCE_PITCH_RATE_CHANGE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_force_pitch_rate_change.wowm:1–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_force_pitch_rate_change.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
move_event: u32
speed: f32 bits
```

### `CMSG_REMOVE_GLYPH` (C→S declaration)

Definition: `wow_message_parser/wowm/world/spell/cmsg_remove_glyph.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_remove_glyph.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
glyph: u32
```

### `SMSG_MOVE_GRAVITY_DISABLE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_move_gravity_disable.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_move_gravity_disable.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unit: PackedGuid
movement_counter: u32
```

### `CMSG_MOVE_GRAVITY_DISABLE_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_gravity_disable_ack.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_gravity_disable_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
unknown: u32
info: MovementInfo
```

### `SMSG_MOVE_GRAVITY_ENABLE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_move_gravity_enable.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_move_gravity_enable.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unit: PackedGuid
movement_counter: u32
```

### `CMSG_MOVE_GRAVITY_ENABLE_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_gravity_enable_ack.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_gravity_enable_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
unknown: u32
info: MovementInfo
```

### `MSG_MOVE_GRAVITY_CHNG_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/msg/msg_move_gravity_chng.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_move_gravity_chng_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
info: MovementInfo
```

### `SMSG_MOVE_SET_COLLISION_HGT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_move_set_collision_hgt.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_move_set_collision_hgt.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unit: PackedGuid
packet_counter: u32
collision_height: f32 bits
```

### `CMSG_MOVE_SET_COLLISION_HGT_ACK` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_set_collision_hgt_ack.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_set_collision_hgt_ack.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: PackedGuid
movement_counter: u32
info: MovementInfo
new_height: f32 bits
```
