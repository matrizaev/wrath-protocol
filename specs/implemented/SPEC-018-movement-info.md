# SPEC-018: Shared Wrath movement information

Status: implemented; ready for independent review.

Prerequisite: [SPEC-017](SPEC-017-queries-and-template-responses.md).
Next numeric feature: [SPEC-019](../SPEC-019-player-movement.md).

## Delivered scope and ownership

`world::movement::info` owns the shared record in both directions, not any
opcode payload. No coverage-inventory opcode row is reassigned or marked
implemented by this spec. Outer mover GUID, opcode, framing, update speed tails,
vehicles, gameplay and session orchestration remain outside this shared codec.

The [shared contract](../CONTRACT.md) and [architecture](../../docs/architecture.md)
apply. `MovementInfo`, `MovementInfoFields`, `TransportMovement`, `JumpMovement`,
`MovementFlags`, `ExtraMovementFlags` and `MovementInfoError` form the public
facade. Immutable construction validates independent flag/tail presence; borrowed
`fields()` cannot mutate trusted values. Masks are distinct raw-preserving u32
and u16 semantic values. No new dependency, byte engine or lint exemption.
`codec::{Reader,Writer}` and `types::{F32Bits,Guid,Vector4}` are reused.

## Reviewed wire contract

All scalars are little-endian. No on-wire counts or dynamically allocated arrays.

| Order | Field / predicate | Physical bytes |
| --- | --- | ---: |
| 1 | primary flags / extra flags | 4 / 2 |
| 2 | timestamp | 4 |
| 3 | base x/y/z/orientation, each `F32Bits` | 16 |
| 4 | primary ON_TRANSPORT (`0x200`): packed transport GUID, XYZO, time, raw u8 seat | 1–9 + 16 + 4 + 1 |
| 4a | only inside transport, extra INTERPOLATED_MOVEMENT (`0x400`): time2 | 4 |
| 5 | SWIMMING (`0x00200000`) OR FLYING (`0x02000000`) OR extra ALWAYS_ALLOW_PITCHING (`0x20`): exactly one pitch | 4 |
| 6 | always-present raw u32 fall time | 4 |
| 7 | FALLING (`0x1000`): z-speed, slot A, slot B, XY-speed | 16 |
| 8 | SPLINE_ELEVATION (`0x04000000`) | 4 |

Length is `30 + transport + pitch + jump + spline`, maximum 88. Interpolation
without transport adds nothing. FALLING_FAR alone adds no jump words. Unknown
bits and opposing motion bits survive; no anticheat filtering or coordinate,
speed, finite-float or trig policy. Every f32 word preserves signed zero and NaN
payloads. Raw seat includes FF. Packed GUID selected-zero octets are accepted;
encoding canonically omits them. Native reader's extra-mask normalization and
in-memory default fields are application behavior, not byte representation.

Native evidence establishes physical jump order z/A/B/XY, not sine/cosine names.
AC and WPP name A sine/B cosine; generated wow_messages names A cosine/B sine.
Both unequal synthetic fixtures are valid physical records. Labels remain
unknown, not a material wire-layout blocker. Fall time is u32, not numeric f32.

## Boundary, resource and failure contracts

`decode` requires exact EOF. `decode_prefix` returns `(value, consumed)` and
leaves following bytes unparsed; truncation returns a typed error. Original native
exact-EOF policy is unknown; local complete boundaries follow shared contract.
Reads use fixed-size checked helpers, with at most eight packed GUID octets and
no wire-driven allocation. Private nested reads may advance their discarded
cursor on failure; individual scalar reads are atomic. Public borrowed input is
unchanged and no partial value escapes. Errors retain shared read/write/primitive
sources; construction errors retain field, both raw masks and expected/actual
presence. Encoding reserves exact canonical length in a fresh buffer; failure
exposes no partial output or external state. Private nested output must be
discarded on append failure. Length additions are bounded by the fixed 88-byte
maximum, with overflow-safe operations. No crypto state is involved.

## Mandatory source and native review

Actual read-only checkout revisions rechecked:

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/movement/common_movement_3_3_5.wowm`;
  `wow_world_messages/src/world/wrath/movement_info.rs::{read,write_into_vec,size}`
  and presence/size helpers; `transport_info.rs::{read,write_into_vec,size}`;
  `src/manual/wrath/movement_info.rs`; `src/util/functions/shared.rs` packed-GUID
  size/read/write and vector4 read/write helpers. I/O agrees on physical masks,
  branch widths/order and packed GUID traversal. Fall-time f32, pitch-size 10
  (I/O 4), and reverse-bits clearing defects are not copied. Manual update-block
  adapter is outside scope. No MovementInfo runtime fixture/test module exists
  in this pinned source; no upstream runtime-test assurance is claimed.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Server/WorldSession.cpp::ReadMovementInfo:1078–1114` and
  `WriteMovementInfo:1192–1230`; `Entities/Object/Object.h:288–339`;
  `Position.cpp:188–219`, `ObjectGuid.cpp` packed reader/writer and
  `src/server/shared/Packets/ByteBuffer.h::{readPackGUID,appendPackGUID}`.
  Flags u32/u16 and u32 fall time agree with native. Signed in-memory seat
  remains raw wire u8. Writer prepends mover GUID: deliberately excluded here.
  Anticheat removals after parsing are deliberately not validity checks.
- Original Windows x86 build 12340 image SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
  cached LLVM18 disassembly, Binana profile revision
  `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`.
  Native cache README/manifest and complete `.text` were inspected directly.
  Reader `004F4D40–004F4ECC` and writer `004F4ED0–004F504A` establish every
  predicate in the field table. Packed helpers `0076DC20–0076DC7F` and
  `0076DC80–0076DD14` traverse eight low-to-high mask bits. Scalar getters
  `0047B340/380/3C0/440` check boundaries before cursor advancement; writer
  calls are byte `0047AFE0`, word `0047B040`, dword `0047B0A0`, float `0047B160`.
  `CGUnit_C__OnMoveEvent:00740D30–007410A9`, call at `00740D4B`, establishes
  S→C shared-record use before opcode-specific processing.
  Outgoing builder `0071EF80–0071F05D` calls `007164B0–00716506`, which calls
  writer at `007164F9`; opcode-specific ACK branch C7 bypasses this shared
  record and is not implemented here. `0071F0C0` (review through `0071F1C8`) sends resulting
  CDataStore at `0071F1C8` through `ClientServices__Send:006B0B50–006B0B79`,
  establishing C→S use. Outer GUID, ACK fields and later tails stay packet-owned.
  `006E90E0–006E9101` delegates to `00987140–00987296`; slots copy from
  state +70/+74 to record +44/+48. `00988990–00988A1B` stores integer fall
  time and copies A/B in order, without naming them trigonometric values.

This spec owns **zero opcodes/names**: handler-map, focused opcode indexes,
function-name/send-call indexes and exhaustive opcode-literal admission review
are not per-row obligations here. Extractor query `MovementInfo --all-literals`
returns `Unknown opcode name or number: MovementInfo`, correctly identifying a
structure rather than an opcode. Full-text call-target searches independently
located the reader/writer/builder paths above; no index miss was used to infer
absence. Packet-row/direction admission remains with SPEC-019 onward.
[Detailed dossier](../../tests/fixtures/spec_018/README.md) retains comparison,
provenance, limitations and fixture IDs. Static review is not native execution
or packet-capture evidence. [ORACLE-018](../KNOWN-ORACLE-BUGS.md#oracle-018-movementinfo-fall-time-type-and-jump-slot-labels)
records corrections and semantic limits.

## Acceptance and verification

`tests/spec_018.rs`: eight public tests; 130 frozen literal rows in
`shapes.tsv` plus both unequal-jump literals and noncanonical GUID expectation.
`S018-MI-T{0,1}I{0,1}P{0..7}J{0,1}S{0,1}` covers every branch combination;
`S018-MI-{ZERO,FULL}` covers zero/full transport GUIDs (80/88 bytes).
Each row has independent READ/WRITE/LENGTH/PREFIX/TRAIL expectations. Additional
`S018-MI-{JUMP-SLOTS,NONCANONICAL,MASK-BOUNDARY}` cases cover raw u32 fall time,
slot order, canonicalization, all48 individual mask bits, maximum scalar words,
zero record, 88-byte maximum, constructor mismatches and successive prefix use.
No count overflow/max-plus-one wire scalar exists beyond fixed integer widths;
maximum record plus one byte is trailing data. Arbitrary-input and structured
properties exercise nested paths, consumed lengths, masks, floats and GUIDs.

Focused public tests, architecture/target tests, warning-denied Clippy and local
`make check` pass (nightly format, all-feature tests/doctests, rustdoc). Hosted CI
not run. Fuzz infrastructure remains absent; properties are not fuzz assurance.
No later-spec payload codec, catalog status change or upstream modification.
