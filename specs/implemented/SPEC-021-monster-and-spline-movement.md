# SPEC-021: Monster and spline movement

Status: implemented. All29 owned opcode rows /29 directions admitted and encoded/
decoded; no catalog-only exclusions. Prerequisite:
[SPEC-020](SPEC-020-movement-control-and-acknowledgements.md).

## Goal and scope

Own monster/transport paths, client spline completion, and spline speed/mode/state
notifications for unmodified build12340. Both encode/decode required in each
admitted direction. Sockets, session/runtime scheduling, path execution,
authorization and application adapters remain caller-owned.

| Opcode | Message | Direction | Local representation / fixture base |
| --- | --- | --- | --- |
|00DD|SMSG_MONSTER_MOVE|S→C|SmsgMonsterMove; S021-00DD-SC / MM-*|
|02AE|SMSG_MONSTER_MOVE_TRANSPORT|S→C|SmsgMonsterMoveTransport; S021-02AE-SC / MM-TRANSPORT-STOP|
|02C9|CMSG_MOVE_SPLINE_DONE|C→S|CmsgMoveSplineDone; S021-02C9-CS|
|02FE|SMSG_SPLINE_SET_RUN_SPEED|S→C|SplineRate(Run); S021-02FE-SC|
|02FF|SMSG_SPLINE_SET_RUN_BACK_SPEED|S→C|SplineRate(RunBack); S021-02FF-SC|
|0300|SMSG_SPLINE_SET_SWIM_SPEED|S→C|SplineRate(Swim); S021-0300-SC|
|0301|SMSG_SPLINE_SET_WALK_SPEED|S→C|SplineRate(Walk); S021-0301-SC|
|0302|SMSG_SPLINE_SET_SWIM_BACK_SPEED|S→C|SplineRate(SwimBack); S021-0302-SC|
|0303|SMSG_SPLINE_SET_TURN_RATE|S→C|SplineRate(Turn); S021-0303-SC|
|0304|SMSG_SPLINE_MOVE_UNROOT|S→C|SplineState(Unroot); S021-0304-SC|
|0305|SMSG_SPLINE_MOVE_FEATHER_FALL|S→C|SplineState(FeatherFall); S021-0305-SC|
|0306|SMSG_SPLINE_MOVE_NORMAL_FALL|S→C|SplineState(NormalFall); S021-0306-SC|
|0307|SMSG_SPLINE_MOVE_SET_HOVER|S→C|SplineState(SetHover); S021-0307-SC|
|0308|SMSG_SPLINE_MOVE_UNSET_HOVER|S→C|SplineState(UnsetHover); S021-0308-SC|
|0309|SMSG_SPLINE_MOVE_WATER_WALK|S→C|SplineState(WaterWalk); S021-0309-SC|
|030A|SMSG_SPLINE_MOVE_LAND_WALK|S→C|SplineState(LandWalk); S021-030A-SC|
|030B|SMSG_SPLINE_MOVE_START_SWIM|S→C|SplineState(StartSwim); S021-030B-SC|
|030C|SMSG_SPLINE_MOVE_STOP_SWIM|S→C|SplineState(StopSwim); S021-030C-SC|
|030D|SMSG_SPLINE_MOVE_SET_RUN_MODE|S→C|SplineState(Run); S021-030D-SC|
|030E|SMSG_SPLINE_MOVE_SET_WALK_MODE|S→C|SplineState(Walk); S021-030E-SC|
|031A|SMSG_SPLINE_MOVE_ROOT|S→C|SplineState(Root); S021-031A-SC|
|0385|SMSG_SPLINE_SET_FLIGHT_SPEED|S→C|SplineRate(Flight); S021-0385-SC|
|0386|SMSG_SPLINE_SET_FLIGHT_BACK_SPEED|S→C|SplineRate(FlightBack); S021-0386-SC|
|0388|SMSG_FLIGHT_SPLINE_SYNC|S→C|SmsgFlightSplineSync; S021-0388-SC|
|0422|SMSG_SPLINE_MOVE_SET_FLYING|S→C|SplineState(SetFlying); S021-0422-SC|
|0423|SMSG_SPLINE_MOVE_UNSET_FLYING|S→C|SplineState(UnsetFlying); S021-0423-SC|
|045E|SMSG_SPLINE_SET_PITCH_RATE|S→C|SplineRate(Pitch); S021-045E-SC / MM-PITCH-RATE|
|04D3|SMSG_SPLINE_MOVE_GRAVITY_DISABLE|S→C|SplineState(GravityDisable); S021-04D3-SC|
|04D4|SMSG_SPLINE_MOVE_GRAVITY_ENABLE|S→C|SplineState(GravityEnable); S021-04D4-SC|

No global typed dispatch added; later SPEC-068 owns reconciliation/dispatch.
SPEC-013 owns outer envelopes; SPEC-026 owns distinct create-object spline
layout. Never substitute monster body for PacketBuilder::WriteCreate.

## Architecture and APIs

Binding [architecture](../../docs/architecture.md), [shared contract](../CONTRACT.md)
and [oracle review policy](../../docs/oracles.md) apply.
`world::messages::monster_movement` owns packet wrappers/errors and typed
rate/state opcode kinds. `world::movement::spline` owns MovingSpline, SplinePath,
PackedOffset and SplineError. Existing checked Reader/Writer, Guid, F32Bits,
Vector3/4, PackedVector3 and SPEC-018 MovementInfo reused. No new dependency,
byte primitive, parser framework, generator, production macro or lint exception.

All public body decoders consume exactly input, reject trailers, own decoded
values and leave caller input/state unchanged on error. Encoders compute sizes
and reserve fresh output before serializing; no partial output exposed on error.
Nested private read failures may have consumed private cursor progress; no
public reusable cursor/state is exposed. No crypto advancement occurs here.
Counts/lengths derive from immutable validated content. Public exact size
methods cover body only, never opcode/header. Framing remains separate.

## Frozen wire contracts

[Per-message source comparison and field table](../../tests/fixtures/spec_021/contracts.md)
and [native endpoint/literal review](../../tests/fixtures/spec_021/native-review.md)
are evidence appendices to this spec. All scalars little-endian.

### Monster and transport

00DD: mover packed GUID, raw unknown:u8, start:XYZf32, spline_id:u32, selector:u8.
02AE inserts transport packed GUID and signed i8 seat immediately after mover
GUID, before ordinary unknown byte. No application seat/GUID validation.
Selectors:0 NORMAL,1 STOP,2 facing XYZ12,3 facing full GUID8,4 facing anglef32.
Only STOP terminates immediately. All other admitted selectors require complete
movement data after facing fields. Unknown selector returns typed unsupported
layout retaining raw octet, never guessed NORMAL. MonsterMoveMode separates
STOP from required-moving alternatives, preventing invalid tail presence.
Canonical STOP lengths19..27 ordinary,21..37 transport.

Movement data: raw flags:u32, ANIMATION? (id:u8,time:u32), duration:u32,
PARABOLIC? (acceleration:f32,time:u32), path count:u32, path.
ANIMATION00200000 and PARABOLIC00000800 are independent any-bit predicates.
Both tails coexist in stated order. ENTER_CYCLE00100000 adds no animation tail.
Integer timing/ID words retain all bits, including negative signed-storage words;
never convert integer milliseconds numerically into floats. All uncompressed
IEEE-754 words, unknown flags and unrelated bits survive. No gameplay helper
mutual-exclusion, finite-coordinate, speed or spline-execution restrictions.

Either FLYING00002000 or CATMULLROM00040000 selects full-vector path; both also
do. Full path reads max(count,1) XYZ12 vectors. Packed path always reads full
XYZ12 destination then count.saturating_sub(1) packedu32 midpoint offsets.
Count0 and count1 both carry one vector but remain distinct wire states.
Sizes including count: full4+12*max(n,1); packed16+4*n.saturating_sub(1).
Count arithmetic and remaining bytes checked before reservation/iteration;
allocation errors distinct from infeasible counts, no oracle allocation cap.

SplinePath protects counts with positive-count constructors taking mandatory
first/destination plus remaining nodes/offsets, and explicit zero-count
constructors taking mandatory vector. Full node order retained verbatim;
CYCLIC00080000 adds no extra serialized bytes beyond counted vectors. AC
cyclic ground writer includes trailing zero fake point; flying includes initial
fake point. Do not erase/add/reconstruct nodes locally. Normal AC validated
Launch requires path size>1 and cannot emit smooth count0; native receive shape
still reads one initial vector. No original server writer claimed.

PackedOffset retains signed11/11/10-bit quarter-unit components. Sign extend
before scaling. Float construction checks finite values, quantizes toward zero,
then rejects out-of-range quantized components rather than wrapping. Native
range: X/Y -1024..1023 and Z -512..511 quarter units. Destination and offsets
remain different concepts; absolute reconstruction is caller interpretation.

### Notifications and completion

SplineRate: packed GUID + raw f32, canonical5..13 bytes, no counter.
SplineState: packed GUID only, canonical1..9 bytes, no boolean.031A is packed
GUID despite pinned gtker full-GUID declaration.0388 is raw f32 then packed
GUID (reverse of rate order), canonical5..13 bytes.045E native/AC agree on
rate layout despite absent gtker declaration.

02C9: packed mover GUID + corrected MovementInfo + u32 spline counter,
canonical35..101 bytes. Pinned gtker omits outer GUID. No ACK index before
MovementInfo and no speed/boolean tail. All130 SPEC-018 conditional shapes
apply; integer fall-time and physical jump slots A/B retained. Caller owns
spline matching, taxi state and all gameplay policy.

## Evidence and corrections

- wow_messages matrizaev fork `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Native Windows x86 build12340 SHA256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
  LLVM18 .text SHA256 `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`;
  Binana profile `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`.

Each row's matching definitions/readers/writers/sizes/tests and AC operational
paths were compared; native registrations, complete handler paths and literal
fallback were reviewed. See appendices for exact paths/functions/instruction
ranges, per-row registration locators, helper/control flow and incidental-hit
reasons. Positive native endpoints admit every row. No candidate-only or
catalog-only exclusion; no assertion of universal nonexistence needed.

[ORACLE-021](../KNOWN-ORACLE-BUGS.md#oracle-021-monster-movement-defects-fixed-in-the-reference)
records STOP/seat/effect masks/packing regressions plus remaining reference
count0,02C9 and031A defects. Native receiver overrides gtker zero-count helpers.
No AC0388 writer or gtker045E declaration found; native evidence resolves
respective gaps without claiming two-source agreement. Native exact-EOF behavior
and original server writers remain unknown, not needed for local shared complete
boundary contract. These are static instructions/synthetic fixtures, not captures.

## Acceptance and local verification

`tests/spec_021.rs`:14 public tests, plus runnable module doctest.
[Fixture dossier](../../tests/fixtures/spec_021/README.md) maps stable IDs to
independent READ/WRITE/LENGTH/PREFIX/TRAIL/UNKNOWN/BOUNDARY checks.

- [x] All29 rows encode/decode in admitted direction; opcode/frame/direction tests.
- [x] Eleven reviewed MM literals; independent construction for writes, including
  cyclic fake-point orders and zero-count mandatory vectors.
- [x] Four moving facing alternatives × four smooth selections × four effect
  selections, ordinary and transport; independent literal segments, high flags,
  signed seat, integer-time high bits and raw float words.
- [x] STOP no-tail/missing moving tail, unknown selectors, every strict fixture
  prefix/trailer, malformed huge counts before allocation, packed boundaries
  and max-plus-one, count0/1/many, nonminimal GUID canonicalization.
  Named host-width count regression derives expected error using checked
  `usize` arithmetic: size overflow precedes infeasible remaining bytes.
  Local execution uses64-bit host;32-bit target execution not performed.
- [x] Each rate/state kind at zero/sparse/full GUIDs; sync reversed order;
  02C9 all130 literal MovementInfo shapes at three outer GUID widths.
- [x] Arbitrary bytes across all decoder surfaces; structured paths, notifications,
  packed words, float bits and transport metadata supplement literal tests.
- [x] Invariant/resource/failure/API/dependency/manual evidence review.
- [x] `cargo test --test spec_021 --test spec_010 --test architecture` and full
  `make check`: nightly format check, all-target/all-feature Clippy with warnings
  denied, all-feature tests/doctests including13 architecture guards, warning-denied
  rustdoc. No features, so no feature matrix beyond existing gate.
- [x] Coverage/catalog/snapshot/plan/bootstrap/bug ledger updated; archived links.

Fuzz infrastructure and hosted CI remain unavailable. Arbitrary-input properties
are not fuzz assurance. No fuzz run or hosted run claimed. Context7 MCP tools
are not exposed in this session; no unavailable tool result claimed. Existing
published thiserror2/proptest usage reused without dependency/API changes.
