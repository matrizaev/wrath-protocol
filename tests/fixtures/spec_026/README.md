# SPEC-026 independent expected-byte fixtures

Target build 12340; complete unencrypted message bodies only. SMSG_UPDATE_OBJECT
`0x00A9` and SMSG_DESTROY_OBJECT `0x00AA` are S→C. Fixtures are synthetic
independent expected bytes, not packet captures or native runtime tests. The
[native evidence dossier](native-cases.md) records pinned source comparisons,
exact receiver paths, source conflicts, cached disassembly ranges and wire
contract decisions.

## Frozen VALUES boundaries

A9 begins with u32 LE record count. Each VALUES record is selector 0, packed
GUID, then SPEC-025 raw UpdateFields (`u8` mask-word count, that many LE u32
masks, then one LE u32 value per set bit in ascending order). No map ID or
transport boolean precedes the Wrath record sequence. Packed GUID `81 02 01`
represents `0x0100000000000002`.

| Stable ID | File | Bytes | Independent expected observation |
| --- | --- | ---: | --- |
| OBJECT-VALUES-NO-TYPE | [values-health.hex](values-health.hex) | 17 | One VALUES record; field 24=`0x11223344`; succeeds without OBJECT_FIELD_TYPE field 2 |
| OBJECT-VALUES-PARTIAL-GUID | [values-partial-guid.hex](values-partial-guid.hex) | 21 | Raw field 0 and 2 succeed; partial two-word GUID getter returns typed PartialField |

These cases preserve sparse raw deltas. Whole-object reconstruction, mandatory
type synthesis and application cache state are not codec behavior. The partial
GUID case demonstrates wire validity, not a claim that normal AzerothCore
updates mutate GUID halves independently. It reproduces pinned wow_messages'
`Missing object TYPE` rejection and the public `object_guid()` helper panic
(`called `Option::unwrap()` on a `None` value`). The production codec does not
catch or depend on that panic.

## All literal bodies

| Stable ID | File | Bytes | Branch / expected observation |
| --- | --- | ---: | --- |
| S026-A9-OUT-OF-RANGE-PREFIX | [out-of-range-prefix.hex](out-of-range-prefix.hex) | 15 | Count includes first selector-4 record; u32 GUID count 2 and two packed GUIDs |
| S026-A9-MOVEMENT-STATUS | [movement-status.hex](movement-status.hex) | 74 | Selector 1, base MovementInfo, no UpdateFlag, nine distinct rates |
| S026-A9-CREATE-SPLINE-EFFECT-TIME | [create-spline-effect-time.hex](create-spline-effect-time.hex) | 298 | Create selectors 2/3, one node, raw effect-start words `0x11223344` and `0xF1234567`, sparse field 24 |
| S026-A9-CREATE-OBJECT-TYPES | [create-object-types.hex](create-object-types.hex) | 52 | All object-type catalog bytes 0–7, empty movement/value blocks |
| S026-A9-CREATE-POSITION-TAILS | [create-position-tails.hex](create-position-tails.hex) | 96 | Native eight-word POSITION body; POSITION beats HAS_POSITION; all six optional tails, unknown object type and high raw rotation |
| S026-A9-CREATE-STATIONARY | [create-stationary.hex](create-stationary.hex) | 34 | HAS_POSITION-only Vector4 body |
| S026-A9-MOVEMENT-CONDITIONALS | [movement-conditionals.hex](movement-conditionals.hex) | 187 | Selector 1 transport/time2, pitch, fall/jump, spline elevation, nine rates and zero-node spline |
| S026-A9-SPLINE-FACING-VARIANTS | [spline-facing-variants.hex](spline-facing-variants.hex) | 270 | FINAL_TARGET and FINAL_POINT, selectors 2/3 |
| S026-A9-CREATE-RAW-TAILS | [create-conditional-raw-tails.hex](create-conditional-raw-tails.hex) | 44 | UpdateFlag bits 0x0008 and 0x0010 separately and together; unknown UpdateFlag bit retained |
| S026-A9-CREATE-LIVING-PRECEDENCE | [create-living-precedence.hex](create-living-precedence.hex) | 76 | LIVING branch beats simultaneously set POSITION and HAS_POSITION |
| S026-A9-SPLINE-FACING-PRIORITY | [create-spline-facing-priority.hex](create-spline-facing-priority.hex) | 129 | All three facing selector bits set; FINAL_ANGLE wins and raw flags remain intact |
| S026-A9-MIXED-RECORDS | [mixed-records.hex](mixed-records.hex) | 102 | First selector-4 prefix followed by selectors 0, 1, 2, 3 and 5 in one count |
| S026-AA-DESTROY-ALIVE | [destroy-alive.hex](destroy-alive.hex) | 9 | Full little-endian u64 GUID; death byte zero |
| S026-AA-DESTROY-DEATH | [destroy-death.hex](destroy-death.hex) | 9 | Full little-endian u64 GUID; nonzero death byte |

Expected bytes were specified from explicit field values and little-endian wire
rules, never by calling either oracle's encoder. Tests independently construct
public messages for read/write/length comparisons. Packed GUID values use the
shared canonical writer; destroy's nonzero boolean reader canonicalizes output
to byte `1`.

## Mandatory two-source and native review

Pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. The complete manual per-opcode,
selector, conditional branch and helper comparison is in
[native-cases.md](native-cases.md), including exact source functions and native
address ranges. Summary of controlling decisions:

- wowm and its Rust reader/writer define the A9 count, record selectors,
  packed GUIDs, sparse UpdateMask, create types, range lists and AA full-GUID /
  death-byte declaration. Reference `UpdateMask`'s mandatory field-2 shortcut
  is overridden for VALUES by AC's changed-field writer and native mask reader.
- Native handler `0x004D73A0` admits A9 and routes selector 4 only to its
  first-prefix reader; ordinary dispatch admits selectors 0–3 and 5. It rejects
  selector 4 in the ordinary loop and selectors above 5. Count includes prefix.
- Native selector 1 reads packed GUID + MovementInfo + nine rates + optional
  create spline. It has no UpdateFlag prefix or create tails. This overrides
  wowm's reused MovementBlock. AC's `BuildMovementUpdateBlock` is uncalled in
  the pinned checkout and is not an exercised selector-1 sender.
- Create selector 2/3 body precedence is LIVING, else POSITION, else
  HAS_POSITION; optional tails follow independent bit tests in order 0x0008,
  0x0010, 0x0004, 0x0002, 0x0080, 0x0200. Native and AC agree on those byte
  layouts; disputed 0x0008/0x0010 semantic names remain raw bit-position names.
- POSITION body width conflicts: wowm declares packed GUID + Vector3 + Vector4
  (28 bytes after GUID), but native `0x004D3890` reads packed GUID + eight
  four-byte float words (32 bytes); exercised AC `Object::BuildMovementUpdate`
  writes the same eight-word sequence from `BuildCreateUpdateBlockForPlayer`.
  Native overrides the shorter wowm declaration. `S026-A9-CREATE-POSITION-TAILS`
  freezes all eight words.
- Create spline has native-facing precedence FINAL_ANGLE, FINAL_TARGET,
  FINAL_POINT; it carries a u32 node count/full Vector3 nodes, mode and final
  destination. Native and AC `PacketBuilder::WriteCreate` use integer effect
  start time; this overrides wowm's f32 declaration. Raw `0x11223344` and
  high-bit `0xF1234567` fixture words guard against numeric float conversion.
- Native `0x00AA` reader consumes full u64 LE GUID and u8; its branch treats
  zero as false and all nonzero values as true. AC writer emits canonical 0/1.

The retained, identity-verified static-client cache was reused; no new disassembly
or extraction was needed. Cache checksum, exact receiver paths, reader ranges,
source methods, fixture IDs, decisions and limitations are documented in the
dossier. No executable run or capture claim is made.

## Public tests and limitations

`tests/spec_026.rs` exercises all selectors (including first-only selector 4),
all eight object kinds, both create selectors, native branch precedence,
independent and combined masks/tails, every selector-1 MovementInfo conditional,
all spline-facing variants/priority, sparse raw fields, both destruction values,
every strict positive-fixture prefix, appended trailing bytes, count/selector
errors, the `u32::MAX` nested spline-node boundary, arbitrary byte inputs, and
structured packed-GUID/destruction properties. Malformed fixture
[`S026-00A9-SC-SPLINE-NODE-COUNT-U32-MAX-TRUNCATED`](spline-node-count-u32-max-truncated.hex)
is 108 bytes; decoder must return typed truncation before allocation or
iteration. Every positive fixture body has
read and independently constructed write checks where its shape is constructible
through public API, plus exact encoded-size checks.

Codec has no socket, application cache or compressed-envelope ownership; SPEC-013
continues to own compression and calls the A9 body codec at its child boundary.
Property tests are not fuzz assurance. Fuzz infrastructure and hosted CI remain
unavailable; local gate results are recorded in `docs/bootstrap.md`.
