# SPEC-021: monster-movement regressions

Target: build 12340, S→C, world payloads only. Literal bytes transferred from
[reviewed defect ledger](../../../specs/KNOWN-ORACLE-BUGS.md), originally
hand-constructed from field arithmetic, not captures or oracle encoding.
No local codec tests exist. This is not a complete SPEC-021 handoff.

| ID | File | Opcode | Bytes | Expected fields / status |
| --- | --- | --- | --- | --- |
| MM-STOP | [stop.hex](stop.hex) | 00DD | 19 | mover 0, unknown 5A, start (1,2,3), spline ID 11223344, STOP; no tail |
| MM-TRANSPORT-STOP | [transport-stop.hex](transport-stop.hex) | 02AE | 21 | mover/transport 0, seat -2, unknown 5A; remaining fields match MM-STOP |
| MM-LINEAR-SIGNED | [linear-signed.hex](linear-signed.hex) | 00DD | 47 | start (10,11,12), NORMAL, flags 0, duration 01020304, count 2, destination (14,15,16), offset (-0.25,1.5,-128) |
| MM-FULL | [full.hex](full.hex) | 00DD | 55 | same start/common ID, FLYING 00002000, duration 01020304, count 2, nodes (1.25,-2.5,3.75), (-4,5.5,-6.25) |
| MM-ENTER-CYCLE | [unresolved/enter-cycle.hex](unresolved/enter-cycle.hex) | 00DD | 43 | ENTER_CYCLE 00100000 does not select animation; one-node packed-path applicability remains unresolved |
| MM-ANIMATION | [unresolved/animation.hex](unresolved/animation.hex) | 00DD | 48 | ANIMATION 00200000 selects ID 6B and integer time 11223344; one-node packed-path applicability remains unresolved |

Common spline ID is 0x11223344. Packed offset word is 0x800037FF:
quantized (-1,6,-512), signed 11/11/10 bits, quarter-unit scale. Midpoint
(12,13,14) would yield absolute observation (12.25,11.5,142); stored value is the
offset, not that absolute position. All timing words retain raw integer bits.
MM-FULL flag bytes at offsets 19..23 may be replaced with `00 00 04 00`
(CATMULLROM), or `00 20 04 00` (both), without changing its node tail.

Reviewed rows require independent public read/write/length assertions, exact
STOP termination, strict-prefix failures and trailing rejection. Unresolved
rows preserve existing regression arithmetic, not permission to implement their
full path: freeze native zero/one-node/cyclic behavior first. Move/promote cases
only after that evidence closes; do not silently count them as passing native
fixtures. Additional facing, parabolic, flag combinations, malformed counts,
packed maxima and transport branches remain required.

## Two-source provenance

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm:31–70`,
  `smsg_monster_move_transport.wowm:21–42`; Wrath codecs `monster_move_data.rs`,
  `smsg_monster_move.rs`, `smsg_monster_move_transport.rs`; helpers and tests in
  `wow_world_messages/src/util/functions/wrath.rs` and `wrath/tests.rs`.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Movement/Spline/MovementPacketBuilder.cpp`,
  `PacketBuilder::{WriteCommonMonsterMovePart,WriteStopMovement,WriteLinearPath,
  WriteCatmullRomPath,WriteCatmullRomCyclicPath,WriteMonsterMove}`;
  `MoveSplineInit.cpp:114–170`, `MoveSplineFlag.h`;
  `src/server/shared/Packets/ByteBuffer.h:494–501` packing.
- Reference fix resolves selector/timing/packing defects, not native degenerate
  paths. Reference tests are secondary evidence only.

[Owning plan](../../../.codex/spec-021-implementation-plan.md).
