# SPEC-026: Object updates and destruction

Status: implemented and archived. Complete source/native review; no unresolved
wire-contract row remains.

Prerequisite: [SPEC-025](SPEC-025-update-field-catalog-and-masks.md).
Implementation order remains numeric; [SPEC-027](./SPEC-027-gameobject-interactions.md)
was next in sequence and is archived here.

## Scope and ownership

Implement every admitted direction owned by this feature. These two messages are
server-to-client only; no client-to-server body is evidenced or added.

| Opcode | Message | Direction | Implemented body |
| --- | --- | --- | --- |
| `0x00A9` | `SMSG_UPDATE_OBJECT` | S→C | [`SmsgUpdateObject`](../../src/world/messages/object_update/mod.rs), all selectors 0–5 and nested records |
| `0x00AA` | `SMSG_DESTROY_OBJECT` | S→C | [`SmsgDestroyObject`](../../src/world/messages/object_update/mod.rs), full GUID and death octet |

The codec owns wire values, byte layouts, typed errors and checked size/count
behavior. It excludes sockets, world headers, session state, compression,
application models, object caches, authorization and gameplay policy. SPEC-013
owns compressed envelopes; callers can pass its inflated A9 body to
`SmsgUpdateObject::decode_body`.

## Wire contract

All scalar values are little-endian. Complete body decoders reject trailing
bytes. Packed GUIDs decode to shared semantic `Guid` values and encode in shared
canonical packed form; selected zero octets may therefore canonicalize on write.
Raw float words use `F32Bits` where represented as floats. Unknown object types,
flags and sparse field values are retained.

### `SMSG_UPDATE_OBJECT` (`0x00A9`)

The body starts with a u32 record count. Each record starts with one u8 selector;
the count includes the record selector and includes an optional first
`OUT_OF_RANGE_OBJECTS` prefix. No old-build map or transport byte precedes it.
Minimum count feasibility (one selector byte per record) is checked against
remaining input before reserving the record vector. Nested lists and masks check
remaining-byte feasibility before allocation/iteration. The count is a u32
wire value; no arbitrary application cap is imposed.

| Selector | Record body after selector |
| ---: | --- |
| 0 `VALUES` | packed object GUID, raw sparse `UpdateFields` |
| 1 `MOVEMENT` | packed mover GUID, complete `MovementInfo`, nine ordered f32-bit rates, optional create-spline state when primary `SPLINE_ENABLED` is set |
| 2 `CREATE_OBJECT` | packed GUID, raw object-type u8, create `MovementBlock`, raw sparse `UpdateFields` |
| 3 `CREATE_OBJECT2` | same body fields as selector 2; selector remains distinct |
| 4 `OUT_OF_RANGE_OBJECTS` | u32 GUID count, then that many packed GUIDs; only legal at index zero |
| 5 `NEAR_OBJECTS` | u32 GUID count, then that many packed GUIDs; legal in ordinary sequence |

Selector 4 is dispatched as an optional first-only prefix. It is not accepted in
the ordinary record loop; selectors above 5 return
`ObjectUpdateError::UnknownUpdateType`. A selector-4 list is included in the
outer record count. Zero counts are structurally supported. Unknown values are
not reinterpreted or silently skipped.

`VALUES` has no mandatory `OBJECT_FIELD_TYPE` word and does not reconstruct a
whole object. `UpdateFields` retains raw sparse words, including valid partial
multiword values; named typed getters return their documented errors for partial
fields. This applies SPEC-025's raw mask contract without adding application
eligibility checks.

Selector 1 is not a create `MovementBlock`: native reads packed GUID +
`MovementInfo` + nine rates and optional create-spline data. It has no u16
`UpdateFlag` prefix and no create tails. The nine rate slots, in order, are
walk, run, run-back, swim, swim-back, flight, flight-back, turn rate and pitch
rate. `MovementInfo` retains its primary u32/extra u16 masks and all conditional
transport, pitch, fall, jump and elevation fields under SPEC-018.

Selectors 2/3 movement blocks begin with raw u16 `UpdateFlag`. Primary body
precedence is independent bit testing in this order:

1. `LIVING` (`0x0020`): `MovementInfo`, nine rates and optional create spline.
2. Else `POSITION` (`0x0100`): packed transport GUID and eight raw f32 words:
   position XYZ, transport-offset XYZ, orientation, additional orientation.
   This is 32 bytes after the packed GUID.
3. Else `HAS_POSITION` (`0x0040`): four raw position/orientation words (16 bytes).
4. Otherwise, no primary body.

Native build-12340 and AzerothCore's exercised create writer establish the
32-byte POSITION body. Pinned wowm declares only `Vector3d + Vector4d` after the
GUID (28 bytes); native reader `0x004D3890` reads eight four-byte floats, so the
native contract overrides that declaration. The final orientation word is
lossless; the codec does not impose corpse policy.

After the selected primary body, independent tail predicates are read/written
in native order:

| UpdateFlag | Tail |
| ---: | --- |
| `0x0008` | one raw u32 word |
| `0x0010` | one raw u32 word |
| `0x0004` | one packed attacking-target GUID |
| `0x0002` | one raw u32 transport-progress word |
| `0x0080` | vehicle ID u32, orientation f32-bit word |
| `0x0200` | raw packed-world-rotation u64 |

Bits `0x0008` and `0x0010` retain raw bit-position names. Source labels conflict
and do not support assigning those values semantic GUID halves. All unknown
`UpdateFlag` bits remain in the raw mask. Public constructors validate that
selected bodies/tails agree with flags; invalid states cannot be serialized via
the validated message types.

Create-spline state is separate from SPEC-021 monster movement. Wire order:
u32 spline flags; one facing payload selected by precedence `FINAL_ANGLE`
(`0x0002_0000`, four bytes), else `FINAL_TARGET` (`0x0001_0000`, full u64
GUID), else `FINAL_POINT` (`0x0000_8000`, Vector3); time-passed u32, duration
u32, ID u32, three raw f32 words (duration modifiers and vertical acceleration),
effect-start u32 bits, u32 node count, that many full Vector3 nodes, mode u8,
and mandatory final Vector3. Its encoded length is `49 + facing_bytes +
12 * node_count`, checked before output. Node count is checked against remaining
bytes including the mandatory 13-byte mode/final-destination suffix before
reservation. The effect-start value stays a raw u32; it is not converted to a
float or restricted to nonnegative values.

### `SMSG_DESTROY_OBJECT` (`0x00AA`)

Exact body: full u64 little-endian GUID followed by one death octet (nine bytes).
Native treats zero as false and every nonzero octet as true. Encoding emits
canonical `0` or `1`.

## API, errors and failure effects

Public values are in `world::messages::object_update`: `SmsgUpdateObject`,
`UpdateRecord`, `MovementBlock`, `MovementBlockBody`, `MovementRates`,
`CreateSpline`, `LivingMovement`, `SmsgDestroyObject` and `ObjectUpdateError`.
Complete body methods expose no reader/writer internals. `encoded_body_len`
methods report checked exact lengths; record/list counts are derived from owned
values and checked with `TryFrom` before writing.

All decoder state and allocations remain local until successful return. Failed
decodes expose no partial message. Encoders write into fresh, exactly sized
owned buffers; returned errors expose no partial bytes. Nested wire-controlled
vectors use `try_reserve_exact`; sizes and products use checked arithmetic.
Failures are typed as read/trailing, write/size/allocation, primitive,
MovementInfo, UpdateFields, unknown-selector, first-only-prefix or constructor
invariant errors. The output buffer and caller state remain unchanged on
returned encode failure. Accepted dependency panic cases do not apply to this
codec; no panic recovery is claimed.

Implementation reuses shared `Reader`, `Writer`, packed/full `Guid`, vectors,
`MovementInfo` and SPEC-025 `UpdateFields`. No dependency, generated source,
feature-local parser, socket API or application adapter was added. Production lint policy and forbidden-construct guards are unchanged; no lint
exceptions or policy changes were needed.

## Two-source/native evidence and decisions

Pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. The identity-verified build-12340
native cache and manual receiver review are recorded in the
[independent fixture dossier](../../tests/fixtures/spec_026/native-cases.md).
The cached client SHA-256 is
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; the
`.text` listing checksum is `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
No new acquisition was needed; no client execution or packet capture is claimed.

Reviewed sources and operational paths:

- wow_messages declarations in `wow_message_parser/wowm/world/gameobject/`
  (`smsg_update_object_3_3_5.wowm`, `smsg_destroy_object.wowm`), Rust
  `wow_world_messages/src/world/wrath/{smsg_update_object,object,
  movement_block,smsg_destroy_object}.rs`, shared update-mask helpers and
  attached tests.
- AzerothCore `UpdateData::BuildPacket`; `Object::BuildCreateUpdateBlockForPlayer`,
  `Object::BuildMovementUpdate`, `Object::BuildValuesUpdateBlockForPlayer`,
  `Object::BuildValuesUpdate` and `Object::DestroyForPlayer`; plus
  `Movement::PacketBuilder::WriteCreate`. `Object::BuildMovementUpdateBlock`
  has no in-checkout caller and is not treated as an exercised selector-1
  sender. `BuildMovementUpdate` is reached from the create-block writer.
- Native `ClntObjMgrInitialize` (`0x004D76E0`) registers A9 to
  `ObjectUpdateHandler` (`0x004D73A0`), and AA to `OnObjectDestroy`
  (`0x004D7610`). A9 ordinary dispatch is `0x004D7050`; selector 1 calls
  movement readers `0x004F5050`/`0x004F4CA0`; create selectors call
  `0x004D6C00`/`0x004D3890`; spline reader is `0x004F4B50`; destroy reads u64/u8.
  The [dossier](../../tests/fixtures/spec_026/native-cases.md) records exact
  branch ranges and helper behavior.

Resolved corrections: ORACLE-025 keeps VALUES raw without mandatory field 2;
partial GUIDs remain valid raw masks. ORACLE-026-MOVEMENT-RECORD rejects the
source's selector-1 UpdateFlag reuse. ORACLE-026-POSITION uses native's 8-word
body over wowm's 7-word declaration, matching AC's create writer.
ORACLE-026-EFFECT-TIME retains integer timing bits instead of the wowm f32
candidate. The native ordinary loop allows selectors 0–3 and 5; selector 4 is
first-only and selectors above 5 are rejected. AA's byte is nonzero-boolean,
not a closed 0/1 input enum. Both owned opcode rows have resolved S→C direction;
neither is catalog-only.

## Independent fixtures, tests and verification

Sixteen literal synthetic bodies are indexed by stable ID, exact byte length,
expected public observation and derivation in
[tests/fixtures/spec_026/README.md](../../tests/fixtures/spec_026/README.md).
Fixtures include every selector, all object types 0–7, the first-only range
prefix, mixed selectors, sparse/partial fields, nine unequal rate words,
every `MovementInfo` conditional, all spline facing forms and precedence,
create POSITION's eight words, independent/combined optional tails, unknown
flags/types, and both destruction values.

`tests/spec_026.rs` has 20 tests: independent read/write/size observations,
every strict fixture prefix and appended trailing byte, malformed count/selector
and second-prefix cases, arbitrary input tests, and structured packed-GUID and
destroy properties. The malformed boundary fixture
[`S026-00A9-SC-SPLINE-NODE-COUNT-U32-MAX-TRUNCATED`](../../tests/fixtures/spec_026/spline-node-count-u32-max-truncated.hex)
is a 108-byte nested selector-1 input with a `u32::MAX` spline-node count and no
node region; it must return typed truncation before reservation or iteration.
Exact expected
bytes are independent of oracle encoders. These properties do not establish fuzz
assurance; approved fuzz infrastructure is unavailable. Hosted CI has not run.

Local verification: `cargo +nightly fmt --all --check`,
`cargo clippy --all-targets --all-features -- -D warnings`,
`cargo test --all-features`, warning-denied rustdoc and `make check` results are
recorded in [bootstrap](../../docs/bootstrap.md). No implementation check is
claimed green unless recorded there.
