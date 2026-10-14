# SPEC-018: movement jump semantic-order evidence

**Unresolved full native contract.** Build 12340 target, shared MovementInfo
record only: no opcode, mover GUID, world header or update-block speed tail.
Cases are independent synthetic encodings of the same intended named values.
Neither file is a malformed-input or native-capture fixture.

| ID | File | Bytes | Intended interpretation |
| --- | --- | --- | --- |
| MI-JUMP-AC-WPP | [unresolved/jump-native-order.hex](unresolved/jump-native-order.hex) | 46 | z speed 5, sine .25, cosine .75, XY speed 6, in AC/WPP order |
| MI-JUMP-GTKER | [unresolved/jump-reference-order.hex](unresolved/jump-reference-order.hex) | 46 | same named values, but gtker writes cosine before sine |

Common prefix: movement flags 00001000 (FALLING), extra flags 0,
timestamp 11223344, XYZO (1,2,3,4), fall-time raw word 01020304. No transport,
pitch or spline-elevation bytes. Base length is 30, jump tail is 16 bytes.
For the AC/WPP file, z/sine/cosine/XY start at offsets 30/34/38/42.
Reference file swaps only the middle two float words. Reading it using native
order would instead produce sine .75 and cosine .25; it is not intrinsically
invalid bytes and must not be used as a rejection fixture.

The fall-time bytes `04 03 02 01` must stay unchanged. AC calls this uint32 time,
while gtker exposes f32. A raw-word representation avoids numerical conversion;
calling `value as f32` would change the bytes and is not a solution.

## Mandatory source comparison and supplemental finding

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/movement/common_movement_3_3_5.wowm`,
  MovementInfo; `wow_world_messages/src/world/wrath/movement_info.rs`,
  `read:138–260`, `write_into_vec:51–135`, `size:264–270`, nested size/presence
  helpers; `src/manual/wrath/movement_info.rs` propagates the same names into
  create-object movement. Wire flags physically remain u32 then u16, despite
  reference's combined u48 semantic model. Existing zero/default fixtures cannot
  distinguish sine/cosine semantics.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Server/WorldSession.cpp`,
  `ReadMovementInfo:1078–1114`, `WriteMovementInfo:1192–1230`;
  `src/server/game/Entities/Unit/Unit.cpp`, `BuildMovementPacket:15879–15931`;
  `src/server/game/Entities/Object/Object.h:288–339`, MovementInfo stores
  uint32 fallTime and zspeed/sinAngle/cosAngle/xyspeed. Read/write agree.
  WriteMovementInfo separately prepends packed mover GUID; do not put that GUID
  into the shared record. Subsequent anti-cheat flag removal is NOT codec policy.
- Supplemental WowPacketParser
  `bdb1f22f134a7b324b689aa0462677d7b5125dea`:
  `WowPacketParser/Parsing/Parsers/MovementHandler.cs:45–127`,
  `ReadMovementInfoGen`, Wrath branch reads integer fall time and
  z/sine/cosine/XY. It corroborates AC naming/order independently of gtker.
  It is not the original capture/disassembly required by the outstanding plan.

Working contract follows AC plus independent parser corroboration, not majority
vote as proof. Remaining closure: native build-12340 semantic evidence and full
branch/mask/transport/helper review. Do not promote these cases to final native
expectations before that gate; dependent feature implementation still waits.

[Owning plan](../../../.codex/spec-018-implementation-plan.md).
