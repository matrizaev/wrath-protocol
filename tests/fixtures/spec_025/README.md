# SPEC-025 update-field fixtures

Build **12340**, S→C update-values subrecord of SMSG_UPDATE_OBJECT 00A9;
**not** complete world bodies/frames. Independent synthetic literals cover raw
mask behavior and packed-word byte order. No original packet capture is claimed.
The public API now provides getters/setters for all 324 WIRE-TYPES groups across
eight families; the [source/native review](source-review.md) records exact
catalog comparisons and limits. Record fixtures freeze independently selected
visible-item and skill-info component words. Named getters reinterpret words
losslessly and do not replace raw sparse storage.

## Reviewed core layout

| Offset | Field | Boundary |
| --- | --- | --- |
| 0 | mask-word count u8, N | 0..42 (native rejects 43+) |
| 1 | N little-endian u32 mask words | 4*N bytes |
| 1+4*N | one raw LE u32 value per set bit | ascending word, then bit; K=total popcount, at most 1344 |

Exact subrecord length **1+4*N+4*K**. Maximum mask-representable length is
**5545** bytes. A zero count is a one-byte subrecord, not an empty payload. Raw
indices are 0..1343. AzerothCore's field catalog ends at index 1325; native
object-specific scan bounds remain caller context, and raw storage preserves
the upper 18 mask positions without claiming native application. Zero-padded
masks are accepted through N=42.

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
| MASK-MAX-INDEX | [max-index.hex](max-index.hex) | 173 | count 2A; words 0..40 zero; word41=80000000; index1343→89ABCDEF |
| MASK-MAX-COUNT | [max-count.hex](max-count.hex) | 5545 | count 2A; all 42 masks FFFFFFFF; indices 0..1343 carry A0000000+index |
| MASK-OVER-MAX-COUNT | [mask-over-max-count.hex](mask-over-max-count.hex) | 1 | count 2B; rejected before masks are read |
| MASK-SHORT-WORDS | [mask-short.hex](mask-short.hex) | 5 | N=2; only first mask word present; missing four mask bytes at offset5 |
| MASK-SHORT-VALUES | [value-short.hex](value-short.hex) | 9 | mask bits0/7; only first value present; missing four value bytes at offset9 |
| MASK-TRAILING | [trailing.hex](trailing.hex) | 14 | complete core consumed13; complete decoder rejects one trailing FF byte |
| MASK-PACKED-NEIGHBOR | [packed-neighbor.hex](packed-neighbor.hex) | 13 | indices24/25 pack two u16 values then neighboring raw i32 without changing either word |
| MASK-VISIBLE-ITEM | [visible-item.hex](visible-item.hex) | 45 | indices283/284 encode entry ID followed by low/high u16 enchantments |
| MASK-SKILL-INFO | [skill-info.hex](skill-info.hex) | 93 | indices636..638 encode skill/step, minimum/maximum, permanent/temporary bonus u16 pairs |

Every strict prefix of the representative sparse and cross-word subrecords is
truncated. The dedicated maximum/count fixtures cover full mask/value extent
and count 43. Appending any byte is trailing data for complete
`decode_values`; enclosing object-block readers stop after exactly this
subrecord, then continue with the next block.
All mask/value feasibility is checked before storage reservation or iteration.
Allocation exhaustion is not malformed-byte classification. Decoder failure
changes no caller input/output state; setters preserve prior storage on failure.

Public tests independently construct WRITE expectations; they never use an
oracle encoder. Structured boundary obligations include all 1,344 mask-representable indices
present at once (**5545** bytes), mask count 42 accepted and 43 rejected,
FieldIndex 1344 rejection, strict prefixes,
insertion/removal, inherited endpoints, packed subword neighbors, partial GUIDs
and family-array maximum/max-plus-one.
Current tests cover representative family boundaries, both record layouts,
packed-neighbor exact bytes and arbitrary raw inputs; this does not claim every
named getter has an individually enumerated fixture. Decoder fuzz infrastructure
and reproducible smoke command remain unavailable; arbitrary-input tests are
not fuzz assurance.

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

The generic count/order/word layout agrees; native build-12340 applies stricter
count/index bounds than wow_messages' generic helper. Local implementation and
twelve public integration tests cover raw mechanics and representative
named-family behavior.
All 324 catalog groups have public named getter/setter pairs; the views preserve
unknown indices and raw words. Do not copy reference's unchecked narrowing,
indexing/allocation, dirty-mask/session ownership or its typed-wrapper mistakes:

1. `update_mask_common/mod.rs::update_mask!::UpdateMask::read` requires a present
   index2 OBJECT_FIELD_TYPE, even for VALUES deltas. AC only sends changed or
   explicitly notified fields; it does not require type in every delta.
2. `inners.rs::get_guid:74–79` unwraps upper word when lower exists, panicking on
   a valid raw partial field. A missing lower with present upper instead returns
   None, silently losing the partial-presence distinction.

Complete VALUES regression bodies are owned by
[SPEC-026](../spec_026/README.md). Catalog offsets/spans and accessor component
layouts are reviewed separately in [source/native review](source-review.md);
the native parser trace proves mask count and scan bounds, not application
semantics or field-specific client behavior.

Derivation: manually selected field indices/values; mask octets formed from
the documented bit positions, no protocol encoder used. `max-count.hex` uses
42 all-one masks and explicit LE values `A0000000+index`; `max-index.hex` uses
the sole bit at index1343. These are
committed literals; no formatter is a normal test prerequisite.
