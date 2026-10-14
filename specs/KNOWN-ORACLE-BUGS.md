# Known oracle defects and regression obligations

Companion to [CONTRACT.md](CONTRACT.md). Corrections here and in owning specs
override source-layout candidate appendices. This is a reviewed defect ledger,
not a claim that all oracle bugs have been found or that local codecs exist.
All listed regression tests are **required, not yet implemented**.

## Snapshot and review rules

- Current message reference: matrizaev/wow_messages commit
  `c649e09477528a36472f8c05baff60c0fc7db4d6` (`Fix Wrath monster movement codecs`).
  The local checkout is detached at this exact commit. No branch name substitutes
  for the revision in an evidence claim.
- Independent source: AzerothCore
  `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Previous reference was `2d00529538f64ad12a84ae61be2ff07a4a3c566f`, a separate
  flag-if/else codegen branch, not the monster-move fix. Comparing both snapshots
  found only two changed `.wowm` files: `smsg_monster_move.wowm` and
  `smsg_monster_move_transport.wowm`. Login layouts, world opcode ownership,
  aliases, remaining `.wowm` layouts and update-field groups are unchanged.
  The changed movement declarations, nested record and fixture counts have been
  re-reviewed; generic generated-code behavior is not thereby verified.
- A fix in the reference does not establish a fix in this library. Each owning
  spec must add named public-codec regressions using independent expected bytes,
  plus its full branch/direction/error matrix, before completion.
- When a reference changes, compare definitions, nested helpers, generated
  readers/writers/size computations and tests. Do not replace revision strings
  without checking the affected contracts. Do not copy codegen's expanded
  selector lists as native validity restrictions or lose any-bit/negation rules.

## ORACLE-021: Monster movement defects fixed in the reference

Owner: [SPEC-021](SPEC-021-monster-and-spline-movement.md).
Reference status: corrected in `c649e09477`; local codec status: unimplemented.

| Previous defect | Required local contract / regression |
| --- | --- |
| STOP still had a movement tail | STOP ends at selector; reject appended tail and require movement data for non-STOP selectors; `MM-STOP` |
| Transport seat omitted | Signed `i8` seat follows transport packed GUID and precedes unknown byte; `MM-TRANSPORT-STOP` |
| ENTER_CYCLE selected animation; animation ID was `u32` | Only ANIMATION selects `u8` ID + `u32` start time; `MM-ENTER-CYCLE`, `MM-ANIMATION` |
| Smooth paths passed through packed-path helper | Either FLYING or CATMULLROM selects count full vectors; test each bit, both and unrelated bits; `MM-FULL` |
| Packed offsets decoded without correct sign/fraction semantics | Full destination first, then signed 11/11/10-bit quarter-unit midpoint offsets; `MM-LINEAR-SIGNED` |
| Count/allocation or tail handling relied on permissive helpers | Check remaining bytes and budgets before allocation; every strict prefix, oversized count, trailing bytes and failed-write effects |

Reference evidence:

- `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move.wowm:31–70`;
  eight attached Wrath fixtures.
- `wow_message_parser/wowm/world/movement/smsg/smsg_monster_move_transport.wowm:21–42`;
  one attached signed-seat/STOP fixture.
- `wow_world_messages/src/world/wrath/monster_move_data.rs`,
  `smsg_monster_move.rs`, `smsg_monster_move_transport.rs`;
  `wow_world_messages/src/util/functions/wrath.rs` and `wrath/tests.rs`.

Independent evidence:

- `src/server/game/Movement/Spline/MovementPacketBuilder.cpp`:
  `WriteCommonMonsterMovePart`, `WriteStopMovement`, `WriteLinearPath`,
  `WriteCatmullRomPath`, `WriteCatmullRomCyclicPath`, `WriteMonsterMove`.
- `src/server/game/Movement/Spline/MoveSplineInit.cpp:114–170`: prefix and seat.
- `src/server/game/Movement/Spline/MoveSplineFlag.h`: ANIMATION,
  ENTER_CYCLE, Mask_CatmullRom and `uint8 getAnimationId()`.
- `src/server/shared/Packets/ByteBuffer.h:494–501`: XYZ packing formula.

Required representation separates STOP from moving variants, packed destination
and offsets from full-vector nodes, and independently selected animation and
parabolic tails. It must not treat raw flags as mutually exclusive selectors.
Create-object spline data (`PacketBuilder::WriteCreate`, SPEC-026) is a different
wire structure, not reusable MonsterMoveData.

Zero-count packed paths remain unresolved: the fork helper emits only a zero
count, while AzerothCore's linear writer unconditionally appends a destination.
Its ordinary path-construction invariants may prevent this case. Neither helper
round trips nor unreachable sender states prove native receive behavior.
Resolve zero/one-node and cyclic fake-point contracts before SPEC-021 completion.
The fix does not resolve SPEC-018's fall-time/jump-order dispute.

### Independent monster-move body fixtures

All are hand-constructed from the reviewed field tables and packing arithmetic,
not copied from oracle encoders or captures. Target build 12340, S→C. Bytes are
payloads only; opcode/header bytes belong to framing tests. Chosen nonzero
unknown byte is retained metadata, not an imposed constant. Packed GUID zero
uses a single zero presence mask.

#### MM-STOP — opcode `0x00DD`, 19 bytes

Mover 0, unknown `0x5A`, start `(1,2,3)`, spline ID `0x11223344`, STOP.

```text
00 5a
00 00 80 3f 00 00 00 40 00 00 40 40
44 33 22 11
01
```

#### MM-TRANSPORT-STOP — opcode `0x02AE`, 21 bytes

Mover/transport 0, seat -2, unknown `0x5A`; remaining fields match MM-STOP.

```text
00 00 fe 5a
00 00 80 3f 00 00 00 40 00 00 40 40
44 33 22 11
01
```

#### MM-ENTER-CYCLE — opcode `0x00DD`, 43 bytes

Start `(10,11,12)`, ID `0x11223344`, NORMAL, flags `0x00100000`, duration
`0x01020304`, one destination `(14,15,16)`. No animation bytes.

```text
00 5a
00 00 20 41 00 00 30 41 00 00 40 41
44 33 22 11 00
00 00 10 00
04 03 02 01
01 00 00 00
00 00 60 41 00 00 70 41 00 00 80 41
```

#### MM-ANIMATION — opcode `0x00DD`, 48 bytes

Same common fields and destination; flags `0x00200000`, animation ID `0x6B`,
start time `0x11223344`. Exactly five extra animation bytes.

```text
00 5a
00 00 20 41 00 00 30 41 00 00 40 41
44 33 22 11 00
00 00 20 00
6b 44 33 22 11
04 03 02 01
01 00 00 00
00 00 60 41 00 00 70 41 00 00 80 41
```

#### MM-LINEAR-SIGNED — opcode `0x00DD`, 47 bytes

Same common fields; flags 0, duration `0x01020304`, count 2, destination
`(14,15,16)`, one packed offset `(-0.25,1.5,-128)`. Quantized components
`(-1,6,-512)` give word `0x800037FF`. Relative midpoint is `(12,13,14)`;
the optional absolute observation is `(12.25,11.5,142)`, not the stored offset.

```text
00 5a
00 00 20 41 00 00 30 41 00 00 40 41
44 33 22 11 00
00 00 00 00
04 03 02 01
02 00 00 00
00 00 60 41 00 00 70 41 00 00 80 41
ff 37 00 80
```

#### MM-FULL — opcode `0x00DD`, 55 bytes

Same common fields; FLYING flags `0x00002000`, duration `0x01020304`, count 2,
full vectors `(1.25,-2.5,3.75)` and `(-4,5.5,-6.25)`. Replacing flag word with
`00 00 04 00` (CATMULLROM) or `00 20 04 00` (both) keeps this exact path tail
and size. Add unrelated bits without changing the selected path layout.

```text
00 5a
00 00 20 41 00 00 30 41 00 00 40 41
44 33 22 11 00
00 20 00 00
04 03 02 01
02 00 00 00
00 00 a0 3f 00 00 20 c0 00 00 70 40
00 00 80 c0 00 00 b0 40 00 00 c8 c0
```

## ORACLE-050: Reputation list namespace and width defect

Owner: [SPEC-050](SPEC-050-progression-and-reputation.md).
Reference status: **still defective in `c649e09477`**; local codec: unimplemented.

The five visible/standing/watched/inactive/at-war messages use `u32` reputation
list indices, not the two-byte closed base-faction enum. The generated watched
reader even requires a two-byte body and performs `read_u16_le().try_into()`;
valid four-byte bodies fail. Standing records are eight bytes, not six.
At-war is a raw zero/nonzero byte, not the initialization FactionFlag bitmask.
Inactive likewise accepts nonzero bytes. Watched `0xFFFFFFFF` means none.

Evidence:

- `wow_message_parser/wowm/world/faction/` and matching Wrath Rust codecs:
  faulty `Faction<u16>` fields and no attached fixtures for these five messages.
- `src/server/game/Reputation/ReputationMgr.cpp:178–262`: `uint32` list indices,
  standing words, initialization count 128 and visible writer.
- `src/server/game/Reputation/ReputationMgr.h:39–49`: `RepListID = uint32`.
- `src/server/game/Handlers/CharacterHandler.cpp:1292–1301`, `1338–1353`:
  `uint32` indices and `uint8` scalar readers. ReputationMgr accepts scalar
  toggles as C++ bool, so every nonzero byte means true.

Use distinct protocol concepts for list indices and base faction IDs. Preserve
raw `u32` words and scalar toggle bytes; content existence, GUI slot eligibility,
faction relationships and account policy belong outside structural decoding.
The fixtures below deliberately include synthetic large IDs to expose narrowing;
they are not claims that those IDs identify native client content.

### Independent reputation body fixtures

Hand-constructed little-endian payloads for build 12340; no framing or oracle
encoder output. Standing -3000 has raw bits `0xFFFFF448`.

| Fixture ID | Opcode / direction | Fields | Size | Literal payload hex |
| --- | --- | --- | --- | --- |
| REP-VISIBLE-32 | `0x0123` S→C | list index 257 | 4 | `01 01 00 00` |
| REP-WATCH-NONE | `0x0318` C→S | no watched faction | 4 | `ff ff ff ff` |
| REP-ATWAR-RAW | `0x0125` C→S | list index 257, scalar true byte `0x02` | 5 | `01 01 00 00 02` |
| REP-INACTIVE-RAW | `0x0317` C→S | list index 257, scalar true byte `0xFF` | 5 | `01 01 00 00 ff` |
| REP-STANDING-32 | `0x0124` S→C | bonus 0, rank-increased 1, count 1, list index 257, standing -3000 | 17 | `00 00 00 00 01 01 00 00 00 01 01 00 00 48 f4 ff ff` |

Required named regressions assert each public decoded value, literal encoding,
exact size, direction, all strict prefixes and trailing-byte rejection. Add
0/127/128/257/high-word indices, 0/1/2/255 scalar bytes, maximum words and
infeasible counts. Preserve raw bytes when observing booleans. A bool-only
representation must not silently canonicalize a decoded nonzero scalar.

## ORACLE-050-FORCED: Related base faction width defect

`ForcedReaction.faction` also uses the faulty two-byte closed enum, but this
message's identifier is a **base `Faction.dbc` ID**, not a reputation-list index.
Required record: `u32 faction_id`, `u32 reputation_rank`. Evidence:
`ReputationMgr::SendForceReactions`,
`src/server/game/Reputation/ReputationMgr.cpp:165–175`.

Independent fixture REP-FORCED-32: build 12340, opcode `0x02A5`, S→C,
count 1, synthetic base faction ID `0x00012345`, rank 4; 12 payload bytes:

```text
01 00 00 00 45 23 01 00 04 00 00 00
```

No global replacement of every Faction field is authorized; review each
identifier's namespace and on-wire width independently.

## ORACLE-026-EFFECT-TIME: Create-object spline time is not a float

Owner: [SPEC-026](SPEC-026-object-update-and-destruction.md).
The fork's `MovementBlock` declares `effect_start_time: f32`; AzerothCore
`PacketBuilder::WriteCreate` writes the integer effect-start word, as does its
monster-move parabolic tail. Width is four bytes in both cases, but numeric
float conversion changes the time value and bytes. AzerothCore's
`src/server/game/Movement/Spline/MoveSpline.h:68` stores this as `int32`;
use a 32-bit integer time representation or lossless raw `u32` bits, not an
unsigned-only semantic restriction. Require a named complete living+spline
object-update regression containing `0x11223344` as `44 33 22 11`, plus a high-bit
word, without numerically converting the integer to a float. The same signed
storage caveat applies to the fork's monster-move animation/parabolic time words.

The monster-move patch did not change create-object spline definitions.
Independent native evidence and the rest of the complete update record/branch
matrix remain SPEC-026 completion obligations; this correction is not complete
object-update compatibility.

## Verification performed for this reference review

One-time audits outside the repository checked unchanged catalog ownership,
login declarations and update fields, exact source ranges, all feature revision
pins, and the 12 literal body fixture lengths/values above. They are evidence
checks, not production decoder tests or automated architecture enforcement.

Focused tests against the pinned reference were run with:

```sh
CARGO_TARGET_DIR=/tmp/wrath-protocol-oracle-target cargo test \
  --manifest-path .upstream/wow_messages/wow_world_messages/Cargo.toml \
  --locked --offline --no-default-features --features wrath \
  --lib util::functions::wrath::tests
CARGO_TARGET_DIR=/tmp/wrath-protocol-oracle-target cargo test \
  --manifest-path .upstream/wow_messages/wow_world_messages/Cargo.toml \
  --locked --offline --no-default-features --features wrath,sync \
  --lib world::wrath::smsg_monster_move
```

Results: nine helper/tail tests and nine message fixture tests passed. The
reference emitted pre-existing unused/dead-code warnings. These runs establish
reference regression behavior only, not native capture validation or local
codec coverage. Reference checkout remains clean.

At the time of this reference review, local formatting, Clippy, Cargo tests and
warning-denied rustdoc passed with zero local tests. The later
[architecture bootstrap](../docs/bootstrap.md) adds local foundation/structural
tests, not native codec coverage or these oracle-defect regressions.
Separate declared-version verification via
`cargo +1.99 check --all-targets --all-features --locked` remains blocked because
the named `1.99` toolchain is not installed, although current stable reports 1.99.0.
No independent MSRV or fuzz assurance is claimed; structural-guard scope and its
manual residual obligations are recorded in the bootstrap document.

## Remaining discrepancies and closure

[CONTRACT.md](CONTRACT.md) retains unresolved player movement, teleport/calendar
directions, realm footer, compound packets, login survey and Warden obligations.
Neither the corrected reference revision nor this ledger resolves them.
SPEC-001 also documents permissive login length/constant readers, closed metadata
tags and unchecked account-length writes; its independent fixtures remain required.

These are evidence/fixture requirements for future implementation in numeric
spec order. No world or reputation codecs may bypass active SPEC-001. Mark a
regression implemented only when its production codec and public-byte tests
exist and pass without ignored references; retain its fixture ID and provenance.
