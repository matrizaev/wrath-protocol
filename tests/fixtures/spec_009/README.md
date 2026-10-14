# SPEC-009: reviewed shared primitive literals

Build **12340**. Shared primitive subrecords, **no opcode/header**, applicable in either direction when selected by containing field. Every row is independent synthetic input; no capture, oracle encoder or native execution. [Two-source/native evidence](../../../docs/evidence/wire-primitives-12340.md) fixes boundaries, sources/revisions/functions and corrected helpers.

| Stable ID | File | Bytes | Expected fields/error/canonical form |
| --- | --- | ---: | --- |
| P009-GUID-ZERO | [guid-zero.hex](guid-zero.hex) | 1 | packed Guid0; canonical00;1 byte |
| P009-GUID-HIGH | [guid-high.hex](guid-high.hex) | 2 | packed Guid0100000000000000; canonical same;2 |
| P009-GUID-MIXED | [guid-mixed.hex](guid-mixed.hex) | 3 | packed Guid0100000000000008; canonical same;3 |
| P009-GUID-FULL | [guid-full.hex](guid-full.hex) | 9 | packed Guid0807060504030201; canonical same;9 |
| P009-GUID-PRESENT-ZERO | [guid-present-zero.hex](guid-present-zero.hex) | 2 | packed Guid0; accepts selected zero; canonical00, length1 |
| P009-GUID-HIGH-PRESENT-ZERO | [guid-high-present-zero.hex](guid-high-present-zero.hex) | 3 | packed Guid0100000000000000; canonical80 01, length2 |
| P009-GUID-SHORT | [guid-short.hex](guid-short.hex) | 1 | packed high-byte selected but absent; Truncated offset1 needed1 remaining0 |
| P009-GUID-TRAILING | [guid-trailing.hex](guid-trailing.hex) | 2 | packed zero then extraFF; TrailingBytes offset1 remaining1 |
| P009-GUID-FULL-LE | [guid-full-le.hex](guid-full-le.hex) | 8 | full GUID0807060504030201, exact8, not packed |
| P009-F32-POSITIVE-ZERO | [f32-positive-zero.hex](f32-positive-zero.hex) | 4 | F32Bits00000000 |
| P009-F32-NEGATIVE-ZERO | [f32-negative-zero.hex](f32-negative-zero.hex) | 4 | F32Bits80000000, distinct bitwise from positivezero |
| P009-F32-POSITIVE-INF | [f32-positive-inf.hex](f32-positive-inf.hex) | 4 | F32Bits7F800000 |
| P009-F32-NEGATIVE-INF | [f32-negative-inf.hex](f32-negative-inf.hex) | 4 | F32BitsFF800000 |
| P009-F32-QNAN | [f32-qnan.hex](f32-qnan.hex) | 4 | F32Bits7FC12345; preserve payload |
| P009-F32-SNAN | [f32-snan.hex](f32-snan.hex) | 4 | F32Bits7F800001; no float arithmetic/canonicalization |
| P009-U48-ZERO | [u48-zero.hex](u48-zero.hex) | 6 | U48=0; exact6 |
| P009-U48-MAX | [u48-max.hex](u48-max.hex) | 6 | U48=0000FFFFFFFFFFFF; exact6; 1<<48 constructor rejects |
| P009-U48-MIXED | [u48-mixed.hex](u48-mixed.hex) | 6 | U48=0000060504030201; little-endian, low32=04030201/extra16=0605 |
| P009-CSTR-EMPTY | [cstr-empty.hex](cstr-empty.hex) | 1 | WireCString raw empty; stored0 bytes, encoded1 |
| P009-CSTR-BINARY | [cstr-binary.hex](cstr-binary.hex) | 3 | WireCString stored FF41; no UTF8 requirement |
| P009-CSTR-MISSING | [cstr-missing.hex](cstr-missing.hex) | 2 | WireCString MissingTerminator; not successful unterminated byte vector |
| P009-CSTR-TRAILING | [cstr-trailing.hex](cstr-trailing.hex) | 2 | WireCString empty then extraFF; TrailingBytes offset1 remaining1 |
| P009-SIZED-EMPTY | [sized-empty.hex](sized-empty.hex) | 5 | WireSizedNul storedempty; u32 length1 includes final00; complete5 |
| P009-SIZED-BINARY | [sized-binary.hex](sized-binary.hex) | 8 | WireSizedNul stored4100FF; interiorNUL preserved; count4; complete8 |
| P009-SIZED-ZERO | [sized-zero.hex](sized-zero.hex) | 4 | InvalidSizedNulLength actual0 before subtraction/allocation |
| P009-SIZED-SHORT | [sized-short.hex](sized-short.hex) | 5 | Truncated offset4 needed3 remaining1; before allocation |
| P009-SIZED-HUGE | [sized-huge.hex](sized-huge.hex) | 4 | 64-bit host: Truncated offset4 needed4294967295 remaining0; 32-bit host: checked region LengthOverflow; neither allocates |
| P009-SIZED-BAD-END | [sized-bad-end.hex](sized-bad-end.hex) | 5 | InvalidTerminator offset4 actual1; not Bool(true) |
| P009-SIZED-TRAILING | [sized-trailing.hex](sized-trailing.hex) | 6 | TrailingBytes offset5 remaining1 |
| P009-CALENDAR-ZERO | [calendar-zero.hex](calendar-zero.hex) | 4 | PackedCalendarTime0; all seven component accessors Some(0); highbit0 |
| P009-CALENDAR-UNSPECIFIED | [calendar-unspecified.hex](calendar-unspecified.hex) | 4 | PackedCalendarTimeFFFFFFFF; seven components None; bit31 preserved1 |
| P009-CALENDAR-HIGH-BIT | [calendar-high-bit.hex](calendar-high-bit.hex) | 4 | bits80000000; components Some(0), bit31 preserved; not year128 |
| P009-CALENDAR-UNKNOWN-NONE | [calendar-unknown-none.hex](calendar-unknown-none.hex) | 4 | bits60000000; unnamed two-bit component None, year Some(0); not year96 |
| P009-CALENDAR-LIVE | [calendar-live.hex](calendar-live.hex) | 4 | bits1673320A; min10/hour8/weekday6/day12/month7/year22/unknown0; rawday index, not hostdate |
| P009-VECTOR2 | [vector2.hex](vector2.hex) | 8 | Vector2 x3F800000/yC000000; exact8 |
| P009-VECTOR3 | [vector3.hex](vector3.hex) | 12 | Vector3 x80000000/y7FC12345/z7F800000; exact12; preserve signedzero/NaN/Inf |
| P009-VECTOR4 | [vector4.hex](vector4.hex) | 16 | Vector4 x1/y2/z3/orientation4 via bits3F800000/40000000/40400000/40800000; exact16 |
| P009-PACKED-VECTOR-SIGNED | [packed-vector-signed.hex](packed-vector-signed.hex) | 4 | PackedVector3 bits800037FF; units(-1,6,-512); quarter-units(-.25,1.5,-128); not absolute spline coordinates |
| P009-ROTATION-ZERO | [rotation-zero.hex](rotation-zero.hex) | 8 | PackedRotation bits0; x/y/z raw masks0; exact8; no quaternion conversion |
| P009-ROTATION-MAX | [rotation-max.hex](rotation-max.hex) | 8 | PackedRotation bitsFFFFFFFFFFFFFFFF; x_bits3FFFFF,y_bits1FFFFF,z_bits1FFFFF; not rejected as non-unit quaternion |
| P009-CALENDAR-MINUTE-NONE | [calendar-minute-none.hex](calendar-minute-none.hex) | 4 | Calendar bits0000003F; only minute component None; other components Some(0); preserved exactly |
| P009-CALENDAR-HOUR-NONE | [calendar-hour-none.hex](calendar-hour-none.hex) | 4 | Calendar bits000007C0; only hour component None; other components Some(0); preserved exactly |
| P009-CALENDAR-WEEKDAY-NONE | [calendar-weekday-none.hex](calendar-weekday-none.hex) | 4 | Calendar bits00003800; only weekday component None; other components Some(0); preserved exactly |
| P009-CALENDAR-DAY-NONE | [calendar-day-none.hex](calendar-day-none.hex) | 4 | Calendar bits000FC000; only day component None; other components Some(0); preserved exactly |
| P009-CALENDAR-MONTH-NONE | [calendar-month-none.hex](calendar-month-none.hex) | 4 | Calendar bits00F00000; only month component None; other components Some(0); preserved exactly |
| P009-CALENDAR-YEAR-NONE | [calendar-year-none.hex](calendar-year-none.hex) | 4 | Calendar bits1F000000; only year component None; other components Some(0); preserved exactly |
| P009-PACKED-VECTOR-MIN | [packed-vector-min.hex](packed-vector-min.hex) | 4 | PackedVector3 bits80200400; exact signed units(-1024, -1024, -512); from_quantized checked boundary; max-plus-one per component rejects before masking |
| P009-PACKED-VECTOR-MAX | [packed-vector-max.hex](packed-vector-max.hex) | 4 | PackedVector3 bits7FDFFBFF; exact signed units(1023, 1023, 511); from_quantized checked boundary; max-plus-one per component rejects before masking |
| P009-ROTATION-COMPONENTS | [rotation-components.hex](rotation-components.hex) | 8 | PackedRotation bits20000300000C0000; x_bits080000/y_bits180000/z_bits0C0000. AC writer components(.25,-.5,.75), w>=0; decoding exposes masks only |

Accepted cases require READ, independently constructed WRITE and exact LENGTH. Packed present-zero inputs have separately specified canonical output, not universal byte equality. Fixed layout strict prefixes truncate; CString prefixes before NUL return MissingTerminator; exact complete decoders reject trailing. Exhaust all256 GUID masks with independently assigned octets, and all calendar field masks/sentinels/highbit. Constructor overflow/component max-plus-one cases use values, not impossible wider wire count bytes. Arbitrary/structured bytes must not panic; string lengths bounded before reserve/loop. No generic NamedGuid/Bool coercion or collection parser is authorized by this corpus.

SPEC-009 public codecs and integration tests now consume all49 saved literals.
Valid fixtures have independent READ, WRITE and LENGTH expectations; malformed
cases cover typed errors, exact boundaries and truncation. Arbitrary/structured
properties supplement literals. Fuzz infrastructure remains absent; these tests
do not claim fuzz assurance.
