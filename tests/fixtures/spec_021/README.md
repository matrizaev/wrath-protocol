# SPEC-021: monster-movement regressions

Target: build 12340, S→C, world payloads only. Literal bytes are synthetic,
not captures. All29 admitted opcode rows are implemented in
`world::messages::monster_movement`, with14 public tests in `tests/spec_021.rs`
and one module doctest. [Final field/source contracts](contracts.md) and
[native endpoint/literal review](native-review.md) close per-row admission;
no catalog-only exclusions. Source gaps are recorded, not called agreement.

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

Manifest dispatch witnesses in [dispatch-bodies.tsv](dispatch-bodies.tsv) provide
synthetic canonical bodies for every admitted direction: the `0x0388` sync
uses float-first order, generic rate/state bodies witness shared payload routes,
and `0x02C9` carries a complete nested movement body plus counter. The existing
`stop.hex` and `transport-stop.hex` remain byte sources for `0x00DD` and `0x02AE`.
These compact witnesses supplement—not replace—the opcode-specific literal and
branch matrix above.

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

Public tests independently read/write all eleven reviewed MM literals, assert
lengths, exact STOP termination, every strict prefix and trailing rejection.
Cyclic writes use separately constructed point arrays. The helper-only
smooth-zero/no-node candidate remains under unresolved/ as historical
unreachable AC formula, and is explicitly rejected for missing native vector.
Facing/effect/smooth/transport combinations, malformed counts, signed packing
boundaries and maximum-plus-one are covered by literal-segment matrix below.
No source/helper round trip substitutes for independent expected bytes.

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

## Stable fixture/test matrix

Each scope opcode owns base `S021-OPCODE-{SC,CS}` as listed in
[archived spec](../../../specs/implemented/SPEC-021-monster-and-spline-movement.md).
Append READ/WRITE/LENGTH/PREFIX/TRAIL/UNKNOWN/BOUNDARY to identify assertion.
All fixtures synthetic build12340 body bytes; header tests independently use
prepared frames. Inline literals/segments in `tests/spec_021.rs` are durable
fixtures too, not source encoder output.

- `stop_ends_at_selector_transport_signed_seat_and_missing_moving_tail_regression`:
  MM-STOP/MM-TRANSPORT-STOP; all unknown selectors5..255 retain raw error octet.
- `independent_known_bug_literals_have_separate_write_expectations`:
  MM-LINEAR-SIGNED/MM-ENTER-CYCLE/MM-ANIMATION/MM-FULL.
- `both_zero_count_modes_keep_mandatory_vector_and_count_one_boundaries`:
  MM-LINEAR-ZERO/MM-CATMULL-ZERO-NATIVE-READ, transport counterparts and
  independent count-one packed/full variants for either/both smooth bits.
- `cyclic_fake_point_orders_have_independent_read_and_write_expectations`:
  both cyclic literals with independent point arrays.
- `facing_animation_parabolic_smooth_bits_and_transport_complete_branch_matrix`:
  `S021-{00DD,02AE}-SC-FACING{0,2,3,4}-SMOOTH{0,2000,40000,42000}-EFFECT{0,200000,800,200800}`.
  Four independent smooth/effect selectors × four moving facing selectors,
  both opcodes, unrelated high flags80100101, time91223344/F1223344,
  raw signaling-NaN acceleration, two unequal full nodes or destination plus
  two unequal signed packed offsets, high sparse GUIDs and transport seat80.
  Expected bytes compose frozen literal segments, not production serialization.
- `packed_offsets_sign_boundaries_quantization_and_raw_words`: signed11/11/10
  minima/maxima/max-plus-one, fractions, NaN/infinities and toward-zero behavior.
- `constructor_couplings_and_host_width_count_errors_before_allocation_regression`:
  three mismatched presence cases, count0 missing vector, counts3/40000000/FFFFFFFF
  across packed/either/both smooth modes, before any vector reserve/loop.
  Checked host-size arithmetic includes count word: unrepresentable path sizes
  require `CountOverflow`; representable sizes require `InfeasibleCount` with
  exact count/needed/remaining fields. Huge counts overflow on32-bit but remain
  representable and infeasible on64-bit; count3 remains infeasible on both.
- `every_server_notification_opcode_literal_width_direction_and_bounds`:
  every nine rate kinds and16 state kinds uses literal zero/sparse/full GUIDs,
  raw float7FA12345, exact lengths, every prefix/trailer and opcode/direction/frame.
- `root_is_packed_pitch_native_admitted_and_sync_float_precedes_guid`:
  S021-031A-SC sparse051133 vs erroneous full GUID, MM-PITCH-RATE,
  S021-0388-SC `45 23 c1 ff 85 11 33 88` (f32 first).
- `spline_done_outer_packed_guid_then_all_130_nested_shapes_then_counter_regression`:
  S021-02C9-CS-S018-MI-SHAPE-* at zero/sparse/full outer mover GUIDs,
  each existing independent SPEC-018 body + final literal44332291 counter.
  Constructor fields assembled independently; both GUID namespaces distinct.
- `nonminimal_guid_masks_canonicalize_without_dropping_meaning`: selected-zero
  packed bytes normalize while raw rates/metadata/seats survive; maximum37 STOP.
- Arbitrary-input and two structured property tests cover every decoder surface,
  raw flags/float/GUID words, offsets and transported paths. Properties supplement
  independent literals, not fuzz assurance.

Local `make check` passes nightly format, Clippy, all tests/doctests including13
architecture guards, and warning-denied rustdoc. No new dependency, lint exception
or byte primitive. Fuzz infrastructure and hosted CI unavailable; no such result
claimed. [Owning plan](../../../.codex/spec-021-implementation-plan.md).
