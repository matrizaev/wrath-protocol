# SPEC-025 pinned-source and native evidence review

Target: unmodified build 12340. This review covers the raw values-mask wire
contract and all 324 named catalog ranges. Named views remain reversible
interpretations of raw words; they do not validate game-content meaning,
authorization, or client eligibility.

## Pins and source paths

- wow_messages gtker fork: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
  - `wow_world_messages/src/helper/update_mask_common/inners.rs`: `read_inner`,
    `write_into_vec`, `update_mask_size`, and packed component helpers.
  - `wow_world_messages/src/helper/update_mask_common/mod.rs`: `update_mask!`
    read/write dispatch and mandatory type-field behavior.
  - `wow_world_messages/src/helper/wrath/update_mask/indices.rs`:
    `VisibleItemIndex` and `SkillInfoIndex` offsets and ranges.
  - `wow_world_messages/src/helper/wrath/update_mask/impls.rs`: typed field
    setter/getter offsets, grouped record accessors, packed fields and GUIDs.
  - `wow_world_messages/src/world/wrath/visible_item.rs` and
    `skill_info.rs`: per-record component order and widths.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
  - `src/server/game/Entities/Object/Updates/UpdateFields.h`: version-12340
    field indices, spans, reference types, inherited endpoints and padding;
    `UNIT_END` line 175 and `PLAYER_END` line 392 establish largest declared
    exclusive endpoint 1326.
  - `src/server/game/Entities/Object/Updates/UpdateMask.h::AppendToPacket`
    and `SetCount`: LE u32 words, count rounding and padding behavior.
  - `src/server/game/Entities/Object/Object.cpp::BuildValuesUpdate`
    (490–515): selected dirty fields, ascending values and u8 mask-word count.
  - `src/server/game/Entities/Player/Player.h` (79–84): three-word
    `PLAYER_SKILL_INFO` stride and component indexes.
  - `src/server/game/Entities/Player/Player.cpp` (2729, 5504–5523): raw
    `PLAYER_FIELD_BYTES2` write and skill-record writes.
  - `src/server/game/Entities/Player/PlayerStorage.cpp::SetVisibleItemSlot`
    (2939–2953): entry-ID and enchantment word writes.
  - `src/server/game/Spells/Auras/SpellAuraEffects.cpp` (1384–1398, 4919–4927):
    byte-flag and u16 operations within `PLAYER_FIELD_BYTES2`.

## 324-group range and type audit

`specs/WIRE-TYPES.md` lists 324 non-padding groups. A one-off source comparison
resolved AzerothCore enum anchors (including `UNIT_END`) and checked each row's
absolute start/span against its matching declarations. Every row interval
matches; intervals cover every declared non-padding word exactly once. Family
endpoints and omitted padding:

| Family | First inherited word | AC end (exclusive) | Padding omitted from named-group count |
| --- | ---: | ---: | --- |
| Object | 0 | 6 | `OBJECT_FIELD_PADDING` at 5 |
| Item | 6 | 64 | `ITEM_FIELD_PAD` at 63 |
| Container | 64 | 138 | `CONTAINER_ALIGN_PAD` at 65 |
| Unit | 6 | 148 | `UNIT_FIELD_PADDING` at 147 |
| Player | 148 | 1326 | `PLAYER_FIELD_PAD_0` at 323 |
| GameObject | 6 | 18 | none |
| DynamicObject | 6 | 12 | none |
| Corpse | 6 | 36 | `CORPSE_FIELD_PAD` at 35 |

The table groups declarations where useful; it is not a one-row-per-C++
enumerator copy. All offsets are absolute u32 field-word indices, including
shared Object/Unit prefixes. `OBJECT_FIELD_CREATED_BY` belongs to the
GameObject family at index 6; the inventory row is corrected from the reference
object-kind label. The reference spelling `LIFETIME_HONORBALE_KILLS` is
normalized to AzerothCore's `LIFETIME_HONORABLE_KILLS`.

Component-view decisions:

- AzerothCore `LONG` pairs are exposed as low-word-first `Guid`; raw words stay
  accessible. `FIELD_INV` at 324..624 is 300 words / 150 GUID pairs across the
  seven contiguous inventory arrays. GUID setters write both words atomically.
- `INT` words use bit-preserving `i32`; `FLOAT` uses `F32Bits`; `BYTES` and the
  `PLAYER_FIELD_BYTES2` raw-word view use four octets; `TWO_SHORT` uses low u16
  then high u16. No DBC/gameplay ranges are imposed.
- `VISIBLE_ITEM` covers 38 words at 283..321: 19 records, each entry-ID u32
  followed by one word containing two u16 enchantments. AzerothCore declares
  alternating `INT`/`TWO_SHORT` words and writes those two words in
  `SetVisibleItemSlot`; wow_messages `VisibleItem` and
  `set_player_visible_item` agree on the two-word record. Its generated
  `VisibleItemIndex::last()` includes the next word (`first + 2`); local range
  validation uses the evidenced two-word stride and 19-element count instead.
- `SKILL_INFO` covers 384 words at 636..1020: 128 records of three u32 words,
  each packing two u16 components. AzerothCore's `PLAYER_SKILL_INDEX`,
  `PLAYER_SKILL_VALUE_INDEX` and `PLAYER_SKILL_BONUS_INDEX` establish stride 3;
  its `MAKE_PAIR32`/`MAKE_SKILL_VALUE` writes and wow_messages `SkillInfo`
  agree on skill/step, minimum/maximum, permanent/temporary bonus ordering.
  The local `skill` stays raw u16, not wow_messages' enum, so unknown values
  survive. Whole-record reads report partial presence, never fill missing words.
  Generated `SkillInfoIndex::last()` also extends one word past its record
  (`first + 3` instead of `first + 2`); local access validates exact stride and
  128-record count.
- AzerothCore's generated header gives `PLAYER_FIELD_BYTES2` numeric Type `6`.
  This is a reference metadata conflict with wow_messages' four-byte accessor,
  not a wire-width conflict: at index 1229 AzerothCore uses `SetUInt32Value`,
  `SetByteFlag` at byte offset 3, and `SetUInt16Value` at byte offset 0 in the
  same u32 slot. Local `player_field_bytes2` exposes only reversible
  little-endian octets, with no `glow` semantics or byte labels; `get`/`set`
  retain the exact raw u32. This resolves safe representation without claiming
  the meaning of Type `6` or any gameplay subfield.

The range/type audit is evidence for offsets and component widths. It does not
claim that server policy or DBC meaning is part of the wire contract. Raw sparse
storage preserves padding, unknown representable indices, explicitly present
zeroes, and partial multiword values independently of these views.

## Raw values-mask wire contract

Both pinned references agree on the generic layout: u8 mask-word count, LE u32
mask words, then one LE u32 value for each set bit in ascending field-index
order. Length is `1 + 4*N + 4*K`, where `N` is mask-word count and `K` is mask
popcount. AzerothCore pads masks to object field count; local canonical write
trims trailing zero words.

The native build-12340 client narrows the operational mask-word count beyond
the u8 representation. `0x004D3F10` rejects N>42 and reads N LE u32 masks,
so raw storage can preserve 1,344 mask positions (indices 0..=1343), at most
1,344 set values, and a maximum raw-mask-codec length of 5,545 bytes. The
parser then scans only the field count selected for that object type; its
maximum observed count is 0x52E (1326), corroborated by AzerothCore
`PLAYER_END = UNIT_END + 0x049A` (exclusive index 1326). The local raw core is
type-independent and preserves all positions representable by the mask; it
does not claim the native client applies set bits beyond an object's scan
bound. The wow_messages generic helper has no 42-word cap and accepts broader
u8 counts; that is a source/native applicability discrepancy, not evidence
that build 12340 accepts N>42.

Known wow_messages defects retained as explicit local policy:

1. `update_mask!::UpdateMask::read` requires present index 2
   (`OBJECT_FIELD_TYPE`) even on VALUES deltas. Changed-field updates need not
   repeat this field; see ORACLE-025 in `specs/KNOWN-ORACLE-BUGS.md`.
2. `inners.rs::get_guid` unwraps the high word when low word is present, so a
   valid partial GUID can panic; high-only partial presence can be silently
   treated as absent. Local raw decode preserves both cases, and whole GUID
   access reports `PartialField`.

Independent synthetic fixtures: `MASK-EMPTY`, `MASK-SPARSE`,
`MASK-CROSS-WORDS`, `MASK-PRESENT-ZERO`, `MASK-PADDED`, `MASK-GUID-FULL`,
`MASK-GUID-PARTIAL`, `MASK-HEALTH`, `MASK-MAX-INDEX`, `MASK-MAX-COUNT`,
`MASK-OVER-MAX-COUNT`, `MASK-SHORT-WORDS`, `MASK-SHORT-VALUES`,
`MASK-TRAILING`, `MASK-PACKED-NEIGHBOR`, `MASK-VISIBLE-ITEM`, and
`MASK-SKILL-INFO`. They are listed in this directory's README and are not built
with either oracle encoder.

## Native client 12340 review and limits

Identity-verified cached image SHA-256:
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Reusable artifact: `.upstream/native-12340/client-12340.text.disassembly.txt`.

- `ClntObjMgrInitialize` (`0x004D76E0–0x004D7748`) registers
  `SMSG_UPDATE_OBJECT` `0x00A9` to `ObjectUpdateHandler` `0x004D73A0`,
  `SMSG_COMPRESSED_UPDATE_OBJECT` `0x01F6` to
  `ObjectCompressedUpdateHandler` `0x004D74D0`, and `SMSG_DESTROY_OBJECT`
  `0x00AA` to `0x004D7610`.
- `ObjectUpdateHandler` (`0x004D73A0–0x004D74C9`) reads a u32 update-block
  count, then u8 update types and dispatches through `0x004D7050`. The VALUES
  path calls `0x004D53C0` at `0x004D6EDC`; the two create-object branches call
  the same mask reader at `0x004D6C63` and `0x004D6D3B`.
- `0x004D3F10–0x004D3F76` reads the mask count byte, compares it with `0x2A`
  (42), returns failure when greater, reads one LE u32 mask per accepted count,
  and zero-fills remaining words to its 42-word array. `0x004D53C0`
  (`0x004D53C0–0x004D5545`) calls this helper at `0x004D53D8`, asks
  `0x004D3DF0` for the selected object's field scan bound at `0x004D5405`,
  iterates field indices upward, reads four bytes for each set bit, and passes
  index/value to `0x00743BA0`. Values and create-object branches therefore
  share this count-limited raw-mask path; movement/create framing remains with
  SPEC-026. The `0x004D3DF0` helper (`0x004D3DF0–0x004D3E60`) dispatches through
  jump table `0x004D3E64` and selector bytes at `0x004D3E88`; one selected
  branch returns `0x52E` (1326), the maximum observed field scan count. Its
  function entry is one byte after the linear listing's preceding data/code
  boundary (`0x004D3DEF`); call target and jump-table destinations establish
  instruction alignment. `PLAYER_END` independently equals 1326 in AzerothCore.
  This is an object-type scan bound, not a cap on raw mask storage: the upper
  18 positions in a 42-word mask remain losslessly representable, with no claim
  that this handler scans/applies those bits for any object type.
- `ObjectCompressedUpdateHandler` (`0x004D74D0–0x004D760D`) reads its
  uncompressed-size prefix and compressed remainder, expands them via
  `0x00778180`, then dispatches the nested body through
  `ObjectUpdateHandler` (call at `0x004D7597`).
- The native handler does not provide a 324-name semantic table. Field names
  and component layouts therefore come from pinned build-12340 field
  declarations and operational server writers above. Local accessors transform
  one/two/three raw words reversibly and never impose gameplay meaning. No
  native per-field application-semantic claim or capture-derived fixture is
  made.

## Exhaustive opcode-literal reference disposition

Queried `.upstream/native-12340/opcode-literal-crossrefs.tsv`, the exhaustive
immediate-reference fallback, for all three registered S→C opcode values. It
contains 10 references to `0x00A9`, 5 to `0x01F6`, and 75 to `0x00AA` (including
unrelated numeric immediates and SIMD selectors). The focused extractor returns
53/1/11 name-overlap candidates and zero direct protocol-context candidates for
these queries; name overlap and missing focused hits are navigation limits, not
absence proof. Manual control-flow review establishes only these message-linked
literal sites:

| Opcode | Handler registration | Handler cleanup | Other protocol path |
| --- | --- | --- | --- |
| `0x00A9` | `0x004D7703` → `ObjectUpdateHandler` | `0x004D5A40` clear | `0x004D758E` compressed handler dispatches nested body as `0x00A9` |
| `0x01F6` | `0x004D7720` → `ObjectCompressedUpdateHandler` | `0x004D5A59` clear | none found |
| `0x00AA` | `0x004D773D` → `0x004D7610` | `0x004D5A6F` clear | none found |

All three registrations are in `ClntObjMgrInitialize` (`0x004D76E0–0x004D7748`);
cleanup calls are in `0x004D5A38–0x004D5A7E`. Remaining exhaustive hits were
reviewed and are unrelated to message registration/dispatch:

- `0x00A9`: `0x004F4814` passes a matrix selector to
  `MovementGetTransportMtxX`; `0x005A2183` passes selector to internal object
  lookup `0x004D4DB0` (function lacks Binana name); `0x006DC534` writes a
  `CGPlayer_C__CanUseItem` result/status value; `0x0076B6BE` compares a local
  console/config enum; `0x007F5D49` and `0x007F696A` signal FrameScript event
  `0x00A9`; `0x008E4D9D` calls internal helper `0x008CFF30` with a local
  descriptor/string. None reaches the message handler path.
- `0x01F6`: `0x00552905` and `0x005545A0` signal FrameScript event
  `0x01F6`; `0x0075ADB2` passes a local selector through `0x004D4DB0` in
  `CVehicleCamera_C__BeginTransition`.
- `0x00AA`: false-positive pushes at `0x0047273C` (internal allocation/setup),
  `0x005215F5` and `0x00708E88` (`Spell_C_SpellFailed`),
  `0x0057E0E8`, `0x0057EA4B`, and `0x0057F4BD` (`Script_SendUniqueSignal`),
  and `0x005D6A55` (internal object lookup); `0x008DB65C` is `int $0xAA`.
  `0x004CFD6D` and `0x006E0406` are `rep movsl` counts of 170 dwords, not
  opcodes. `0x004E7141`, `0x004E7178`, `0x004E71DB`, `0x004E7223`,
  `0x004E725C`, `0x004E731D`, and `0x004E7332` use `0xAA` as `shufps`
  lane-selection immediates. `0x006DB363` (`CGPlayer_C__SaveTabard`) and
  `0x0076B6C6` (`ConsoleDetectSaveHardware`) are local enum comparisons. The
  remaining 54 `mov $0xAA,%ecx` references are in client-side SpellBook, spell,
  unit, item, game-object, tooltip, trainer, tradeskill, pet and action-bar
  helper paths, not message readers or handler registrations. Their exhaustive
  instruction addresses are `0x0053CB97`, `0x0053CC2F`, `0x0053CC81`,
  `0x0053CDD4`, `0x0053CFC1`, `0x0053D0E3`, `0x0053D2DD`, `0x0053E778`,
  `0x0053E8AA`, `0x0053E9BB`, `0x00540098`, `0x0054230B`, `0x005429BF`,
  `0x00578DD1`, `0x005966A9`, `0x00596E7B`, `0x005AAC83`, `0x005DAD9B`,
  `0x005DC493`, `0x005DDA3C`, `0x0061DC74`, `0x0061F3D1`, `0x00620DBD`,
  `0x0062260A`, `0x006286D0`, `0x0062985B`, `0x0062A57F`, `0x0062C228`,
  `0x0070875A`, `0x00708882`, `0x0070F323`, `0x0072476E`, `0x00727B6D`,
  `0x00727F77`, `0x00728459`, `0x007286F5`, `0x00728920`, `0x00728F21`,
  `0x0072C790`, `0x0072E18F`, `0x0072F95F`, `0x0072FCBD`, `0x00744B44`,
  `0x00750FBF`, `0x00802F0A`, `0x0080398E`, `0x008044D1`, `0x0080650C`,
  `0x008065DC`, `0x008066B8`, `0x00806864`, `0x00806EDB`, `0x00807256`,
  and `0x0080E675`.

No new native extraction was needed; cached image, disassembly and exhaustive
indexes were reused. Fuzz infrastructure is absent; arbitrary-byte tests are
not fuzz assurance.
