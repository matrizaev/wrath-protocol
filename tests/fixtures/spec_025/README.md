# SPEC-025 update-mask core research fixtures

Build **12340**, S→C update-values subrecord of SMSG_UPDATE_OBJECT 00A9;
**not** complete world bodies/frames. These synthetic literals freeze the raw
mask core. No original capture or implemented local codec coverage is claimed.
All 324 named accessor groups still need their separate index/span review.

## Reviewed core layout

| Offset | Field | Boundary |
| --- | --- | --- |
| 0 | mask-word count u8, N | 0..255 |
| 1 | N little-endian u32 mask words | 4*N bytes |
| 1+4*N | one raw LE u32 value per set bit | ascending word, then bit; K=total popcount |

Exact subrecord length **1+4*N+4*K**. Maximum K=8160, maximum length=33661.
A zero count is a one-byte subrecord, not an empty payload. Index range is
0..8159. These format bounds do not prove native emission of every unnamed
field or object-type compatibility. No current named END cap belongs in raw
storage. Native selection/visibility of fields is not codec policy.

Zero mask padding carries no present values; canonical write trims trailing
zero words. It does not remove leading zero words before a later present field.
Present value zero must survive. Multiword presence may be partial: raw decode
succeeds; a named whole-field getter returns `PartialField`, never panic or
invented missing words. Setting whole fields reserves/validates all changes
before committing; scalar overwrite is last-write-wins.

## Independent literals

| Stable ID | File | Bytes | Expected raw entries / failure |
| --- | --- | ---: | --- |
| MASK-EMPTY | [empty.hex](empty.hex) | 1 | no entries, canonical count 0 |
| MASK-SPARSE | [sparse.hex](sparse.hex) | 13 | 0→11223344, 7→55667788 |
| MASK-CROSS-WORDS | [cross-words.hex](cross-words.hex) | 29 | 31→11223344, 32→55667788, 63→99AABBCC, 64→DDEEFF00 |
| MASK-PRESENT-ZERO | [present-zero.hex](present-zero.hex) | 9 | index 7 present with value 0; not empty |
| MASK-PADDED | [padded.hex](padded.hex) | 17 | same entries as MASK-SPARSE; canonical write equals sparse.hex, 13 bytes |
| MASK-GUID-FULL | [guid-full.hex](guid-full.hex) | 13 | indices 0/1→11223344/55667788; full GUID 5566778811223344 |
| MASK-GUID-PARTIAL | [guid-partial.hex](guid-partial.hex) | 9 | index 0 only; valid raw core; whole OBJECT_FIELD_GUID getter returns PartialField |
| MASK-HEALTH | [health.hex](health.hex) | 9 | index 24→11223344; no OBJECT_FIELD_TYPE index 2 |
| MASK-MAX-INDEX | [max-index.hex](max-index.hex) | 1025 | count FF; words 0..253 zero; word254=80000000; index8159→89ABCDEF |
| MASK-SHORT-WORDS | [mask-short.hex](mask-short.hex) | 5 | N=2; only first mask word present; missing four mask bytes at offset5 |
| MASK-SHORT-VALUES | [value-short.hex](value-short.hex) | 9 | mask bits0/7; only first value present; missing four value bytes at offset9 |
| MASK-TRAILING | [trailing.hex](trailing.hex) | 14 | complete core consumed13; complete decoder rejects one trailing FF byte |

Every strict prefix of reviewed positive subrecords is truncated. Appending any
byte is trailing data for complete `decode_values`; enclosing object-block
readers stop after exactly this subrecord, then continue with the next block.
All mask/value feasibility is checked before storage reservation or iteration.
Allocation exhaustion is not malformed-byte classification. Decoder failure
changes no caller input/output state; setters preserve prior storage on failure.

Future public tests independently build each entry set for WRITE expectations;
never compute expected literals using an oracle encoder. Additional frozen
structured boundaries: 255 mask words all FFFFFFFF plus 8160 explicitly present
zero words gives **33661** bytes; strict prefixes truncate. FieldIndex 8160 and
larger are constructor failures, not a fabricated u8 count 256 wire encoding.
Test index255*32−1, adjacent insertion/removal, inherited endpoints, packed
subword neighbors, partial low-only/high-only GUIDs and every named group.
These obligations are not satisfied by storing representative literals here.

## Two-source core comparison

Mandatory pins:

- wow_messages **c649e09477528a36472f8c05baff60c0fc7db4d6**.
  `wow_world_messages/src/helper/update_mask_common/inners.rs::read_inner`
  reads N u32 masks and then ascending set-bit values (223–243); its
  `write_into_vec` writes count/masks then ascending map values (199–221).
  `update_mask_size` (4–13) agrees with 1+4*N+4*K. Read the full helper,
  Wrath `update_mask/mod.rs`, and common `update_mask!` dispatch macro.
- AzerothCore **015976f5298ad374c4e6f8a8d22665946cb4ec32**.
  `src/server/game/Entities/Object/Object.cpp::Object::BuildValuesUpdate`
  (490–515) selects arbitrary changed indices, appends their raw u32 values in
  ascending order, writes u8 mask-block count, then masks and values.
  `Updates/UpdateMask.h::AppendToPacket` (49–60) writes LE u32 masks;
  `SetCount` (65–74) rounds field count up to 32-bit words and clears padding.
  ByteBuffer's integral writer retains little-endian scalar words. AC emits
  object-size padded masks; it does not canonical-trim them.

Core count/order/word layout agrees. Do not copy reference's unchecked narrowing,
indexing/allocation, dirty-mask/session ownership or its typed-wrapper mistakes:

1. `update_mask_common/mod.rs::update_mask!::UpdateMask::read` requires a present
   index2 OBJECT_FIELD_TYPE, even for VALUES deltas. AC only sends changed or
   explicitly notified fields; it does not require type in every delta.
2. `inners.rs::get_guid:74–79` unwraps upper word when lower exists, panicking on
   a valid raw partial field. A missing lower with present upper instead returns
   None, silently losing the partial-presence distinction.

Complete VALUES regression bodies are owned by
[SPEC-026](../spec_026/README.md). Named catalog rows/inheritance/accessor types
are **not** certified by this core comparison; do not mark SPEC-025 ready.

Derivation: manually selected field indices/values; mask octets formed from
specified bit positions, no encoder used. max-index.hex expands the independent
literal pattern FF + 1016 zero octets + `00 00 00 80 ef cd ab 89`; one-time
external formatting is not a retained generator or normal test prerequisite.
