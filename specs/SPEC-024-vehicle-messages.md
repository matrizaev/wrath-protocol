# SPEC-024: Vehicle messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-023](SPEC-023-taxi-and-mount-messages.md). Numeric implementation order still applies.

## Goal

Cover vehicle enter/exit/dismiss/seat-switch/control and vehicle-record messages in every evidenced direction.

## Scope

Own the following 13 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x023F` | `SMSG_FORCE_SET_VEHICLE_REC_ID` | S→C | catalog-only |
| `0x0240` | `CMSG_SET_VEHICLE_REC_ID_ACK` | C→S | catalog-only |
| `0x046D` | `CMSG_DISMISS_CONTROLLED_VEHICLE` | C→S | gt-layout |
| `0x0476` | `CMSG_REQUEST_VEHICLE_EXIT` | C→S | gt-layout |
| `0x0477` | `CMSG_REQUEST_VEHICLE_PREV_SEAT` | C→S | gt-layout |
| `0x0478` | `CMSG_REQUEST_VEHICLE_NEXT_SEAT` | C→S | gt-layout |
| `0x0479` | `CMSG_REQUEST_VEHICLE_SWITCH_SEAT` | C→S | gt-layout |
| `0x049B` | `CMSG_CHANGE_SEATS_ON_CONTROLLED_VEHICLE` | C→S | gt-layout |
| `0x049D` | `SMSG_ON_CANCEL_EXPECTED_RIDE_VEHICLE_AURA` | S→C | gt-layout |
| `0x04A5` | `CMSG_QUERY_VEHICLE_STATUS` | C→S | catalog-only |
| `0x04A7` | `SMSG_PLAYER_VEHICLE_DATA` | S→C | gt-layout |
| `0x04A8` | `CMSG_PLAYER_VEHICLE_ENTER` | C→S | gt-layout |
| `0x04A9` | `CMSG_CONTROLLER_EJECT_PASSENGER` | C→S | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Vehicle packets distinguish full versus packed GUIDs, signed/raw seat octets, record IDs, acknowledgement counters and optional movement data.
- Reviewed 0479 override: CMSG_REQUEST_VEHICLE_SWITCH_SEAT is packed GUID then signed i8 seat, length `2 + popcount(mask)`, not the candidate appendix's full GUID/fixed nine-byte body. AC's explicit switch case and independently mapped Wrath parser agree. [Saved fields, provenance and five regressions](../tests/fixtures/spec_024/README.md) cover high/zero/full GUIDs and canonicalization; remaining vehicle branches stay unreviewed.
- Seat switching through a vehicle change packet is not interchangeable with previous/next-seat opcode-only requests. Vehicle collision-height controls remain assigned to SPEC-020.
- Retain all representable record/seat values and unknown flag bits. No seat occupancy, vehicle ownership, passenger permission, or transport physics in codecs.
- Resolve catalog-only vehicle-record ACK/query forms using matching readers/writers, not by borrowing another vehicle request layout.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze fixtures for each seat-selection shape, high GUID bytes, negative/0xFF seat representation, and optional movement branches.
- Test request directions, empty-payload exact lengths, seat/GUID truncation and acknowledgement-counter order.
- Cross-check relevant vehicle data inside object updates separately from standalone vehicle messages.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/VehicleHandler.cpp`
- `src/server/game/Entities/Vehicle`

Blocking rows (3):

- `0x023F` `SMSG_FORCE_SET_VEHICLE_REC_ID` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0240` `CMSG_SET_VEHICLE_REC_ID_ACK` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04A5` `CMSG_QUERY_VEHICLE_STATUS` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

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

### `CMSG_DISMISS_CONTROLLED_VEHICLE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/vehicle/cmsg_dismiss_controlled_vehicle.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_dismiss_controlled_vehicle.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_REQUEST_VEHICLE_EXIT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/vehicle/cmsg_request_vehicle_exit.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_request_vehicle_exit.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_REQUEST_VEHICLE_PREV_SEAT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/vehicle/cmsg_request_vehicle_prev_seat.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_request_vehicle_prev_seat.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_REQUEST_VEHICLE_NEXT_SEAT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/vehicle/cmsg_request_vehicle_next_seat.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_request_vehicle_next_seat.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `CMSG_REQUEST_VEHICLE_SWITCH_SEAT` (C→S declaration)

Definition: `wow_message_parser/wowm/world/vehicle/cmsg_request_vehicle_switch_seat.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_request_vehicle_switch_seat.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
vehicle: Guid<u64>
seat: u8
```

### `CMSG_CHANGE_SEATS_ON_CONTROLLED_VEHICLE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/vehicle/cmsg_change_seats_on_controlled_vehicle.wowm:1–8`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_change_seats_on_controlled_vehicle.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
vehicle: PackedGuid
info: MovementInfo
accessory: PackedGuid
seat: u8
```

### `SMSG_ON_CANCEL_EXPECTED_RIDE_VEHICLE_AURA` (S→C declaration)

Definition: `wow_message_parser/wowm/world/vehicle/smsg_on_cancel_expected_ride_vehicle_aura.wowm:1–3`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_on_cancel_expected_ride_vehicle_aura.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_PLAYER_VEHICLE_DATA` (S→C declaration)

Definition: `wow_message_parser/wowm/world/vehicle/smsg_player_vehicle_data.wowm:1–6`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_player_vehicle_data.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
target: PackedGuid
vehicle_id: u32
```

### `CMSG_PLAYER_VEHICLE_ENTER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/vehicle/cmsg_player_vehicle_enter.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_player_vehicle_enter.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
vehicle: Guid<u64>
```

### `CMSG_CONTROLLER_EJECT_PASSENGER` (C→S declaration)

Definition: `wow_message_parser/wowm/world/vehicle/cmsg_controller_eject_passenger.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_controller_eject_passenger.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
player: Guid<u64>
```
