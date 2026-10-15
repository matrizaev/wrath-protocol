# SPEC-018: shared movement information jump evidence

Target: build 12340, shared MovementInfo record only: no opcode, mover GUID,
world header or update-block speed tail. Both 46-byte files are synthetic
encodings, not captures. Their intended sine/cosine names remain unresolved;
the alternate candidate is not malformed input.

| ID | File | Bytes | Intended interpretation |
| --- | --- | ---: | --- |
| MI-JUMP-AC-WPP | [unresolved/jump-ac-wpp-order.hex](unresolved/jump-ac-wpp-order.hex) | 46 | z speed 5, sine .25, cosine .75, XY speed 6, AC/WPP named order candidate |
| MI-JUMP-GTKER | [unresolved/jump-gtker-order.hex](unresolved/jump-gtker-order.hex) | 46 | same names, but gtker puts cosine before sine |

Common prefix: movement flags `00001000` (FALLING), extra flags `0`, timestamp
`11223344`, XYZO `(1,2,3,4)`, fall-time raw word `01020304`. No transport,
pitch or spline-elevation bytes. Base length is 30; jump tail is 16 bytes.
Candidate AC/WPP order has z/sine/cosine/XY at offsets 30/34/38/42. The
reference-order candidate swaps only the middle words. Under AC/WPP naming,
reading the second file in first-candidate order swaps the two values; neither
sequence is intrinsically invalid.

## Native client evidence

Original client SHA-256:
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
Binana profile `3.3.5a-windows-386`.

- `CGUnit_C__OnMoveEvent` at `0x00740D30–0x007410A9` calls common reader
  `0x004F4D40` at `0x00740D4B` with the `CDataStore` and local movement record.
- At `0x004F4D40`, `CDataStore__Get(uint32_t*)` (`0x0047B3C0`) reads fall time
  into record offset `0x3C` at `0x004F4E6E–0x004F4E78`. Falling flag `0x1000`
  selects four `CDataStore__Get(float*)` (`0x0047B440`) reads at
  `0x004F4E82–0x004F4EAC`, into offsets `0x40`, `0x44`, `0x48`, `0x4C` in that
  order. Thus native reader establishes a 32-bit integer/raw fall-time word and
  four ordered f32 jump slots; it does not treat fall time as f32.
- `CMovement_C__UpdateStatusInternal` (`0x006EB730`) passes the parsed falling
  record to `CMovementShared__UpdateFallState` (`0x00988990`). The latter copies
  record word `+0x3C` to internal `CMovementData.FallTime` (`+0x80`); Binana
  `include/object/CMovementData.h` declares `FallTime` as `int32_t`. This
  confirms integer storage, not the wire word's signed interpretation.
- Native parser does not label jump slots `+0x44` and `+0x48` as sine/cosine.
  It establishes their physical order only. AC and WowPacketParser name this
  order sine then cosine; wow_messages names/writes cosine then sine. Native
  evidence currently cannot decide those semantic labels. Keep both candidate
  fixtures unresolved; do not choose by oracle majority or infer labels from
  an otherwise plausible record.
- The inspected reader establishes field reads/conditional branches, not
  complete-message trailing-byte handling.

## Two-source comparison

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/movement/common_movement_3_3_5.wowm`,
  `wow_world_messages/src/world/wrath/movement_info.rs` (`read:138–260`,
  `write_into_vec:51–135`, `size:264–270` and presence helpers), and
  `wow_world_messages/src/manual/wrath/movement_info.rs`. Flags are physically
  u32 then u16. Its cosine/sine field order conflicts with AC; zero/default
  fixtures cannot distinguish values.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Server/WorldSession.cpp`,
  `ReadMovementInfo:1078–1114`, `WriteMovementInfo:1192–1230`;
  `src/server/game/Entities/Unit/Unit.cpp`,
  `BuildMovementPacket:15879–15931`; and
  `src/server/game/Entities/Object/Object.h:288–339`. AC names the fall-time
  field uint32 and jump fields z/sine/cosine/XY. Writer prepends packed mover
  GUID; that GUID is outside this shared record. Anti-cheat flag removal is not
  codec policy.
- Supplemental WowPacketParser
  `bdb1f22f134a7b324b689aa0462677d7b5125dea`,
  `WowPacketParser/Parsing/Parsers/MovementHandler.cs:45–127`, reads integer
  fall time and z/sine/cosine/XY for Wrath. It corroborates AC naming, but is
  not original client evidence.

Remaining closure: native evidence or equivalent independent proof that names
native slots `+0x44/+0x48`; full branch/mask/transport/helper review; and exact
trailing-boundary policy. Dependent movement features remain blocked.

[Owning spec](../../../specs/SPEC-018-movement-info.md) ·
[Owning plan](../../../.codex/spec-018-implementation-plan.md).
