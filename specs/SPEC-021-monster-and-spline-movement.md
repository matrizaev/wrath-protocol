# SPEC-021: Monster and spline movement

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-020](implemented/SPEC-020-movement-control-and-acknowledgements.md). Numeric implementation order still applies.

## Goal

Cover monster/transport paths and spline speed/mode/state notifications.

## Scope

Own the following 29 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x00DD` | `SMSG_MONSTER_MOVE` | S→C | gt-layout |
| `0x02AE` | `SMSG_MONSTER_MOVE_TRANSPORT` | S→C | gt-layout |
| `0x02C9` | `CMSG_MOVE_SPLINE_DONE` | C→S | gt-layout |
| `0x02FE` | `SMSG_SPLINE_SET_RUN_SPEED` | S→C | gt-layout |
| `0x02FF` | `SMSG_SPLINE_SET_RUN_BACK_SPEED` | S→C | gt-layout |
| `0x0300` | `SMSG_SPLINE_SET_SWIM_SPEED` | S→C | gt-layout |
| `0x0301` | `SMSG_SPLINE_SET_WALK_SPEED` | S→C | gt-layout |
| `0x0302` | `SMSG_SPLINE_SET_SWIM_BACK_SPEED` | S→C | gt-layout |
| `0x0303` | `SMSG_SPLINE_SET_TURN_RATE` | S→C | gt-layout |
| `0x0304` | `SMSG_SPLINE_MOVE_UNROOT` | S→C | gt-layout |
| `0x0305` | `SMSG_SPLINE_MOVE_FEATHER_FALL` | S→C | gt-layout |
| `0x0306` | `SMSG_SPLINE_MOVE_NORMAL_FALL` | S→C | gt-layout |
| `0x0307` | `SMSG_SPLINE_MOVE_SET_HOVER` | S→C | gt-layout |
| `0x0308` | `SMSG_SPLINE_MOVE_UNSET_HOVER` | S→C | gt-layout |
| `0x0309` | `SMSG_SPLINE_MOVE_WATER_WALK` | S→C | gt-layout |
| `0x030A` | `SMSG_SPLINE_MOVE_LAND_WALK` | S→C | gt-layout |
| `0x030B` | `SMSG_SPLINE_MOVE_START_SWIM` | S→C | gt-layout |
| `0x030C` | `SMSG_SPLINE_MOVE_STOP_SWIM` | S→C | gt-layout |
| `0x030D` | `SMSG_SPLINE_MOVE_SET_RUN_MODE` | S→C | gt-layout |
| `0x030E` | `SMSG_SPLINE_MOVE_SET_WALK_MODE` | S→C | gt-layout |
| `0x031A` | `SMSG_SPLINE_MOVE_ROOT` | S→C | gt-layout |
| `0x0385` | `SMSG_SPLINE_SET_FLIGHT_SPEED` | S→C | gt-layout |
| `0x0386` | `SMSG_SPLINE_SET_FLIGHT_BACK_SPEED` | S→C | gt-layout |
| `0x0388` | `SMSG_FLIGHT_SPLINE_SYNC` | S→C | gt-layout |
| `0x0422` | `SMSG_SPLINE_MOVE_SET_FLYING` | S→C | gt-layout |
| `0x0423` | `SMSG_SPLINE_MOVE_UNSET_FLYING` | S→C | gt-layout |
| `0x045E` | `SMSG_SPLINE_SET_PITCH_RATE` | S→C | native handler; AC writer |
| `0x04D3` | `SMSG_SPLINE_MOVE_GRAVITY_DISABLE` | S→C | gt-layout |
| `0x04D4` | `SMSG_SPLINE_MOVE_GRAVITY_ENABLE` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Monster move type selects normal/stop/facing-point/facing-target/facing-angle branches. STOP ends immediately after its selector: no spline flags, duration, count or path follows. Every other admitted selector requires movement data. Model these alternatives so STOP-with-tail and moving-without-data are unrepresentable.
- Transport prefix is mover packed GUID, transport packed GUID, signed `i8` seat, then the ordinary `u8` unknown field. Do not omit the seat or reinterpret it as the unknown field.
- `SMSG_SPLINE_SET_PITCH_RATE` (`0x045E`, S→C) body is packed unit GUID followed by one `f32` rate. Native client registers opcode to a reader that consumes those fields in that order; AzerothCore NPC speed writer agrees. Preserve raw float bits; application speed validity is not codec policy. Native reader evidence does not establish trailing-byte acceptance; complete codec rejects trailing bytes under shared contract.
- Movement data starts with raw `u32` spline flags. `ANIMATION=0x00200000`, not `ENTER_CYCLE=0x00100000`, selects `u8 animation_id` plus `u32 animation_start_time`. Then comes `u32 duration`; `PARABOLIC=0x00000800` independently selects `f32 vertical_acceleration` plus `u32 effect_start_time`. Combined bits require both tails in that order; gameplay helper restrictions are not wire validation.
- Either `FLYING=0x00002000` or `CATMULLROM=0x00040000` selects full XYZ `f32` vectors; native uses any-bit semantics, not equality or all-bit semantics. For count greater than zero it reads exactly count vectors. In packed mode, count zero still selects one full destination vector; positive counts select that destination followed by count-minus-one packed midpoint-offset words. Smooth mode reads one initial full vector before the native `count <= 1` branch, including count zero. AC's validated `MoveSplineInit::Launch` requires path size > 1; CatmullRom storage/count formulas make emitted count positive for cyclic and noncyclic paths. Normal AC output cannot produce smooth count zero; preserve native receive shape without claiming a server writer. Preserve unrelated/unknown flag bits.
- Packed offsets use signed 11/11/10-bit X/Y/Z components scaled by `0.25`. Sign-extend before scaling; quantize encodable finite offsets toward zero and reject out-of-range components instead of wrapping. Keep destination and midpoint offsets distinct from full-vector path nodes. Absolute-node reconstruction is not the wire representation.
- For count `n > 0`, path size including count is `4 + 12*n` for full paths and `4 + 12 + 4*(n-1)` for packed paths. Native `CGUnit_C__OnMonsterMove` also reads a full destination after a packed-path count of zero, matching AzerothCore `WriteLinearPath`; zero-count linear size is therefore 16 bytes, not four. Native smooth mode reads one initial vector at count zero. AC normal `Launch` cannot emit that count: `Validate` requires path size > 1, and `SplineBase::InitCatmullRom` plus writer count arithmetic yields at least one noncyclic node and at least two cyclic nodes. Count-zero smooth receive layout is resolved; no native server writer or observed sender is claimed. Check arithmetic and remaining payload before allocating/looping. Do not copy the oracle's allocation cap as a native limit.
- Preserve flags, timing/ID words and transport fields without enforcing path feasibility or spline execution policy. Animation/parabolic effect-start words are integer milliseconds (`i32` storage in AzerothCore); the fork's `u32` declaration is a lossless raw-word representation, not proof of unsigned-only semantics. Preserve high-bit words with bit-preserving signed observations, never numeric float conversion. Retain IEEE-754 words for uncompressed coordinates where the reviewed wire contract permits them.
- SPEC-013 owns compressed/compound outer envelopes. SPEC-026 owns the distinct create-object spline layout written by AzerothCore `PacketBuilder::WriteCreate`; never substitute this monster-move body for that structure. Only independently reviewed primitive helpers may be shared.

Confirmed fixes and independent regression fixture IDs are recorded in
[KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md). Its corrections override older
source-layout candidates. The pinned fork fixes these monster-move bodies, not
all player movement, create-object spline or generic codegen discrepancies.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze independent negative/positive packed coordinate vectors at sign-bit boundaries, with unequal components and several nodes.
- Cover every facing selector, animation/parabolic combination, cyclic path, uncompressed path and transport seat; assert exact node count and length.
- Named regressions: STOP has no movement tail in either opcode; missing moving tails and appended STOP bytes fail; negative transport seat remains signed; ENTER_CYCLE adds no animation tail; ANIMATION adds exactly five bytes; either/both smooth bits select full vectors; packed offsets sign-extend and retain fractional quarter-unit values. Use the literal fixtures in KNOWN-ORACLE-BUGS.md as a minimum, not the complete branch matrix.
- Test animation/parabolic bits independently and together, both smooth selectors independently and together, high/unrelated flag bits, every strict prefix, count feasibility and arithmetic-overflow errors before allocation. Native evidence covers count-one packed/full branches, both CatmullRom cyclic fake-point wire orders, and smooth count zero followed by one full vector (`MM-CATMULL-ZERO-NATIVE-READ`). AC's validated sender excludes zero. A helper round trip is insufficient.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Movement/Spline/MovementPacketBuilder.cpp:43–167`: common, STOP, linear, full-vector and cyclic writers; `WriteCreate` is a separate layout.
- `src/server/game/Movement/Spline/MoveSplineInit.cpp:114–170`: mover/transport GUIDs and signed transport seat for moving and STOP packets.
- `src/server/game/Movement/Spline/MoveSplineFlag.h:35–92`: selector bits and animation ID width.
- `src/server/shared/Packets/ByteBuffer.h:494–501`: signed quarter-unit XYZ packing.
- `wow_world_messages/src/world/wrath/monster_move_data.rs`: corrected conditional record, size and read/write helpers.
- `wow_world_messages/src/util/functions/wrath.rs` and `wrath/tests.rs`: corrected path codec and nine named helper/tail regressions.
- `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm`: eight build-3.3.5 fixture cases.
- `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move_transport.wowm`: one build-3.3.5 signed-seat/STOP fixture case. Pinned wow_messages has no `SMSG_SPLINE_SET_PITCH_RATE` declaration or matching Rust codec; this is an oracle coverage gap, not layout evidence.
- AzerothCore `src/server/game/Entities/Unit/Unit.h:661` and `Unit.cpp:11317–11356`: NPC pitch-rate opcode mapping and packed-GUID + f32 writer.
- Original client `CGUnit_C__Initialize` at `0x00742220` registers `0x045E` at `0x007428DE` to reader `0x00741BC0`, which consumes packed GUID with helper `0x76DC20`, then f32 with `0x47B440`. Native client SHA-256 is `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- Original client binary `/tmp/wrath-protocol-research/native-fetch/archive-wow-0.exe`, SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`, Binana `3.3.5a-windows-386`, `unit/func.sym::CGUnit_C__OnMonsterMove` at `0x0073C8E0–0x0073D2A0`. It reads ANIMATION (`0x00200000`) as u8 + u32 before duration, PARABOLIC (`0x800`) as f32 + u32 after duration, then u32 path count. `flags & 0x42000` selects full vectors; otherwise helper `0x401190` reads the packed destination as three floats even for count zero. Both full and packed paths have explicit count-at-most-one handling. CYCLIC (`0x80000`) processing follows wire-node reads and copies internal points without further wire reads. ENTER_CYCLE (`0x00100000`) is not the ANIMATION or CYCLIC selector. Native smooth mode reads one initial vector before its count-at-most-one path. AC `MoveSplineInit::Launch` calls `MoveSplineInitArgs::Validate`, requiring path size >1; `SplineBase::InitCatmullRom` storage/count arithmetic makes normal emitted smooth counts positive (noncyclic `path_size-1`, cyclic `path_size`). No AC normal sender produces count zero; the native receive shape is recorded as `MM-CATMULL-ZERO-NATIVE-READ`, without claiming an original server writer.

Blocking native-layout rows (0): none remain from this opcode-catalog research. Other per-message source reviews, exact-byte tests and shared acceptance gates still apply.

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

### `SMSG_MONSTER_MOVE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm:51–70`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_monster_move.rs`.

Attached source fixture cases: 8; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
unknown: u8
spline_point: Vector3d
spline_id: u32
move_type: MonsterMoveType<u8; numeric catalog>
if selector(move_type; FACING_TARGET):
    target: Guid<u64>
else if selector(move_type; FACING_ANGLE):
    angle: f32 bits
else if selector(move_type; FACING_SPOT):
    position: Vector3d
if move_type != STOP:
    movement: MonsterMoveData
```

### `SMSG_MONSTER_MOVE_TRANSPORT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move_transport.wowm:21–42`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_monster_move_transport.rs`.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
transport: PackedGuid
transport_seat: i8
unknown: u8
spline_point: Vector3d
spline_id: u32
move_type: MonsterMoveType<u8; numeric catalog>
if selector(move_type; FACING_TARGET):
    target: Guid<u64>
else if selector(move_type; FACING_ANGLE):
    angle: f32 bits
else if selector(move_type; FACING_SPOT):
    position: Vector3d
if move_type != STOP:
    movement: MonsterMoveData
```

### `CMSG_MOVE_SPLINE_DONE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/movement/cmsg/cmsg_move_spline_done.wowm:9–14`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_move_spline_done.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
info: MovementInfo
movement_counter: u32
```

### `SMSG_SPLINE_SET_RUN_SPEED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_run_speed.wowm:5–10`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
speed: f32 bits
```

### `SMSG_SPLINE_SET_RUN_BACK_SPEED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_set_run_back_speed.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
speed: f32 bits
```

### `SMSG_SPLINE_SET_SWIM_SPEED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_set_swim_speed.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
speed: f32 bits
```

### `SMSG_SPLINE_SET_WALK_SPEED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_set_walk_speed.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
speed: f32 bits
```

### `SMSG_SPLINE_SET_SWIM_BACK_SPEED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_set_swim_back_speed.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
speed: f32 bits
```

### `SMSG_SPLINE_SET_TURN_RATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_set_turn_rate.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
speed: f32 bits
```

### `SMSG_SPLINE_MOVE_UNROOT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_unroot.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_SPLINE_MOVE_FEATHER_FALL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_feather_fall.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_SPLINE_MOVE_NORMAL_FALL` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_normal_fall.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_SPLINE_MOVE_SET_HOVER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_set_hover.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_SPLINE_MOVE_UNSET_HOVER` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_unset_hover.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_SPLINE_MOVE_WATER_WALK` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_water_walk.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_SPLINE_MOVE_LAND_WALK` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_land_walk.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_SPLINE_MOVE_START_SWIM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_start_swim.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_SPLINE_MOVE_STOP_SWIM` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_stop_swim.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_SPLINE_MOVE_SET_RUN_MODE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_set_run_mode.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_SPLINE_MOVE_SET_WALK_MODE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_set_walk_mode.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_SPLINE_MOVE_ROOT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_root.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_SPLINE_SET_FLIGHT_SPEED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_set_flight_speed.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
speed: f32 bits
```

### `SMSG_SPLINE_SET_FLIGHT_BACK_SPEED` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_set_flight_back_speed.wowm:1–6`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
speed: f32 bits
```

### `SMSG_FLIGHT_SPLINE_SYNC` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_flight_spline_sync.wowm:8–13`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_flight_spline_sync.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
elapsed_value: f32 bits
guid: PackedGuid
```

### `SMSG_SPLINE_MOVE_SET_FLYING` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_set_flying.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_spline_move_set_flying.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_SPLINE_MOVE_UNSET_FLYING` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_unset_flying.wowm:7–11`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_spline_move_unset_flying.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
```

### `SMSG_SPLINE_MOVE_GRAVITY_DISABLE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_gravity_disable.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_spline_move_gravity_disable.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unit: PackedGuid
```

### `SMSG_SPLINE_MOVE_GRAVITY_ENABLE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/movement/smsg/smsg_spline_move_gravity_enable.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_spline_move_gravity_enable.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unit: PackedGuid
```
