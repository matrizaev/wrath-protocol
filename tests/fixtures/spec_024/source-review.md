# SPEC-024 pinned-source comparison

Target: build 12340. Supplemental TrinityCore revision
`92127cd6252edb96fbfa36540db0eba17d0031fa` was also reviewed per row. Primary
operational oracle: AzerothCore revision
`015976f5298ad374c4e6f8a8d22665946cb4ec32`; secondary declaration/codec oracle:
`wow_messages` revision `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Matching source observations are compared with, not substituted for, the reviewed
native endpoints in [native-review.md](native-review.md). Unless otherwise
noted, wow_messages declaration paths use
`wow_message_parser/wowm/world/vehicle/<name>.wowm` and Rust paths use
`wow_world_messages/src/world/wrath/<name>.rs`. Catalog registration,
application eligibility, authorization, and server-side warnings are not wire
validation rules.

| Opcode / direction | wow_messages declaration and Rust path | AzerothCore build-12340 reader / writer | Contract decision |
| --- | --- | --- | --- |
| `023F` S→C | No `.wowm` declaration or Wrath Rust codec at pinned revision. | `src/server/game/Server/Protocol/Opcodes.h:605`, `src/server/game/Server/Protocol/Opcodes.cpp:706`: catalog slot only, `STATUS_NEVER`, server handler entry. No packet reader/writer. | No source layout to agree on. Native endpoint review finds no matching producer/reader; retain reviewed catalog-only disposition, no guessed body. |
| `0240` C→S | No `.wowm` declaration or Wrath Rust codec at pinned revision. | `src/server/game/Server/Protocol/Opcodes.h:606`, `src/server/game/Server/Protocol/Opcodes.cpp:707`: catalog slot, `STATUS_NEVER/Handle_NULL`; no packet body use. | No source layout to agree on. Native endpoint review finds no matching sender/handler; retain reviewed catalog-only disposition, no guessed body. |
| `046D` C→S | `wow_message_parser/wowm/world/vehicle/cmsg_dismiss_controlled_vehicle.wowm:1–3` declares empty body; `wow_world_messages/src/world/wrath/cmsg_dismiss_controlled_vehicle.rs::{read_inner,write_into_vec,size_without_header}` likewise consume/emit/size zero. | `src/server/game/Handlers/VehicleHandler.cpp::WorldSession::HandleDismissControlledVehicle:26–59`: reads packed mover GUID with `ReadAsPacked`, then `ReadMovementInfo`; `WorldSession::ReadMovementInfo` is `src/server/game/Server/WorldSession.cpp:1078`. Opcode registration: `src/server/game/Server/Protocol/Opcodes.cpp:1264`. | Source conflict resolved by native client movement sender, corroborated by matching exercised AzerothCore path: packed GUID + MovementInfo, 31–97 body bytes. wow_messages empty-body candidate is defective for target. Movement field conditions reuse SPEC-018 contract; raw flags/bits preserved. See `ORACLE-024-DISMISS-MOVEMENT`. |
| `0476` C→S | `cmsg_request_vehicle_exit.wowm:1–3`; Rust `cmsg_request_vehicle_exit.rs::{read_inner,write_into_vec,size_without_header}` are empty. | `VehicleHandler.cpp::WorldSession::HandleRequestVehicleExit:229–245` takes ignored `recvData`; no body read. Registration `src/server/game/Server/Protocol/Opcodes.cpp:1273`. | Empty body. Native client writes opcode then sends without field writes. Do not copy vehicle gameplay checks into codec. |
| `0477` C→S | `cmsg_request_vehicle_prev_seat.wowm:1–3`; Rust `cmsg_request_vehicle_prev_seat.rs::{read_inner,write_into_vec,size_without_header}` are empty. | `VehicleHandler.cpp::WorldSession::HandleChangeSeatsOnControlledVehicle:61–139`, switch case `CMSG_REQUEST_VEHICLE_PREV_SEAT` changes seat without reading packet data. Registration `src/server/game/Server/Protocol/Opcodes.cpp:1274`. | Empty body, separately identified opcode. Native sender writes only opcode. |
| `0478` C→S | `cmsg_request_vehicle_next_seat.wowm:1–3`; Rust `cmsg_request_vehicle_next_seat.rs::{read_inner,write_into_vec,size_without_header}` are empty. | Same handler, case `CMSG_REQUEST_VEHICLE_NEXT_SEAT`, no body read; registration `src/server/game/Server/Protocol/Opcodes.cpp:1275`. | Empty body, separately identified opcode. Native sender writes only opcode. |
| `0479` C→S | `cmsg_request_vehicle_switch_seat.wowm:1–6`; Rust `cmsg_request_vehicle_switch_seat.rs::{read_inner,write_into_vec,size_without_header}` uses full GUID + unsigned seat and constant length nine. | `VehicleHandler.cpp::WorldSession::HandleChangeSeatsOnControlledVehicle:61–139`, explicit switch case `CMSG_REQUEST_VEHICLE_SWITCH_SEAT`: `ReadAsPacked`, then `int8 seatId`; registration `src/server/game/Server/Protocol/Opcodes.cpp:1276`. `ObjectGuid.cpp::operator>>(ByteBuffer&, PackedGuidReader const&)` decodes packed GUID. | Confirmed source conflict. Follow AC and native: packed GUID then signed seat octet, exact signed bits, canonical packed output. Five independent fixtures, including selected-zero normalization. Existing ORACLE-024-PACKED-SEAT. |
| `049B` C→S | `cmsg_change_seats_on_controlled_vehicle.wowm:1–8`; Rust `cmsg_change_seats_on_controlled_vehicle.rs::{read_inner,write_into_vec,size_without_header}` orders packed vehicle GUID, `MovementInfo`, packed accessory GUID, seat u8. | `VehicleHandler.cpp::WorldSession::HandleChangeSeatsOnControlledVehicle:61–139`, opcode case `CMSG_CHANGE_SEATS_ON_CONTROLLED_VEHICLE`: `ReadAsPacked`, `ReadMovementInfo`, `ReadAsPacked` accessory, then `int8`; registration `src/server/game/Server/Protocol/Opcodes.cpp:1310`. | Field order and movement conditions agree. Interpret final octet as signed i8 per primary oracle; preserve raw bits. No seat/use policy. |
| `049D` S→C | `smsg_on_cancel_expected_ride_vehicle_aura.wowm:1–3`; Rust `smsg_on_cancel_expected_ride_vehicle_aura.rs::{read_inner,write_into_vec,size_without_header}` are empty. | `Entities/Unit/Unit.cpp::Unit::Mount` initializes `SMSG_ON_CANCEL_EXPECTED_RIDE_VEHICLE_AURA` with size zero at line 10535; `Spells/Auras/SpellAuraEffects.cpp::AuraEffect::HandleAuraSetVehicle` does so at line 5924; another zero-size writer is `Unit.cpp:15665`. Registration `src/server/game/Server/Protocol/Opcodes.cpp:1312`. | Empty body; source and native registered no-read handler agree. |
| `04A5` C→S | No `.wowm` declaration or Wrath Rust codec at pinned revision. | `src/server/game/Server/Protocol/Opcodes.h:1219`, `src/server/game/Server/Protocol/Opcodes.cpp:1320`: catalog entry only, `STATUS_NEVER/Handle_NULL`; no body reader. | No source layout to agree on. Native exhaustive literal/endpoint search found no producer or receiver. Retain reviewed catalog-only disposition. |
| `04A7` S→C | `smsg_player_vehicle_data.wowm:1–6`; Rust `smsg_player_vehicle_data.rs::{read_inner,write_into_vec,size_without_header}`: packed target GUID + u32 vehicle ID. | `Unit.cpp::Unit::Mount:10530–10536` writes `GetPackGUID()` then `uint32(VehicleId)`; `Unit.cpp:10597–10599` writes zero-ID form; `SpellAuraEffects.cpp::AuraEffect::HandleAuraSetVehicle:5917–5925` writes packed target + `uint32`. Registration `src/server/game/Server/Protocol/Opcodes.cpp:1322`. | Source order and widths agree; native registered handler reads packed GUID and u32. Preserve every ID bit. |
| `04A8` C→S | `cmsg_player_vehicle_enter.wowm:1–5`; Rust `cmsg_player_vehicle_enter.rs::{read_inner,write_into_vec,size_without_header}` uses full GUID. | `VehicleHandler.cpp::WorldSession::HandleEnterPlayerVehicle` reads `ObjectGuid` with `data >> guid`; `ObjectGuid.cpp::operator>>(ByteBuffer&, ObjectGuid&)` reads `uint64`. Registration `src/server/game/Server/Protocol/Opcodes.cpp:1323`. | Full little-endian u64 GUID, eight bytes. |
| `04A9` C→S | `cmsg_controller_eject_passenger.wowm:1–5`; Rust `cmsg_controller_eject_passenger.rs::{read_inner,write_into_vec,size_without_header}` uses full GUID. | `VehicleHandler.cpp::WorldSession::HandleEjectPassenger` reads `ObjectGuid` with `data >> guid`; `ObjectGuid.cpp::operator>>(ByteBuffer&, ObjectGuid&)` reads `uint64`. Registration `src/server/game/Server/Protocol/Opcodes.cpp:1324`. | Full little-endian u64 GUID, eight bytes. |

### Source limits and fixture IDs

For `046D` and `049B`, both independent movement-bearing paths read the shared
MovementInfo fields; exact optional branches are tested in
`S024-046D-CS-MIN`, `S024-046D-CS-FULL`, `S024-049B-CS-MIN`, and
`S024-049B-CS-FULL`. Full mask values deliberately retain unknown bits and
movement floats are represented as raw words. The native client establishes
corresponding writer branches; AzerothCore readers/writers establish operational
field order. No source supplies a native EOF policy, so project complete-body
codecs reject trailing bytes by contract.

The AzerothCore catalog does not contain message serializers for every native
client path. For `0476`–`0478`, direct native sender fields plus source empty
declarations and no-body receiver branches are mutually consistent. For
`023F`, `0240`, and `04A5`, absence in wow_messages is not promoted to a layout;
only bounded no-endpoint evidence plus AzerothCore's non-operational catalog
status supports the explicit nonblocking dispositions.

### Shared-helper and source-test audit

At wow_messages revision `c649e09477528a36472f8c05baff60c0fc7db4d6`, searched
its test files for all ten admitted message identifiers; no per-message fixture
or test was found. Generated codec paths and shared helpers were inspected
instead: `util/functions/shared.rs::{read_guid,read_packed_guid,write_packed_guid}`;
`util/functions/base.rs::read_u32_le`; and
`world/wrath/movement_info.rs::{MovementInfo::read,write_into_vec,size}` plus its
conditional movement-flag helpers. The generated 0479 codec is the known
full-GUID/u8/fixed-nine-byte defect; no generated fixture overrides it.

AzerothCore helper paths are `src/server/game/Entities/Object/ObjectGuid.cpp`'s
`operator>>(ByteBuffer&, ObjectGuid&)` (full u64) and packed-GUID overload
(calls `ByteBuffer::readPackGUID`), with implementation in
`src/server/shared/Packets/ByteBuffer.h::readPackGUID`. Both movement-bearing
handlers delegate to `WorldSession::ReadMovementInfo` in
`src/server/game/Server/WorldSession.cpp:1078`; its conditional fields are
resolved by SPEC-018's separately reviewed native/source matrix. These helpers
establish nested field order only; server movement/gameplay checks are not copied
as codec validity.

## Supplemental TrinityCore 3.3.5 source comparison

Pin: `92127cd6252edb96fbfa36540db0eba17d0031fa`. This is corroborating source,
not a substitute for build-12340 native evidence or the required AzerothCore
comparison.

| Opcode | Exact TrinityCore path/function | Comparison finding |
| --- | --- | --- |
| `023F` | `src/server/game/Server/Protocol/Opcodes.h:604`, `Opcodes.cpp:706` | Catalog entry only; no writer or receiver body. |
| `0240` | `Opcodes.h:605`, `Opcodes.cpp:707` | `STATUS_NEVER/Handle_NULL`; no reader. |
| `046D` | `src/server/game/Handlers/VehicleHandler.cpp::WorldSession::HandleDismissControlledVehicle:28–49` | Reads `mi.guid.ReadAsPacked()` then `MovementInfo`; agrees with AzerothCore/native body and contradicts wow_messages empty body. |
| `0476` | `VehicleHandler.cpp::WorldSession::HandleRequestVehicleExit:190–206` | Receives ignored packet; no body read. |
| `0477`, `0478` | `VehicleHandler.cpp::WorldSession::HandleChangeSeatsOnControlledVehicle:51–127`, previous/next branches | Performs action without packet field reads. |
| `0479` | Same function, explicit `CMSG_REQUEST_VEHICLE_SWITCH_SEAT` branch | Reads packed GUID then `int8 seatId`; corroborates AzerothCore and native, not the generated full-GUID/u8 candidate. |
| `049B` | Same function, `CMSG_CHANGE_SEATS_ON_CONTROLLED_VEHICLE` branch | Reads packed vehicle GUID, `MovementInfo`, packed accessory GUID, then `int8`; corroborates field order and signed seat. |
| `049D` | `src/server/game/Entities/Player/Player.cpp::Player::SendOnCancelExpectedVehicleRideAura:20594–20598` | Initializes zero-size body. |
| `04A5` | `src/server/game/Server/Protocol/Opcodes.h:1218`, `Opcodes.cpp:1320` | `STATUS_NEVER/Handle_NULL`; no body reader. |
| `04A7` | `src/server/game/Entities/Unit/Unit.cpp::Unit::Mount:8139–8144`; `src/server/game/Spells/Auras/SpellAuraEffects.cpp:4971–4974` | Writes packed target GUID followed by u32 vehicle ID. |
| `04A8` | `VehicleHandler.cpp::WorldSession::HandleEnterPlayerVehicle:129–149`; `src/server/game/Entities/Object/ObjectGuid.cpp::operator>>(ByteBuffer&, ObjectGuid&):142–146` | Reads full u64 GUID. |
| `04A9` | `VehicleHandler.cpp::WorldSession::HandleEjectPassenger:151–188`; same `ObjectGuid` reader | Reads full u64 GUID. |

No material layout difference between reviewed AzerothCore and TrinityCore
paths. Gameplay checks in either server remain excluded from codec validity.

[All exact independent local byte fixtures and tested boundaries](contracts.md).
