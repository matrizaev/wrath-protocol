# SPEC-026 native evidence dossier

## Identity and scope

Target: unmodified WoW 3.3.5a Windows 386 build 12340. The cached client is
PE32/i386, SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
The [retained cache](../../../.upstream/native-12340/README.md) contains the
[complete static `.text` listing](../../../.upstream/native-12340/client-12340.text.disassembly.txt)
with byte addresses. Its SHA-256 is
`cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`, recorded
in the cache [checksum manifest](../../../.upstream/native-12340/SHA256SUMS).
This dossier records manual control-flow and reader-helper review; the
executable was not run and none of the fixture bytes are captures.

Reference pins:

- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`
- Client image: `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`

Reviewed source functions:

- wow_messages `wow_message_parser/wowm/world/gameobject/smsg_update_object_3_3_5.wowm`: `UpdateType`, `UpdateFlag`, `MovementBlock`, `Object`, and `SMSG_UPDATE_OBJECT`; `wow_message_parser/wowm/world/gameobject/smsg_destroy_object.wowm`: `SMSG_DESTROY_OBJECT`.
- wow_messages generated readers/writers: `wow_world_messages/src/world/wrath/smsg_update_object.rs` and `smsg_destroy_object.rs`.
- AzerothCore `src/server/game/Entities/Object/Updates/UpdateData.cpp::UpdateData::BuildPacket` and `UpdateData.h::{OBJECT_UPDATE_TYPE, OBJECT_UPDATE_FLAGS}`.
- AzerothCore `src/server/game/Entities/Object/Object.cpp::{BuildMovementUpdateBlock, BuildCreateUpdateBlockForPlayer, BuildMovementUpdate, BuildValuesUpdateBlockForPlayer, DestroyForPlayer}`.
- AzerothCore `src/server/game/Movement/Spline/MovementPacketBuilder.cpp::PacketBuilder::WriteCreate` (line 159).

`BuildMovementUpdateBlock` is present in the pinned AzerothCore declaration and
definition but has no in-checkout caller. It is recorded as a source candidate,
not an exercised operational writer.

## Native dispatch and readers

`ClntObjMgrInitialize` at `0x004D76E0` registers `0x00A9` to
`ObjectUpdateHandler` (`0x004D73A0`), `0x01F6` to
`ObjectCompressedUpdateHandler` (`0x004D74D0`), and `0x00AA` to
`OnObjectDestroy` (`0x004D7610`). The compressed handler redispatches normal
opcode `0x00A9`; SPEC-013 owns the compressed envelope.

At `0x004D73A0`, the A9 handler reads the outer u32 count, probes the first
selector byte and, when it is 4, sends that prefix to `0x004D7230`. Otherwise it
restores the cursor. It calls the ordinary-record loop `0x004D7050` with its
starting index set to 1 after the prefix or 0 without it. The count includes
the prefix. `0x004D7230` reads a u32 GUID count and that many packed GUIDs.

The ordinary loop's jump table at `0x004D70E8` routes selectors 0, 1, 2, 3 and
5 to VALUES, MOVEMENT, CREATE_OBJECT, CREATE_OBJECT2 and NEAR_OBJECTS handlers.
Selector 4 maps to the error path here; values above 5 are rejected. The
selector-5 reader at `0x004D6F40` reads a u32 count and packed GUIDs. Thus the
native contract is one optional first-only out-of-range prefix, followed by
ordinary records; a second selector 4 is not another list record.

### Selector 1: MOVEMENT

The selector-1 table entry at `0x004D7091` reads a packed GUID with
`0x0076DC20`, then calls `0x004F5050`. That reader calls `0x004F4CA0`, which
reads u32 MovementFlags and u16 upper MovementFlags, then sizes/skips the
MovementInfo remainder from the movement predicates. The base remainder is
timestamp plus Vector4d position; the conditional additions are transport,
pitch, falling vectors and spline elevation. `0x004F5050` then consumes 36
bytes for nine speed/rate words and dispatches optional spline data to
`0x004F4A50` when SPLINE_ENABLED is set.

This native selector-1 path does not read an UpdateFlag u16 and does not run the
create-record update-flag tails. The pinned wowm schema reuses `MovementBlock`
for this selector. AzerothCore's `Object::BuildMovementUpdateBlock` writes that
u16 prefix too, but the pinned checkout contains only its declaration and
definition, with no caller. Treat that function as an unexercised candidate,
not an operational writer that overrides the native receiver. The corrected
contract is frozen by `S026-A9-MOVEMENT-STATUS`.

### Create selectors 2 and 3

Both selectors route to `0x004D6C00`, which reads packed GUID and object type.
Its create-state parser `0x004D3890` reads a u16 UpdateFlag and applies these
branches:

- `0x0020` LIVING: `0x004F5090` reads MovementInfo, nine speed/rate words, and
  optional spline state.
- Otherwise `0x0100` POSITION: packed transport GUID followed by eight raw
  f32-bit words in the matching AC writer order: position XYZ, transport-offset
  XYZ, orientation and one additional orientation word.
- Otherwise `0x0040`: four position/orientation words.

The `0x0100` width is a reviewed source conflict. Pinned wowm `MovementBlock`
declares only `Vector3d + Vector4d` (28 bytes after the packed GUID). Exercised
native reader `0x004D3890` takes the packed GUID at `0x004D38D2–0x004D38DC`,
then calls the four-byte float reader `0x0047B440` eight times at
`0x004D38E5–0x004D393E`: three words, three words, and two orientation words.
`0x0047B440` explicitly bounds/advances four bytes at `0x0047B449–0x0047B466`.
AzerothCore `Object::BuildMovementUpdate` in `Object.cpp`, reached by the
operational `BuildCreateUpdateBlockForPlayer`, writes the packed transport GUID,
XYZ, three offset-or-position words, orientation and final orientation/zero.
Thus native and the exercised server writer agree on 32 bytes after GUID;
native evidence overrides wowm's 28-byte candidate. Fixture
`S026-A9-CREATE-POSITION-TAILS` freezes all eight words, and its public test
checks both direction boundaries and encoded-size agreement.
- Then, independently and in order: bit `0x0008` reads u32; bit `0x0010` reads
  u32; bit `0x0004` reads packed GUID; bit `0x0002` reads u32; bit `0x0080`
  reads u32 plus f32; bit `0x0200` reads u64.

The source names for bits `0x0008` and `0x0010` conflict: wowm names them
LOW_GUID/HIGH_GUID and calls the fields `unknown0`/`unknown1`; AzerothCore calls
them UNKNOWN/LOWGUID. Native parsing confirms two independent u32-presence
conditions in that order, but does not justify giving those words GUID
semantics. The wire contract therefore retains raw bits and bit-position field
names. This avoids changing the complete byte layout or discarding unknown
values.

The create MovementInfo reader `0x004F4D40` handles MovementFlags conditionals.
`0x004F5090` reads the nine rate words at fixed four-byte strides and checks
SPLINE_ENABLED before calling `0x004F4B50`. The spline reader uses precedence
FINAL_ANGLE (`0x00020000`, four-byte angle), else FINAL_TARGET (`0x00010000`,
u64 target), else FINAL_POINT (`0x00008000`, Vector3d). It then reads
time-passed, duration, ID, three f32-bit modifiers/acceleration, and the
effect-start u32 word. `0x004F4AE0` reads a u32 node count, count Vector3d nodes,
and a u8 mode; the caller reads the final Vector3d. The effect-start u32 read
at `0x004F4C09` closes ORACLE-026-EFFECT-TIME.

### VALUES and destroy

Selector 0 at `0x004D70A6` routes packed GUID plus the native update-mask/value
reader. The reader scans mask words and consumes one u32 for each set field;
this does not establish that OBJECT_FIELD_TYPE must be present. The raw
VALUES-specific oracle correction and partial-field cases remain documented in
the fixture README and ORACLE-025.

`OnObjectDestroy` at `0x004D7610` calls the native u64 reader `0x0047B400`, then
the u8 reader `0x0047B340`. The callback takes the false path only for zero; any
nonzero byte takes the death-notification path. AzerothCore's
`Object::DestroyForPlayer` writes 0 or 1. Both frozen bodies are nine bytes.

## Exhaustive opcode-literal cross-reference review

Reused the cached `opcode-literal-crossrefs.tsv` exhaustive index and reviewed
every immediate hit in its containing function where identified, otherwise in
its surrounding instruction and call context. Reproduce queries with
`python3 .upstream/native-12340/extract-message-evidence.py 0x00A9 --all-literals --max-refs 100`
and the same command using `0x00AA`. The extractor reports 10 literal hits for
A9 and 75 for AA. The A9 hits are:

| Address | Reviewed disposition |
| --- | --- |
| `0x004D5A40` | Clears A9 registration during object-manager teardown. |
| `0x004D758E` | Compressed-update handler redispatches inflated body as A9. |
| `0x004D7703` | Registers A9 to `ObjectUpdateHandler`. |
| `0x004F4814` | `CPassenger::AddToTransport` passes constant to `MovementGetTransportMtxX`; not packet dispatch. |
| `0x005A2183` | Argument to internal `ClntObjMgrObjectPtr` lookup; not a stream read or registration. |
| `0x006DC534` | `CGPlayer_C::CanUseItem` stores `0xA9` as a result value. |
| `0x0076B6BE` | `ConsoleDetectSaveHardware` compares a value from its global/config lookup path; no packet cursor. |
| `0x007F5D49`, `0x007F696A` | Pass event number to `FrameScript_SignalEvent`. |
| `0x008E4D9D` | Argument to generic internal callback/list helper `0x008CFF30`; no packet dispatch. |

AA's 75 hits comprise nine `push` immediates, 56 `mov $0xAA,%ecx` copies,
eight other immediates, and two comparisons. The two registration-related pushes
are `0x004D5A6F` (clear) and `0x004D773D` (register `OnObjectDestroy`). The other
seven pushes are internal setup/callback arguments: `0x0047273C` in a structure
initializer that also passes `0xB1`/`0xB7` to the same helper; `0x005215F5` in
`CGGameUI::CastItemSpell`; `0x0057E0E8`, `0x0057EA4B`, and `0x0057F4BD` to
`Script_SendUniqueSignal`; `0x005D6A55` in an internal object-manager lookup;
and `0x00708E88` to `CGGameUI::DisplayError`. None is a packet reader or handler
registration.

All 56 immediate moves set ECX to 170, set a destination, then execute
`rep movsl`, copying 170 dwords; `0xAA` is the copy count. `shufps` hits at
`0x004E7141`, `0x004E7178`, `0x004E71DB`, `0x004E7223`, `0x004E725C`,
`0x004E731D`, and `0x004E7332` use `0xAA` as a SIMD lane selector. The `0x006DB363` comparison is an exclusive bound in
`CGPlayer_C::SaveTabard`; `0x0076B6C6` is another configuration-value test in
`ConsoleDetectSaveHardware`. The remaining literal `int $0xAA` at `0x008DB65C`
is outside any profiled message handler and provides no message-path evidence.

The opcode-name/function-name overlap index is navigation only (53 A9 and 11 AA
name hits); method names such as `UpdateObject`/`Destroy` are not treated as
wire references. The cached direct-handler map reports zero A9/AA registrations
because it indexes `ClientServices::SetMessageHandler` at `0x006B0B80`; these
opcodes use the distinct `NetClient::SetMessageHandler` call at `0x00631FA0` in
`ClntObjMgrInitialize`. The one send-call candidate returned for AA is in
`CGPlayer_C::SaveTabard` at `0x006DB4C0`; its call arguments contain no A9/AA
literal, and the later `0x1CB` argument belongs to `FrameScript_SignalEvent`,
not that send call. Thus no extra direction/layout claim follows from incidental
literal hits. All conclusions remain static-disassembly review, not execution or
capture evidence.

## Frozen independent bodies

| Stable ID | File | Bytes | Expected public observation |
| --- | --- | ---: | --- |
| OBJECT-VALUES-NO-TYPE | [values-health.hex](values-health.hex) | 17 | Raw VALUES mask succeeds without field 2 |
| OBJECT-VALUES-PARTIAL-GUID | [values-partial-guid.hex](values-partial-guid.hex) | 21 | Raw partial mask succeeds; complete GUID getter reports partial field |
| S026-A9-OUT-OF-RANGE-PREFIX | [out-of-range-prefix.hex](out-of-range-prefix.hex) | 15 | Count 1 includes first selector-4 prefix with two packed GUIDs |
| S026-A9-MOVEMENT-STATUS | [movement-status.hex](movement-status.hex) | 74 | Selector 1, no UpdateFlag, no optional MovementInfo branches, nine distinct rates |
| S026-A9-CREATE-SPLINE-EFFECT-TIME | [create-spline-effect-time.hex](create-spline-effect-time.hex) | 298 | Selectors 2 and 3; complete living+spline records; effect-start u32 values `0x11223344` and `0xF1234567` |
| S026-A9-CREATE-OBJECT-TYPES | [create-object-types.hex](create-object-types.hex) | 52 | Object-type catalog bytes 0–7; empty movement and values bodies |
| S026-A9-CREATE-POSITION-TAILS | [create-position-tails.hex](create-position-tails.hex) | 96 | Native 8-word POSITION branch, overlapping HAS_POSITION, all six independent optional tails, high rotation and packed GUID bits |
| S026-A9-CREATE-STATIONARY | [create-stationary.hex](create-stationary.hex) | 34 | HAS_POSITION-only four-word body |
| S026-A9-MOVEMENT-CONDITIONALS | [movement-conditionals.hex](movement-conditionals.hex) | 187 | Selector 1 with transport/time2, pitch, fall/jump, spline elevation, nine rates and zero-node create spline |
| S026-A9-SPLINE-FACING-VARIANTS | [spline-facing-variants.hex](spline-facing-variants.hex) | 270 | FINAL_TARGET and FINAL_POINT bodies, selectors 2 and 3 |
| S026-A9-CREATE-RAW-TAILS | [create-conditional-raw-tails.hex](create-conditional-raw-tails.hex) | 44 | Bits 0x0008 and 0x0010 independently and together, plus unknown UpdateFlag bit preservation |
| S026-A9-CREATE-LIVING-PRECEDENCE | [create-living-precedence.hex](create-living-precedence.hex) | 76 | LIVING wins over simultaneously set POSITION and HAS_POSITION |
| S026-A9-SPLINE-FACING-PRIORITY | [create-spline-facing-priority.hex](create-spline-facing-priority.hex) | 129 | All three facing bits set; native FINAL_ANGLE precedence and unknown selector-bit preservation |
| S026-A9-MIXED-RECORDS | [mixed-records.hex](mixed-records.hex) | 102 | First selector-4 prefix then selectors 0, 1, 2, 3 and 5 in one counted stream |
| S026-AA-DESTROY-ALIVE | [destroy-alive.hex](destroy-alive.hex) | 9 | Full GUID; death byte zero |
| S026-AA-DESTROY-DEATH | [destroy-death.hex](destroy-death.hex) | 9 | Full GUID; death byte one |

All bodies are independently specified synthetic bytes. No oracle encoder was
used to produce expected bytes, no packet header is included, and no fixture
claims native capture/runtime coverage. The malformed boundary regression
[`S026-00A9-SC-SPLINE-NODE-COUNT-U32-MAX-TRUNCATED`](spline-node-count-u32-max-truncated.hex)
is 108 bytes and contains a valid selector-1 living prefix through a `u32::MAX`
nested node count, followed by no node data; the codec returns
`ReadError::Truncated` before allocation/iteration.
Public integration tests in `tests/spec_026.rs` independently construct writes,
compare exact lengths/bytes, exercise every selector and object type, test all
conditional bodies/tails, reject every strict positive-fixture prefix and
appended byte, and run arbitrary/structured properties. Fuzz infrastructure
remains unavailable; property tests are not fuzz assurance.