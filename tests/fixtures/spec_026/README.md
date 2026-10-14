# SPEC-026 VALUES regression research fixtures

Build **12340**, S→C SMSG_UPDATE_OBJECT **00A9**, complete **unencrypted body**;
no world header. Synthetic independent bytes, not captures/native test coverage.
Only VALUES layout is reviewed here; movement/create/spline/list branches and
all broader SPEC-026 obligations remain unfinished.

## Frozen VALUES boundary

u32 LE block count, then each VALUES block: type u8=0, packed GUID, raw
[SPEC-025 mask core](../spec_025/README.md). No map ID or transport boolean in
this Wrath enclosing prefix. Packed GUID `81 02 01` is 0100000000000002.

| Stable ID | File | Bytes | Fields / public regression expectation |
| --- | --- | ---: | --- |
| OBJECT-VALUES-NO-TYPE | [values-health.hex](values-health.hex) | 17 | count1, VALUES, GUID0100000000000002, mask01/01000000, field24→11223344; succeeds without field2 type |
| OBJECT-VALUES-PARTIAL-GUID | [values-partial-guid.hex](values-partial-guid.hex) | 21 | count1, VALUES, same GUID; mask01/00000005; field0→11223344, field2→3 (OBJECT\|ITEM); raw decode succeeds, complete GUID getter reports PartialField |

For first body, offsets: count0..4, selector4, packed GUID5..8,
mask count8, mask word9..13, value13..17. Second body adds second value17..21;
it does not add an upper GUID word. Whole-field absence, complete presence and
partial presence are distinct. Never classify a structurally valid partial
value mask as an invalid full-object model.

All strict body prefixes truncate; any appended byte is trailing data in a
complete body decoder. For multiple-block tests, read exactly each nested
mask's popcount values, then next selector; do not consume remainder wholesale.
Feasibility before allocation/loops; no field-type guessing, stateful object
cache, or invented missing field2 belongs in this standalone wire codec.
Writer tests build these raw fields independently and compare literal body
bytes/lengths. Outer complete frame sizes would be body+2; framing is not owned
here. No decoder or public codec test is implemented yet.

## Mandatory source review and decisions

Pins: wow_messages **c649e09477528a36472f8c05baff60c0fc7db4d6**,
AzerothCore **015976f5298ad374c4e6f8a8d22665946cb4ec32**.

- AC `Entities/Object/Object.cpp::BuildValuesUpdateBlockForPlayer:250–260`
  writes type0 and packed object GUID before the mask from
  `BuildValuesUpdate:490–515`. Field selection uses changed/notified fields,
  not a mandatory OBJECT_FIELD_TYPE entry. `Updates/UpdateData.cpp::BuildPacket`
  (48–68) writes u32 block count, then optional out-of-range block and stored
  blocks. Review includes zero out-of-range branch used by these literals.
- gtker `wow_message_parser/wowm/world/gameobject/smsg_update_object_3_3_5.wowm`,
  `Object` VALUES and SMSG_UPDATE_OBJECT definitions (172–201), agree on the
  enclosing field order. `wow_world_messages/src/world/wrath/object.rs`
  VALUES read/write calls common `UpdateMask::read`/write.
- Common `helper/update_mask_common/mod.rs::update_mask!::UpdateMask::read`
  rejects absent field2 as `Missing object TYPE`. This typed-dispatch shortcut
  contradicts AC's changed-field writer; use raw UpdateFields for VALUES,
  independent of create-object's outer ObjectType. Named views are optional
  interpretation helpers, not mandatory full-object reconstruction.
- Common `helper/update_mask_common/inners.rs::get_guid` unwraps missing upper
  word. The partial-GUID fixture deliberately includes field2=3 so reference
  typed read succeeds before public `object_guid()` is called. Panic is an
  oracle helper bug, not a reason to discard raw partial masks. This synthetic
  case does not claim AC normally mutates object GUID halves independently.

A temporary external Rust probe through pinned public APIs reproduced the first
body's `Missing object TYPE` rejection. The second parsed successfully, then
`object_guid()` panicked with ``called `Option::unwrap()` on a `None` value``.
The external probe caught that panic to report oracle behavior, not as a proposed
production recovery path. No local codec tests or runtime wrappers were added.

Literal derivation: u32 count1; selector0; independently chosen packed GUID;
explicit bit24 or bits0/2; asymmetric raw values. No oracle encoder was used.
Remaining spline timing fixture, movement branches, type combinations and
native degeneracies are not closed by these two cases. SPEC-026 remains pending.
