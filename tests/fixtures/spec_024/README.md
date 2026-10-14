# SPEC-024: explicit vehicle seat switch

Status: **reviewed contract for opcode 0479 only; local tests not implemented**.
Build 12340, C→S, `CMSG_REQUEST_VEHICLE_SWITCH_SEAT`, body only.
Contract: packed GUID followed by one signed seat octet. No movement record,
fixed eight-byte GUID, count, or seat-occupancy validation. For mask M,
length is `2 + popcount(M)`; canonical output omits present-zero GUID octets.

| ID | File | Bytes | Expected fields / output |
| --- | --- | --- | --- |
| VEHICLE-SWITCH-HIGH | [switch-high.hex](switch-high.hex) | 4 | GUID 0100000000000002, seat -2; identical canonical output |
| VEHICLE-SWITCH-ZERO | [switch-zero.hex](switch-zero.hex) | 2 | GUID 0, seat -1; identical output |
| VEHICLE-SWITCH-FULL | [switch-full.hex](switch-full.hex) | 10 | GUID 0807060504030201, seat -2; identical output |
| VEHICLE-SWITCH-NONCANONICAL | [switch-noncanonical.hex](switch-noncanonical.hex) | 3 | GUID 0, seat -2; output is VEHICLE-SWITCH-CANONICAL, not input |
| VEHICLE-SWITCH-CANONICAL | [switch-canonical.hex](switch-canonical.hex) | 2 | GUID 0, seat -2; canonical output for preceding row |

Bytes constructed by hand from presence bits and LE octet significance.
For canonical rows, require independent public read/write/length checks, every
strict prefix and trailing rejection. Noncanonical decode must consume all
three input bytes; re-encoding/encoded length are two bytes. Seat `FE` is -2,
not an out-of-range gameplay error. Named regression must catch reference's
fixed nine-byte body assumption. Other vehicle messages and three catalog-only
slots remain unreviewed; this does not close the full spec.

## Source comparison

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/vehicle/cmsg_request_vehicle_switch_seat.wowm`;
  `wow_world_messages/src/world/wrath/cmsg_request_vehicle_switch_seat.rs`,
  `read_inner`, `write_into_vec`, `size_without_header`: incorrect full GUID,
  u8 seat, and constant size 9. No attached tests in that codec.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Handlers/VehicleHandler.cpp:61–139`,
  `WorldSession::HandleChangeSeatsOnControlledVehicle`, explicit
  `case CMSG_REQUEST_VEHICLE_SWITCH_SEAT`: `ReadAsPacked`, then `int8 seatId`.
  Shared handler's OTHER opcode branches are different layouts; do not reuse
  their MovementInfo prefix here. Ownership/seat availability checks are policy.
- Supplemental WowPacketParser
  `bdb1f22f134a7b324b689aa0462677d7b5125dea`:
  `WowPacketParser/Enums/Version/V3_3_5a_12340/Opcodes.cs`, 0479 mapping;
  `Parsing/Parsers/MiscellaneousHandler.cs:182–187`,
  `HandleRequestVehicleSwitchSeat` independently reads packed GUID and seat byte.
  Parser corroboration is not a supplied native capture.
- Packed GUID canonicalization follows [SPEC-009 plan](../../../.codex/spec-009-implementation-plan.md),
  not a lossless promise for presence masks.

[Owning plan](../../../.codex/spec-024-implementation-plan.md).
