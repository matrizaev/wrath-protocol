# SPEC-024: Vehicle messages

Status: implementation/evidence complete; archived after passing local gates.

Prerequisite: [SPEC-023](SPEC-023-taxi-and-mount-messages.md).
Target: unmodified WoW 3.3.5a build 12340 only.

## Scope and dispositions

Own 13 catalog slots and every reviewed direction. Implement ten message bodies
across ten directions. Three rows have reviewed catalog-only/nonblocking
outcomes and intentionally have no payload codecs or fixtures.

| Opcode | Direction | Message | Contract |
| --- | --- | --- | --- |
| `0x023F` | S→C | `SMSG_FORCE_SET_VEHICLE_REC_ID` | Reviewed catalog-only/nonblocking; no codec. |
| `0x0240` | C→S | `CMSG_SET_VEHICLE_REC_ID_ACK` | Reviewed catalog-only/nonblocking; no codec. |
| `0x046D` | C→S | `CMSG_DISMISS_CONTROLLED_VEHICLE` | Packed mover GUID + shared `MovementInfo`. |
| `0x0476` | C→S | `CMSG_REQUEST_VEHICLE_EXIT` | Empty body. |
| `0x0477` | C→S | `CMSG_REQUEST_VEHICLE_PREV_SEAT` | Empty body. |
| `0x0478` | C→S | `CMSG_REQUEST_VEHICLE_NEXT_SEAT` | Empty body. |
| `0x0479` | C→S | `CMSG_REQUEST_VEHICLE_SWITCH_SEAT` | Packed vehicle GUID + signed seat octet. |
| `0x049B` | C→S | `CMSG_CHANGE_SEATS_ON_CONTROLLED_VEHICLE` | Packed vehicle GUID + `MovementInfo` + packed accessory GUID + signed seat octet. |
| `0x049D` | S→C | `SMSG_ON_CANCEL_EXPECTED_RIDE_VEHICLE_AURA` | Empty body. |
| `0x04A5` | C→S | `CMSG_QUERY_VEHICLE_STATUS` | Reviewed catalog-only/nonblocking; no codec. |
| `0x04A7` | S→C | `SMSG_PLAYER_VEHICLE_DATA` | Packed target GUID + little-endian u32 vehicle ID. |
| `0x04A8` | C→S | `CMSG_PLAYER_VEHICLE_ENTER` | Full little-endian u64 vehicle GUID. |
| `0x04A9` | C→S | `CMSG_CONTROLLER_EJECT_PASSENGER` | Full little-endian u64 player GUID. |

## Wire contract

`MovementInfo` is SPEC-018's validated build-12340 record, 30–88 bytes, with
separate u32/u16 raw-preserving masks and independently selected transport,
pitch, jump and spline fields. The outer packed mover/vehicle GUID is not the
optional transport GUID inside that record. Movement floats and unknown mask
bits remain raw. No gameplay movement or vehicle policy is validated.

| Opcode | Body length | Canonical representation |
| --- | --- | --- |
| `046D` | `1 + popcount(mover_mask) + MovementInfo_len`; 31–97 | Packed mover GUID + `MovementInfo`. |
| `0476`–`0478`, `049D` | 0 | Exact empty bodies. |
| `0479` | `2 + popcount(vehicle_mask)`; 2–10 | Packed vehicle GUID + `i8` seat. |
| `049B` | `3 + popcount(vehicle_mask) + MovementInfo_len + popcount(accessory_mask)`; 33–107 | Packed vehicle GUID + `MovementInfo` + packed accessory GUID + `i8` seat. |
| `04A7` | `5 + popcount(target_mask)`; 5–13 | Packed target GUID + u32. |
| `04A8`, `04A9` | 8 | Full little-endian u64 GUID. |

Every seat octet is valid syntax and preserved through signed `i8` interpretation,
including `0x80` and `0xFF`. Packed GUID readers accept selected zero octets;
writers emit canonical packed form. Full GUIDs never use packed encoding. Vehicle
IDs retain every u32 value. These codecs enforce no ownership, eligibility,
seat-availability, interaction-distance, permission or vehicle-state policy.

Complete body decoders reject truncation and trailing bytes. Nested MovementInfo
errors retain the enclosing opcode and source. Readers borrow input and publish
no partial messages. Encoders calculate checked exact lengths and reserve output
before writing; failure returns no partial buffer. Empty encoders allocate
nothing. Native EOF behavior is not claimed.

## Evidence and decisions

Pinned source revisions:

- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Supplemental TrinityCore: `92127cd6252edb96fbfa36540db0eba17d0031fa`.

Per-row declaration/Rust codec and AzerothCore reader/writer comparisons, plus
supplemental TrinityCore findings, are recorded in
[the pinned-source review](../../tests/fixtures/spec_024/source-review.md). Exact
native build-12340 endpoint and exhaustive literal findings are in
[the native review](../../tests/fixtures/spec_024/native-review.md). Native
references establish message-specific applicability and body operations; opcode
names/literal overlaps alone are not treated as layout proof.

Two reference defects are corrected:

- wow_messages' empty `046D` declaration contradicts both pinned server readers
  and the native client movement sender. Correct body is packed mover GUID plus
  `MovementInfo`; [ORACLE-024-DISMISS-MOVEMENT](../KNOWN-ORACLE-BUGS.md) records the
  independent fixtures and source/native evidence.
- wow_messages' full-GUID/u8/fixed-nine-byte `0479` codec contradicts explicit
  AzerothCore, TrinityCore and native readers/writer: body is packed GUID plus
  signed seat octet. [ORACLE-024-PACKED-SEAT](../KNOWN-ORACLE-BUGS.md) retains the
  five canonicalization/negative-seat regressions.

`023F`, `0240`, and `04A5` have no matching wow_messages body declaration;
AzerothCore catalog slots are never-handled/no-handler. The bounded native
endpoint and all numeric-literal cross-reference review found no packet producer
or receiver for these rows. They remain named in the catalog with
`ReviewedCatalogOnly`, not `Implemented`; this is a scoped nonblocking
disposition, not a universal claim about modified clients or unrelated
software. Reopen on new concrete build-12340 endpoint evidence. Their exact
independent source/native rationale is in the two review dossiers.

All message body contracts and independent fixture IDs are indexed in
[contracts.md](../../tests/fixtures/spec_024/contracts.md) and
[the fixture README](../../tests/fixtures/spec_024/README.md). Seventeen bodies are
hand-frozen expected bytes; they are not oracle-generated output, packet
captures, or native-client execution.

## Implementation and tests

Public APIs live in `world::messages::vehicle`; per-opcode types preserve
message/direction identity and use shared checked Reader/Writer, `Guid`, and
SPEC-018 `MovementInfo`. Non-empty flat message types expose `try_new` in wire
field order; empty messages expose `new()`. `VehicleSeat(i8)` preserves all octet
values. No feature-local byte engine, dependency, generator, global dispatch, or
application adapter was added.

Server-originated message `OPCODE` constants use `u16`; client-originated
message constants use `u32`, matching the framing APIs. Public tests assert all
ten message opcode constant types and values.

`tests/spec_024.rs` exercises public READ/WRITE/LENGTH paths against independent
bytes, exact canonical output, all strict prefixes, forbidden trailing bytes,
error context, post-failure reuse, every message opcode constant's type and exact
value, correct opcode direction/framing, reviewed catalog-only metadata, and
arbitrary input. Structured fixtures reach every
conditional MovementInfo branch, raw unknown flags/float words, zero and full
packed GUIDs, and full GUIDs. A table verifies all 256 signed seat octets in
both seat-bearing codecs. Round trips supplement exact fixtures. Decoder fuzz targets and a reproducible fuzz smoke command do
not yet exist; property tests are not fuzz assurance.

No gameplay/session/runtime code changed. No dependency was added. No upstream
checkout or Git metadata was modified.

## Verification

Passed locally: `cargo +nightly fmt --all --check`,
`cargo clippy --all-targets --all-features -- -D warnings`,
`cargo test --all-features`, warning-denied `cargo doc --no-deps --all-features`,
and `make check` (including 13 architecture tests and all doctests). SPEC-024's
ten public integration tests pass. Hosted CI has not run; this spec claims no
hosted result, fuzz assurance, native packet capture, native execution, or native
EOF behavior.
