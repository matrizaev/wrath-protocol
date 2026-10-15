# SPEC-021: monster-movement regressions

Target: build 12340, S→C, world payloads only. Literal bytes are synthetic,
not captures. No local codec tests exist; this is not a complete SPEC-021
handoff.

| ID | File | Opcode | Bytes | Expected fields / evidence status |
| --- | --- | --- | ---: | --- |
| MM-STOP | [stop.hex](stop.hex) | 00DD | 19 | mover 0, unknown 5A, start (1,2,3), spline ID 11223344, STOP; no tail |
| MM-TRANSPORT-STOP | [transport-stop.hex](transport-stop.hex) | 02AE | 21 | mover/transport 0, seat -2, unknown 5A; remaining fields match MM-STOP |
| MM-LINEAR-SIGNED | [linear-signed.hex](linear-signed.hex) | 00DD | 47 | start (10,11,12), NORMAL, flags 0, duration 01020304, count 2, destination (14,15,16), offset (-0.25,1.5,-128) |
| MM-FULL | [full.hex](full.hex) | 00DD | 55 | same common fields, FLYING 00002000, duration 01020304, count 2, nodes (1.25,-2.5,3.75), (-4,5.5,-6.25) |
| MM-ENTER-CYCLE | [enter-cycle.hex](enter-cycle.hex) | 00DD | 43 | ENTER_CYCLE 00100000, count 1, one packed destination; native reader confirms no animation tail |
| MM-ANIMATION | [animation.hex](animation.hex) | 00DD | 48 | ANIMATION 00200000, ID 6B, start time 11223344, duration 01020304, count 1, one packed destination |
| MM-LINEAR-ZERO | [linear-zero-count.hex](linear-zero-count.hex) | 00DD | 43 | packed count 0 followed by destination (4,5,6); native reader and AC writer both include destination |
| MM-CATMULLROM-CYCLIC-GROUND | [catmull-cyclic-ground.hex](catmull-cyclic-ground.hex) | 00DD | 67 | CATMULLROM|CYCLIC, count 3: two full nodes plus trailing zero fake point |
| MM-CATMULLROM-CYCLIC-FLYING | [catmull-cyclic-flying.hex](catmull-cyclic-flying.hex) | 00DD | 67 | CATMULLROM|FLYING|CYCLIC, count 3: start fake point then two full nodes |
| MM-CATMULL-ZERO-NATIVE-READ | [catmull-zero-count-one-vector.hex](catmull-zero-count-one-vector.hex) | 00DD | 43 | CATMULLROM, count 0 followed by one full vector (4,5,6); native reader consumes initial vector before count≤1 path |
| MM-PITCH-RATE | [pitch-rate.hex](pitch-rate.hex) | 045E | 7 | packed GUID mask 05 → GUID 00330011; f32 rate 1.5; native and AC body readers/writers agree |
| MM-CATMULL-ZERO-AC-HELPER-CANDIDATE | [unresolved/catmull-zero-count-no-nodes.hex](unresolved/catmull-zero-count-no-nodes.hex) | 00DD | 31 | Low-level AC smooth writer formula would emit count 0/no nodes, but validated `MoveSplineInit::Launch` cannot produce this count; not a normal AC packet or accepted fixture |

Common spline ID is `0x11223344`. MM-LINEAR-SIGNED packed offset word is
`0x800037FF`: signed 11/11/10-bit components (-1, 6, -512), scaled by 0.25.
The midpoint is (12,13,14), so absolute observation is (12.25,11.5,142); wire
value is the offset, not that absolute position. Timing words remain raw
integers. MM-FULL flags may independently replace `00 20 00 00` with
`00 00 04 00` (CATMULLROM) or `00 20 04 00` (both); node tail remains full
vectors. Cyclic fixture point order follows AzerothCore's ground/flying writer
branches.

## Native reader evidence and limits

Original client binary `/tmp/wrath-protocol-research/native-fetch/archive-wow-0.exe`,
SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`,
Binana profile `3.3.5a-windows-386`, identifies
`unit/func.sym::CGUnit_C__OnMonsterMove` at `0x0073C8E0–0x0073D2A0`.
Disassembly observations:

- Reads spline flags as u32; ANIMATION `0x00200000` reads u8 ID then u32 start
  time before duration. PARABOLIC `0x00000800` reads f32 acceleration then u32
  effect time after duration. It then reads u32 path count.
- `flags & 0x42000` selects full-vector mode. Otherwise helper `0x401190`
  reads three f32 values for destination unconditionally after count, including
  count zero. Count 0/1 reaches a dedicated `count <= 1` path branch.
- The full-vector/smooth branch also reads one initial vector before the
  `count <= 1` branch. Native reader therefore consumes count zero followed by
  one full vector; see `MM-CATMULL-ZERO-NATIVE-READ`. AC's normal `Launch` path
  requires `args.path.size() > 1`; noncyclic CatmullRom uses emitted count
  `path.size() - 1`, cyclic uses `path.size()`. Thus AC does not emit smooth
  count zero through this validated writer path. The zero-count/no-node file is
  an unreachable helper-form candidate, not a native-valid packet.
- CYCLIC `0x00080000` processing occurs after serialized nodes are read and
  copies internal points without further input reads. AC writes the additional
  fake point inside the count: last zero point for ground, first `getPoint(1)`
  point for flying. ENTER_CYCLE `0x00100000` is neither the animation nor
  cyclic selector.
- `CGUnit_C__Initialize` at `0x00742220` registers `0x045E` at `0x007428DE`
  to callback `0x00741BC0`. That handler calls packed-GUID reader `0x76DC20`
  then f32 reader `0x47B440`, and forwards opcode/rate to the spline-speed event
  handler. It therefore establishes S→C body shape packed GUID + f32. Packed
  GUID reader uses one mask octet, then one octet for each set bit in order.

This evidence fixes wire boundaries for the reviewed zero-linear, one-node,
CatmullRom-cyclic, CatmullRom count-zero reader shape and pitch-rate cases. It
does not establish a server-side native writer for smooth count zero, application
path behavior, strict trailing-byte policy or spline speed limits.

Reviewed rows require independent public read/write/length assertions, exact
STOP termination, strict-prefix failures and trailing rejection. The helper-only smooth-zero/no-node candidate records an unreachable AC writer
formula, not native packet output. Additional facing, parabolic, flag combinations,
malformed counts, packed maxima and transport branches remain required.

## Two-source provenance

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm:31–70`,
  `smsg_monster_move_transport.wowm:21–42`; Wrath codecs `monster_move_data.rs`,
  `smsg_monster_move.rs`, `smsg_monster_move_transport.rs`; path helper/tests in
  `wow_world_messages/src/util/functions/wrath.rs` and `wrath/tests.rs`. Its
  generic linear count-zero helper writes/reads count only, which disagrees with
  this native reader and AzerothCore linear writer. No Wrath test fixture covers
  CatmullRom count zero. Pinned source has no `SMSG_SPLINE_SET_PITCH_RATE`
  declaration or matching Rust codec; absence is recorded as an oracle gap, not
  layout evidence.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Movement/Spline/MovementPacketBuilder.cpp`,
  `PacketBuilder::{WriteCommonMonsterMovePart,WriteStopMovement,WriteLinearPath,
  WriteCatmullRomPath,WriteCatmullRomCyclicPath,WriteMonsterMove}`;
  `MoveSplineInit.cpp::MoveSplineInit::Launch`,
  `MoveSpline.cpp::MoveSplineInitArgs::Validate`,
  `MoveSpline.cpp::MoveSpline::init_spline`, `Spline.cpp::SplineBase::InitCatmullRom`,
  `MoveSplineFlag.h`; `src/server/shared/Packets/ByteBuffer.h:494–501` packing.
  `WriteLinearPath` always writes destination after count, even when count is
  zero. Smooth writer emits exactly count full vectors; cyclic writer increments
  count for its fake point and orders it by flying/ground mode. Validated AC
  Launch requires path size > 1; noncyclic CatmullRom storage has
  `path_size + 2` points and emits `path_size - 1`, while cyclic storage has
  `path_size + 3` and emits `path_size`. Normal AC output therefore never has
  smooth count zero. `src/server/game/Entities/Unit/Unit.h:661`
maps the NPC speed opcode to `SMSG_SPLINE_SET_PITCH_RATE`; `Unit.cpp:11317–11356`
writes `GetPackGUID()` then `float(GetSpeed(mtype))` and broadcasts to clients.
This agrees with the native receive handler.
- Native client evidence above establishes receive-side reads and cyclic
  post-processing. It outranks the generated count-zero helper. Count-zero
  smooth receive shape is count plus one full vector; no native server-side
  writer is evidenced. The no-node low-level helper candidate is not emitted by
  normal AC Launch and is not a complete body for this native reader.

[Owning plan](../../../.codex/spec-021-implementation-plan.md).
