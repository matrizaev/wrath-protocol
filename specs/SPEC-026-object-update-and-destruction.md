# SPEC-026: Object updates and destruction

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-025](implemented/SPEC-025-update-field-catalog-and-masks.md). Numeric implementation order still applies.

## Goal

Cover every Wrath object update record, movement block, values block, range list and destruction message.

## Scope

Own the following 2 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x00A9` | `SMSG_UPDATE_OBJECT` | S→C | gt-layout |
| `0x00AA` | `SMSG_DESTROY_OBJECT` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- SMSG_UPDATE_OBJECT uses u32 update-record count and a sequence of selector-driven records. VALUES, MOVEMENT, CREATE_OBJECT, CREATE_OBJECT2, OUT_OF_RANGE_OBJECTS and NEAR_OBJECTS have different GUID/movement/mask/list tails.
- VALUES is type0 + packed GUID + raw sparse UpdateFields. Field2 OBJECT_FIELD_TYPE is not mandatory; whole-object reconstruction/cache is not codec ownership. Partial multiword fields remain valid raw masks, with typed getter errors rather than panic. See [VALUES regression dossier](../tests/fixtures/spec_026/README.md) and [ORACLE-025](KNOWN-ORACLE-BUGS.md#oracle-025-values-type-requirement-partial-guid-panic-and-record-ranges).
- Movement blocks use u16 update flags and exact conditional living/position/transport/low-GUID/high-GUID/target/vehicle/rotation sections. Living blocks include all nine Wrath speed/rate fields and optional spline state.
- Do not import an older-build transport boolean before the record sequence. Use reviewed SPEC-018 movement and SPEC-025 mask contracts without leaking shared cursors across records. Share reviewed primitive helpers with SPEC-021, never its MonsterMoveData body: create-object spline state has its own flags/facing, elapsed/duration/ID, duration modifiers, acceleration, effect-start time, full node array, mode and final destination layout.
- The fork declares create-object `effect_start_time` as `f32`, but AzerothCore `PacketBuilder::WriteCreate` appends the integer time word. Retain the 32-bit integer word (`i32` storage in AzerothCore; raw `u32` bits are also lossless) and freeze a nontrivial integer-word regression in a complete living+spline object update; do not numerically convert it to a float. See ORACLE-026-EFFECT-TIME in [KNOWN-ORACLE-BUGS.md](KNOWN-ORACLE-BUGS.md). Remaining movement/spline candidates still need per-field review.
- SMSG_DESTROY_OBJECT carries full u64 GUID and the Wrath death-notification byte. SPEC-013 owns compressed envelopes but requires this complete decompressed body codec.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independently construct every update selector and every object kind; mix several record kinds in one fixture to catch record-boundary drift.
- Use high GUID/rotation bits, nine distinct speeds, sparse masks, living plus spline, nonliving transport position, vehicle and target tails.
- Reject unknown unsizeable selectors, conflicting count/available data, truncated conditional blocks and extra records after declared count.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Entities/Object/Object.cpp`
- `src/server/game/Entities/Object/Updates/UpdateData.cpp`
- `wow_message_parser/wowm/world/gameobject/smsg_update_object_3_3_5.wowm`
- `src/server/game/Movement/Spline/MovementPacketBuilder.cpp`: `PacketBuilder::WriteCreate`, distinct from `WriteMonsterMove` and `WriteStopMovement`.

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

### `SMSG_UPDATE_OBJECT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gameobject/smsg_update_object_3_3_5.wowm:195–200`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_update_object.rs`.

Attached source fixture cases: 2; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_objects: u32; count/length for objects
objects: Object[amount_of_objects]
```

### `SMSG_DESTROY_OBJECT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/gameobject/smsg_destroy_object.wowm:23–28`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_destroy_object.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
target_died: Bool<u8>
```
