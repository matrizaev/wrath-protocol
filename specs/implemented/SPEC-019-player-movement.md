# SPEC-019: Player movement messages

Status: implemented.24 admitted opcode rows,47 directions,24 distinct public
message types. No catalog-only rows remain in this spec. No later-spec codecs
or global world dispatch implemented.

Prerequisite: [SPEC-018](SPEC-018-movement-info.md).

## Goal and scope

Cover forward/stop, strafe/turn/pitch, jump/fall, swim/ascend/descend and
heartbeat messages for unmodified WoW3.3.5a build12340. Own typed bodies,
validation and opcode metadata, not sockets, sessions, movement simulation,
speed checks, application identity/position/flag eligibility or normalization.

[Shared contract](../CONTRACT.md) applies. Native/static source evidence and
independent fixtures are recorded in the
[fixture and native dossier](../../tests/fixtures/spec_019/README.md).
That dossier is normative evidence for each table row/direction/branch below;
its exact native registration, receive-case and outgoing operand addresses
are retained, not provisional research locators.

| Opcode | Native message | Admitted directions | Public type |
| --- | --- | --- | --- |
| 00B5 | MSG_MOVE_START_FORWARD | C↔S | MsgMoveStartForward |
| 00B7 | MSG_MOVE_STOP | C↔S | MsgMoveStop |
| 00B8 | MSG_MOVE_START_STRAFE_LEFT | C↔S | MsgMoveStartStrafeLeft |
| 00B9 | MSG_MOVE_START_STRAFE_RIGHT | C↔S | MsgMoveStartStrafeRight |
| 00BA | MSG_MOVE_STOP_STRAFE | C↔S | MsgMoveStopStrafe |
| 00BB | MSG_MOVE_JUMP | C↔S | MsgMoveJump |
| 00BC | MSG_MOVE_START_TURN_LEFT | C↔S | MsgMoveStartTurnLeft |
| 00BD | MSG_MOVE_START_TURN_RIGHT | C↔S | MsgMoveStartTurnRight |
| 00BE | MSG_MOVE_STOP_TURN | C↔S | MsgMoveStopTurn |
| 00BF | MSG_MOVE_START_PITCH_UP | C↔S | MsgMoveStartPitchUp |
| 00C0 | MSG_MOVE_START_PITCH_DOWN | C↔S | MsgMoveStartPitchDown |
| 00C1 | MSG_MOVE_STOP_PITCH | C↔S | MsgMoveStopPitch |
| 00C2 | MSG_MOVE_SET_RUN_MODE | C↔S | MsgMoveSetRunMode |
| 00C3 | MSG_MOVE_SET_WALK_MODE | C↔S | MsgMoveSetWalkMode |
| 00C9 | MSG_MOVE_FALL_LAND | C↔S | MsgMoveFallLand |
| 00CA | MSG_MOVE_START_SWIM | C↔S | MsgMoveStartSwim |
| 00CB | MSG_MOVE_STOP_SWIM | C↔S | MsgMoveStopSwim |
| 00DA | MSG_MOVE_SET_FACING | C↔S | MsgMoveSetFacing |
| 00DB | MSG_MOVE_SET_PITCH | C↔S | MsgMoveSetPitch |
| 00EE | MSG_MOVE_HEARTBEAT | C↔S | MsgMoveHeartbeat |
| 034A | MSG_MOVE_UPDATE_CAN_TRANSITION_BETWEEN_SWIM_AND_FLY | S→C | SmsgMoveUpdateCanTransitionBetweenSwimAndFly |
| 0359 | MSG_MOVE_START_ASCEND | C↔S | MsgMoveStartAscend |
| 035A | MSG_MOVE_STOP_ASCEND | C↔S | MsgMoveStopAscend |
| 03A7 | MSG_MOVE_START_DESCEND | C↔S | MsgMoveStartDescend |

## Frozen wire contract

All rows use packed mover GUID followed by corrected SPEC-018 MovementInfo,
without opcode/header, ACK counter, speed, extra boolean or EOF-selected tail.
Client and server syntax was reviewed independently; identical body reuse is
justified by native outgoing/receiver paths, not inferred from MSG naming or
server echo.034A has **only** S→C admission. Its former catalog-only candidate
is resolved by original positive receiver and is now implemented, not excluded.
Neither wow_messages nor AC has its body; no source agreement is claimed there.
No C→S declaration or sender is admitted for034A; MSG spelling alone is not a
bidirectional candidate. Catalog client lookup returns WrongDirection.

Let G=1+popcount(outer mask), from1 through9. Movement begins at G:

1. u32 primary mask, u16 extra mask, u32 timestamp, four f32 XYZO words (26).
2. Primary0200 selects transport: packed GUID, four f32 XYZO, u32 time, u8 seat.
   Only within transport, extra0400 adds u32 time2.
3. One f32 pitch if primary intersects02200000 or extra0020.
4. Always-present u32 raw fall time; never numeric float conversion.
5. Primary1000 selects four f32 jump words z/A/B/XY; no trig label claimed.
6. Primary04000000 selects f32 spline elevation.

Length =G+30+transport(0 or innerG+21+[0/4])+pitch(0/4)+jump(0/16)+spline(0/4).
Minimum31, maximum97. Each GUID loop is bounded8 and nested optional regions
are checked against actual remaining input. No wire count/allocation loop.
No opaque body forwarding. Unknown mask bits, opposing flags, all float payloads,
integer times and semantic GUID values survive; selected zero GUID bytes are
accepted and canonically omitted on encoding. Opcode names do not force flag
values. Zero mover GUID is syntactically representable, not authorized identity.
034A state is extra4000, with no extra bytes and no validation on that bit.

Complete decoders reject every strict prefix and forbidden trailing byte.
Original native exact-EOF policy is unknown; local exact-boundary policy is
shared repository contract, not a claim of native rejection. A failed private
nested read can advance its discarded cursor; caller input never changes.
Encoders check size, reserve fresh output, and expose no partial output on error.
No caller buffer, reader or header cipher is advanced by body failure.

## Architecture and APIs

Facade: `world::messages::player_movement`; private cohesive `linear.rs`,
`angular.rs`, `vertical.rs` modules hold distinct named immutable message types.
This translates candidate opcode-named plan files per `src/AGENTS.md`; no source
generator, packet DSL, macro-generated production code or redundant byte engine.
One private Body composes shared Reader/Writer, Guid packing and validated
MovementInfo, without duplicating its parser or mask checks. No new primitives,
dependencies, Cargo configuration or lint exceptions.

Every message exposes `try_new(Guid, MovementInfo)`, borrowed `info()`, `guid()`,
`decode_body`, `encode_body` and checked `encoded_body_len`. Ordinary bidirectional
types have client `OPCODE:u32` and `SERVER_OPCODE:u16`;034A has `OPCODE:u16`.
The same type serves identical reviewed layouts; no redundant Client/Server
payload copies. Distinct public types/constants preserve message identity.
Static directional **metadata** resolution is updated and tested; complete
world message enum dispatch remains SPEC-068. No local speculative family enum.
`PlayerMovementError` preserves ReadError, WriteError, PrimitiveError and
MovementInfoError with raw opcode context through thiserror2.

## Source/native comparison and disposition review

Actual pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`,
AC `015976f5298ad374c4e6f8a8d22665946cb4ec32`. Every ordinary `.wowm`/Wrath
codec, read/write/size and absent Wrath runtime tests were compared; all23
normalized codecs agree on outer GUID placement and nested shape. Shared
transport/vector/GUID helpers reviewed. SPEC-018/ORACLE-018 corrections still
apply to raw fall time, ordered slots, flags and pitch size; no reference
panics, closed gameplay eligibility or faulty clear helpers are copied.

AC HandleMovementOpcodes reads packed GUID + ReadMovementInfo; its operational
broadcast uses original opcode + WriteMovementInfo (which includes outer GUID).
All23 registrations reviewed, not assumed from family membership.034A has only
catalog/NULL registration in AC and lacks gtker body. Positive original receiver
resolves its S→C body despite those gaps.

Native image hash, tool/profile pins, complete-text searches, per-opcode
extractor runs with focused and exhaustive indexes, all24 direct registrations,
23 outgoing operands, receive jump-table mappings, selector exclusions,
material/unrelated literal findings and limitations appear in dossier.
Reader004F4D40–004F4ECC, writer004F4ED0–004F504A, packed helpers0076DC20–0076DD14,
callback00741B60–00741BB5 and builder0071EF80–0071F209 establish syntax.
034A case00740FE8 calls006EF1C0–006EF220; state bit4000 comes from parsed extra
mask. Registration007424E5 and shutdown literal00742D69 are its only two numeric
hits; do not mistake positive receiver for a reviewed exclusion.

No unresolved row or material layout/direction conflict remains in admitted
scope. Unknown trig semantics and native EOF policy remain explicit limits,
not reasons to guess different byte layouts. New concrete direction/body
evidence requires reopening affected contract. Nothing claims universal
nonexistence, captures, native execution, hosted CI or fuzz assurance.

## Independent fixtures and acceptance

`tests/spec_019.rs` has28 public tests plus module doctest. Every ordinary
opcode has a named both-direction test;034A has a named native-admission
regression and wrong-client-direction check. Literal base33 and130 shared
literal shapes form per-message corpus with distinct outer/transport GUIDs,
asymmetric timestamps/raw XYZO, integer fall time, ordered jump slots, all
pitch-trigger subsets and independent optional blocks. Public expected values
are constructed separately from decode output.47 directions each test exact
bytes, lengths and frame opcode widths, every strict prefix and trailing byte.
Maximum97 and byte98 trailing are checked for every public type. Outer zero,
full and selected-zero GUID regressions distinguish consumed/canonical sizes.

Fixture IDs:
`S019-OPCODE-{CS,SC}-S018-MI-SHAPE-{READ,WRITE,LENGTH,PREFIX,TRAIL,UNKNOWN}`;
034A hasSC only. Dossier maps every row to IDs and describes literal provenance.
Successive client/server framing tests prove child boundaries and distinct
opcodes over identical body bytes. Typed nested errors retain opcode context;
failed parse cannot corrupt subsequent independent parsing. Arbitrary bytes
exercise all24 decoders; structured GUID/raw-float/mask-selected properties
reach nested paths. No wire count/maximum-plus-one scalar exists; no artificial
cap or impossible-input test is invented.

## Verification

Focused `cargo test --test spec_019` passes28 tests. Architecture/target and
catalog tests pass. Local `make check` passes nightly format check, all-target/
all-feature Clippy with warnings denied, all-feature tests/doctests (including
13 architecture checks), and warning-denied rustdoc. No crate features exist,
so no additional supported feature matrix applies. Archive/inbound-link checks
confirm original root spec is removed without stub, redirect or duplicate.
Hosted CI unavailable; decoder fuzz infrastructure absent. Property testing is
not fuzz assurance. No upstream checkout, later codec or tooling policy changed.
