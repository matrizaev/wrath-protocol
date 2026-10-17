# SPEC-027 source review and independent fixtures

Owner: [SPEC-027](../../../specs/implemented/SPEC-027-gameobject-interactions.md).
Target: unmodified WoW 3.3.5a Windows 386 build 12340. Source pins:

- gtker `wow_messages`: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- Native client SHA-256: `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
  Reusable static findings: [native cache README](../../../.upstream/native-12340/README.md)
  and ignored `.upstream/native-12340/spec-027/` artifacts. Native disassembly
  is static evidence, not a capture or execution.

wow_messages paths are relative to pinned checkout root. AzerothCore C++ paths
are relative to `.upstream/azerothcore-wotlk/src/server/game`; native addresses
are virtual addresses in pinned build-12340 image.

The 35 valid `.hex` fixtures are independently constructed literal expectations
from reviewed field tables, not oracle-generated output or packet captures. A
separate source-derived malformed `.hex` witness records the AzerothCore
multiline sender mismatch; it is not an accepted native fixture. Every file is
selected explicitly in `tests/spec_027.rs`. The inventory uses compact ID-set
notation: each listed operation suffix (`READ`, `WRITE`, `LENGTH`, `PREFIX`,
`TRAIL`, or `BOUNDARY`) expands to a distinct complete ID.

## Reviewed row contracts and two-source comparison

| Opcode / direction | wow_messages declaration and codec | AzerothCore packet path | Native build-12340 evidence | Frozen body contract |
| --- | --- | --- | --- | --- |
| `0x00B1` C→S `CMSG_GAMEOBJ_USE` | `wow_message_parser/wowm/world/gameobject/cmsg_gameobj_use.wowm`; `wow_world_messages/src/world/shared/cmsg_gameobj_use_vanilla_tbc_wrath.rs::{read_inner,write_into_vec,size_without_header}` | `SpellHandler.cpp::HandleGameObjectUseOpcode` extracts `ObjectGuid`; `ObjectGuid.cpp::operator>>` reads `uint64` | `CGGameObject_C_TypeBase__Use` (`0x007116C0–0x007119CD`) appends opcode `0x00B1`, appends eight GUID bytes via `0x0047B100`, then calls `ClientServices::Send` (`0x006B0B50`) | one full little-endian `u64` GUID; 8 bytes |
| `0x0481` C→S `CMSG_GAMEOBJ_REPORT_USE` | `cmsg_gameobj_report_use.wowm`; `world/wrath/cmsg_gameobj_report_use.rs::{read_inner,write_into_vec,size_without_header}` | `SpellHandler.cpp::HandleGameobjectReportUse`; `ObjectGuid.cpp::operator>>` reads `uint64` | `CGGameObject_C__Use` (`0x0070F680–0x0070F7AE`) appends opcode `0x0481`, writes full GUID with `0x0047B100`, sends via `0x006B0B50` | one full little-endian `u64` GUID; 8 bytes |
| `0x00B3` S→C `SMSG_GAMEOBJECT_CUSTOM_ANIM` | `smsg_gameobject_custom_anim.wowm`; `world/shared/smsg_gameobject_custom_anim_vanilla_tbc_wrath.rs` | `GameObject::SendCustomAnim` writes `GetGUID()` then `uint32(anim)` | registered `CustomAnimHandler` (`0x0070BE90`): full GUID via `0x0047B400`, then `u32` via `0x0047B3C0` | full GUID, then raw little-endian `u32` animation ID; 12 bytes |
| `0x00B4` C→S `CMSG_AREATRIGGER` | `cmsg_areatrigger.wowm`; `world/shared/cmsg_areatrigger_vanilla_tbc_wrath.rs` | `MiscHandler.cpp::HandleAreaTriggerOpcode` reads `uint32` trigger ID | `AreaTriggerCheck` (`0x006DBE30–0x006DC005`) constructs opcode `0x00B4`, appends one `u32` trigger ID, and sends through `0x006B0B50` | raw little-endian `u32` trigger ID; 4 bytes |
| `0x01DF` S→C `SMSG_GAMEOBJECT_PAGETEXT` | `smsg_gameobject_pagetext.wowm`; `world/shared/smsg_gameobject_pagetext_vanilla_tbc_wrath.rs` | `GameObject::Use` page-text branch writes `GetGUID()` | registered `PageTextHandler` (`0x0070BE30`) reads full GUID via `0x0047B400` | one full little-endian `u64` GUID; 8 bytes |
| `0x0215` S→C `SMSG_GAMEOBJECT_DESPAWN_ANIM` | `smsg_gameobject_despawn_anim.wowm`; `world/shared/smsg_gameobject_despawn_anim_vanilla_tbc_wrath.rs` | `WorldObject::SendObjectDeSpawnAnim` writes GUID | registered `DespawnAnimHandler` (`0x0070BEF0`) reads full GUID via `0x0047B400` | one full little-endian `u64` GUID; 8 bytes |
| `0x0278` S→C `SMSG_PLAY_OBJECT_SOUND` | `smsg_player_object_sound.wowm`; `world/shared/smsg_play_object_sound_vanilla_tbc_wrath.rs` | `Misc::PlayObjectSound::Write` writes `SoundKitID`, then `SourceObjectGUID`; its packet reserves `4+8` bytes | registration `0x0052B5D1` points to shared handler `0x00526530`; identity-checked initialized dispatch table resolves opcode to `0x00526852`, which reads a `u32` then full GUID | raw little-endian `u32` sound ID, then full little-endian `u64` GUID; 12 bytes |
| `0x0032` S→C `SMSG_DESTRUCTIBLE_BUILDING_DAMAGE` | **No build-matching `.wowm` declaration or Rust codec.** Absence recorded; no source layout imported. | `GameObject::ModifyHealth` (`GameObject.cpp:2303–2348`) takes signed `int32 change`, writes three `GetPackGUID()` values, then `uint32(-change)` and `uint32(spellId)`. Thus AC's method argument is not emitted verbatim. Native code confirms the first wire word's signed interpretation. `ObjectGuid::WriteAsPacked`/`operator<<(PackedGuid)` and `ByteBuffer::appendPackGUID` establish packed encoding. | registered `BuildingDamageHandler` (`0x00753730`) invokes packed-GUID reader `0x0076DC20` three times, then u32 reader `0x0047B3C0` twice. Its signed `jle` at `0x00753771–0x00753776` branches on the first scalar, and `negl` at `0x007537E4–0x007537E5` negates it on one path; retain signed value without asserting branch labels. Opcode literal at `0x00753959` is the registration call to `0x006B0B80`; second raw push at `0x007539FA` is passed to distinct helper `0x006B0BC0` in adjacent cleanup code, not a second registration or packet body. | three packed GUIDs (`building`, `attacker`, `player`), signed little-endian wire `i32 change` (not converted to AC method argument), raw little-endian `u32 spell_id`; minimum 11, maximum 35 bytes |
| `0x02A7` S→C `SMSG_GAMEOBJECT_RESET_STATE` | `smsg_gameobject_reset_state.wowm` and generated codec exist only under Vanilla version tags (`world/vanilla/smsg_gameobject_reset_state.rs`); no Wrath re-export. | Catalog registration is `STATUS_NEVER/server`; no matching AC body writer or reader found in reviewed server sources. This absence is not treated as layout evidence. | native registration `0x00810237` binds opcode to `GameObjectResetStateHandler` (`0x007FD900–0x007FD942`), which reads a full GUID via `0x0047B400` | one full little-endian `u64` GUID; 8 bytes. Native evidence establishes build-12340 admission despite Vanilla-only source tag and missing AC body path. |
| `0x02B8` S→C `SMSG_AREA_TRIGGER_MESSAGE` | `smsg_area_trigger_message.wowm`; `world/shared/smsg_area_trigger_message_vanilla_tbc_wrath.rs` writes u32 count including final NUL. Its generated reader imposes `body_size <= 8004`, UTF-8 `String`, and calls the legacy sized-C-string helper. | `WorldSession::SendAreaTriggerMessage` computes u32 `line.size()+1`, then passes `line.data()` (`char const*`) to `ByteBuffer::operator<<(char const*)`, not the `string_view` overload. That overload treats pointer as NUL-terminated text. For ordinary single-line NUL-terminated input it emits expected line+NUL; for nonfinal newline-bounded views it emits the remaining suffix while count covers only current line+1 (details below). | registration `0x0052B5F1` binds to `0x00526530`; initialized dispatch table resolves opcode to `0x005268E7`, which reads u32 count and consumes exactly that many bytes via `0x47B6B0`/bounds helper `0x47B290`. It checks the first content byte and passes the returned pointer downstream; no final-byte test or handler-level EOF comparison is present. This does not establish outer-dispatch handling of unconsumed bytes. | Intended well-formed body: u32 byte count including final NUL, then exactly that many bytes; raw content, interior NULs and non-UTF-8 preserved; complete body `4+count`, count >=1. AC multiline sender output is a malformed producer-specific mismatch, not an alternate contract. No hidden 8000-byte codec cap. |

### `0x0014 CMSG_CREATEGAMEOBJECT`: reviewed catalog-only / nonblocking

No codec or guessed empty body is admitted. The pinned AzerothCore opcode catalog
has `CMSG_CREATEGAMEOBJECT`, but `Opcodes.cpp` registers it as
`STATUS_NEVER/Handle_NULL`; no packet body reader/writer/path was found. The
pinned wow_messages checkout has no `.wowm` declaration or codec for this
opcode. Native build-12340 review finds zero direct `SetMessageHandler` rows for
`0x0014` and zero opcode-name/function-name candidates. The 52 focused
protocol-context literal hits contain no `ClientServices::Send` call; they are
individually listed in the retained extraction and resolve to auth/key/hash
lengths, return cleanup, stack arithmetic, and rendering/math uses.

Exhaustive `opcode-literal-crossrefs.tsv` contains 6,424 raw `0x14` immediates:
5,140 arithmetic, 801 other, 256 push, 120 compare, and 107 move instructions.
The retained `client-services-send-call-sites.tsv` has 462 distinct send-call
addresses across 421 symbolized caller functions. Cross-checking every raw hit
against those caller symbols yields 226 distinct instruction addresses in
symbolized functions that contain a `ClientServices::Send`: 224 arithmetic
immediates, one return-stack cleanup, and one push. Of the arithmetic hits,
215 are `addl $0x14, %esp` stack cleanup. The remaining nine are six flag-word
shifts followed by bit tests (`0x0051D90D`, `0x005D805B`, `0x005D8A97`,
`0x005E8613`, `0x006DCB9A`, `0x00741314`), two `+0x14` record/pointer strides
(`0x005D5F58`, `0x005E6B84`), and one local accumulator update
(`0x00507B22`). `0x006DBF14` in `AreaTriggerCheck` is one of the stack-cleanup
hits, after its actual `0x00B4` opcode write. The return at `0x006DB9BF` is
callee stack cleanup. The push at `0x0054DA3E` is passed to internal
switch-dispatch helper `0x005191C0`, not packet data; the later
`ClientServices::Send` at `0x0054DC27` builds a separate packet.

An unlabeled sender context at `0x00404112` has another apparent `0x14` at
`0x004040F9`; the preceding instructions append opcode `0x03C0`
(`CMSG_BOT_DETECTED`) at `0x004040C8`, then pass `0x14` with a pointer to
byte-appender `0x0047B1C0`. Thus it is a 20-byte payload length, not opcode.
The 52 focused protocol-context candidates are individually retained in
`0x0014-focused.txt`; their full instruction contexts resolve to auth/key
lengths, return cleanup, stack arithmetic, and rendering/math uses, with no
`ClientServices::Send` call in their referenced functions. The remaining raw
immediates are unrelated arithmetic, stack/return cleanup, or data constants.
None is evidence that the client sends or receives `0x0014`. These are bounded
static findings, not proof of universal nonexistence; the native
registration/sender indexes and extraction limitations are retained under
`.upstream/native-12340/spec-027/`.

Disposition is bounded to the unmodified cached build-12340 client and the
reviewed direct native handler/send survey; it does not claim universal
nonexistence or constrain custom servers/other builds. Reopen on concrete
native sender, receiver, packet body or capture evidence. The client/server
opcode catalog entry remains with C→S metadata, `ReviewedCatalogOnly` evidence
status, and no codec.

### Reviewed native literal cross-reference survey

[`literal-review.tsv`](literal-review.tsv) records 314 raw immediate matches for the ten admitted opcode values; `0x0014` remains in its separate exhaustive catalog-only survey above. Reviewed each instruction class and sender/handler context. The 107 `push-immediate` rows were checked against caller symbols and direct send/handler indexes; unlabeled and potentially relevant calls were traced by address. Unlabeled disassembly rows are not treated as proof that containing function lacks transport calls.

The symbolized direct-send-index overlap contains 13 rows: eight `0x0032`, two `0x00B1`, one each `0x00B4`, `0x01DF`, and `0x0481`. Only `0x00B1`, `0x00B4`, and `0x0481` are opcode writes in those callers. `0x01DF` in `CGBattlefieldInfo__JoinBattlefield` is passed to local `CGGameUI::DisplayError` as error-table value. Five `0x0032` hits in friend-list functions are comparisons against local limits; `Script_QueryAuctionItems` multiplies by `0x32` for record addressing. `CGPlayer_C__LootCorpse` and `CGPlayer_C__LootUnit` call `ClientServices::Send` first (`0x006DAD3C`, `0x006DAF0D`); their later `0x32` arguments go to local helper `0x007385C0`, not packet construction.

Other notable immediate lookalikes resolve locally: `0x02A7` / `0x02B8` arguments to `BattlenetUI__SendScriptEvent` are UI events; `0x0215` in `OnArenaTeamCommandResult` and `0x01DF` in `JoinBattlefield` are error-table values; `0x00B4` at `0x004701E0` is `memset` length; four `0x0032` values near `0x006B3A3D` are qsort element counts. The TSV identifies remaining pushes as diagnostic, rendering, movement, object/list, or data-helper arguments from their static call context. Only exact registrations, sends, and handler paths cited in the row table count as endpoint evidence.

This is a static immediate-reference review, not execution or capture. Unlabeled rows and the retained direct-call indexes do not establish universal absence; raw numeric matches alone do not establish endpoint semantics.

### Source divergences and decisions

The pinned `wow_world_messages` generated packet modules for these declarations
contain no message-specific `#[cfg(test)]` byte fixtures, and the checkout has no
matching per-message test files. `wow_message_parser/tests/` exercises generic
parser/printer behavior, not these build-12340 body bytes. Those sources were
reviewed as declarations, generated codecs and shared helpers; their tests are
not independent wire evidence. The public tests below therefore use separately
constructed literals and values.

- `0x0032` has no wow_messages body contract. AC's writer and native reader
  agree on **packed**, not full, GUIDs. AC's constructor reserves `8+8+8+4+4`
  capacity only; this is not a fixed wire size. Packed GUID lengths vary from
  one through nine bytes each. AC's `ModifyHealth(int32 change)` sender writes
  `uint32(-change)`; the codec represents the signed wire word and does not
  convert to/from that method argument. Native uses signed comparison and
  negation, establishing signed field interpretation without proving branch
  labels. Codec preserves selected-zero noncanonical input and emits canonical
  packed GUIDs.
- `0x02A7` is not excluded because of its source version tag or AC server
  registration. Native client has an actual Wrath receiver and consumes eight
  bytes; this establishes the admitted build-12340 S→C body. AC source body path
  remains absent and is documented as such, not claimed as two-source agreement.
- The generated `0x02B8` Rust reader's 8004-byte message-body ceiling and UTF-8
  `String` do not match native counted-byte consumption. AC's intended single-line
  writer shape agrees with the count-plus-final-NUL declaration, but its actual
  `WorldSession::SendAreaTriggerMessage` passes each newline-bounded
  `std::string_view::data()` as `char const*`. `ByteBuffer.h:228–230` therefore
  scans to the backing C-string NUL and writes the suffix, while the count covers
  only the current line plus one. For input `A\nB`, first emitted body is
  `02 00 00 00 41 0A 42 00`: count covers `A 0A`, whose final byte is not NUL,
  and `42 00` remains outside the counted region. Local
  `area_trigger_message_rejects_azerothcore_multiline_c_string_suffix` records
  this exact malformed-output witness; it asserts only local wire validation,
  not native acceptance/rejection. This is a pinned AC sender defect, not an
  alternate packet layout. Local codec retains shared checked `WireSizedNul`,
  final-NUL validation, exact body boundary, no arbitrary text cap, and raw bytes.
  Native handler consumes count bytes but establishes no final-NUL validation,
  maximum message size, or outer-dispatch EOF policy. See
  [ORACLE-027-AREA-TRIGGER-CSTRING-SUFFIX](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-027-area-trigger-cstring-suffix-counted-line-view-passed-as-c-string).
- Sound ID ordering is `u32` then full GUID, not the inverse. Custom-animation
  and despawn bodies remain separate forms. Public API represents animation,
  trigger, sound, and spell IDs as distinct lossless `u32` newtypes; no catalog
  membership or gameplay-range checks apply. Destructible `change` is signed
  `i32` because native compares it as signed and negates it on one branch.

## Independent fixture inventory

| Stable operation IDs | File | Bytes | Expected read fields / branch | Public tests |
| --- | --- | ---: | --- | --- |
| `S027-00B1-CS-USE-HIGH-GUID-READ`<br>`S027-00B1-CS-USE-HIGH-GUID-WRITE`<br>`S027-00B1-CS-USE-HIGH-GUID-LENGTH`<br>`S027-00B1-CS-USE-HIGH-GUID-PREFIX`<br>`S027-00B1-CS-USE-HIGH-GUID-TRAIL` | `gameobject-use.hex` | 8 | GUID `0xFEDC_BA98_7654_3210`; high octets prove full-u64 little-endian order | `client_gameobject_use_and_report_use_match_independent_full_guid_bytes` |
| `S027-0481-CS-REPORT-USE-HIGH-GUID-READ`<br>`S027-0481-CS-REPORT-USE-HIGH-GUID-WRITE`<br>`S027-0481-CS-REPORT-USE-HIGH-GUID-LENGTH`<br>`S027-0481-CS-REPORT-USE-HIGH-GUID-PREFIX`<br>`S027-0481-CS-REPORT-USE-HIGH-GUID-TRAIL` | `report-use.hex` | 8 | GUID `0x8877_6655_4433_2211` | same |
| `S027-00B3-SC-CUSTOM-ANIM-RAW-MAX-READ`<br>`S027-00B3-SC-CUSTOM-ANIM-RAW-MAX-WRITE`<br>`S027-00B3-SC-CUSTOM-ANIM-RAW-MAX-LENGTH`<br>`S027-00B3-SC-CUSTOM-ANIM-RAW-MAX-PREFIX`<br>`S027-00B3-SC-CUSTOM-ANIM-RAW-MAX-TRAIL` | `custom-animation-raw-id.hex` | 12 | GUID `0xFEDC_BA98_7654_3210`; animation ID `u32::MAX` | `custom_animation_and_area_trigger_preserve_raw_u32_values` |
| `S027-00B3-SC-CUSTOM-ANIM-ZERO-ID-READ`<br>`S027-00B3-SC-CUSTOM-ANIM-ZERO-ID-WRITE`<br>`S027-00B3-SC-CUSTOM-ANIM-ZERO-ID-LENGTH`<br>`S027-00B3-SC-CUSTOM-ANIM-ZERO-ID-PREFIX`<br>`S027-00B3-SC-CUSTOM-ANIM-ZERO-ID-TRAIL` | `custom-animation-zero-id.hex` | 12 | GUID `0xFEDC_BA98_7654_3210`; animation ID 0 | same; explicit zero-boundary regression |
| `S027-00B4-CS-TRIGGER-RAW-ID-READ`<br>`S027-00B4-CS-TRIGGER-RAW-ID-WRITE`<br>`S027-00B4-CS-TRIGGER-RAW-ID-LENGTH`<br>`S027-00B4-CS-TRIGGER-RAW-ID-PREFIX`<br>`S027-00B4-CS-TRIGGER-RAW-ID-TRAIL` | `area-trigger-raw-id.hex` | 4 | trigger ID `0x89AB_CDEF` | `custom_animation_and_area_trigger_preserve_raw_u32_values` |
| `S027-00B4-CS-TRIGGER-ZERO-ID-READ`<br>`S027-00B4-CS-TRIGGER-ZERO-ID-WRITE`<br>`S027-00B4-CS-TRIGGER-ZERO-ID-LENGTH`<br>`S027-00B4-CS-TRIGGER-ZERO-ID-PREFIX`<br>`S027-00B4-CS-TRIGGER-ZERO-ID-TRAIL` | `area-trigger-zero-id.hex` | 4 | trigger ID 0 | same; explicit zero-boundary regression |
| `S027-00B4-CS-TRIGGER-MAX-ID-READ`<br>`S027-00B4-CS-TRIGGER-MAX-ID-WRITE`<br>`S027-00B4-CS-TRIGGER-MAX-ID-LENGTH`<br>`S027-00B4-CS-TRIGGER-MAX-ID-PREFIX`<br>`S027-00B4-CS-TRIGGER-MAX-ID-TRAIL` | `area-trigger-max-id.hex` | 4 | trigger ID `u32::MAX` | same |
| `S027-01DF-SC-PAGE-GUID-READ`<br>`S027-01DF-SC-PAGE-GUID-WRITE`<br>`S027-01DF-SC-PAGE-GUID-LENGTH`<br>`S027-01DF-SC-PAGE-GUID-PREFIX`<br>`S027-01DF-SC-PAGE-GUID-TRAIL` | `page-text.hex` | 8 | GUID `0x0102_0304_0506_0708` | `page_despawn_sound_and_reset_bodies_have_independent_exact_layouts` |
| `S027-0215-SC-DESPAWN-GUID-READ`<br>`S027-0215-SC-DESPAWN-GUID-WRITE`<br>`S027-0215-SC-DESPAWN-GUID-LENGTH`<br>`S027-0215-SC-DESPAWN-GUID-PREFIX`<br>`S027-0215-SC-DESPAWN-GUID-TRAIL` | `despawn-animation.hex` | 8 | GUID `0x8877_6655_4433_2211` | same |
| `S027-0278-SC-OBJECT-SOUND-RAW-READ`<br>`S027-0278-SC-OBJECT-SOUND-RAW-WRITE`<br>`S027-0278-SC-OBJECT-SOUND-RAW-LENGTH`<br>`S027-0278-SC-OBJECT-SOUND-RAW-PREFIX`<br>`S027-0278-SC-OBJECT-SOUND-RAW-TRAIL` | `play-object-sound.hex` | 12 | sound ID `0x89AB_CDEF`; GUID `0xFEDC_BA98_7654_3210` | same |
| `S027-0278-SC-OBJECT-SOUND-ZERO-ID-READ`<br>`S027-0278-SC-OBJECT-SOUND-ZERO-ID-WRITE`<br>`S027-0278-SC-OBJECT-SOUND-ZERO-ID-LENGTH`<br>`S027-0278-SC-OBJECT-SOUND-ZERO-ID-PREFIX`<br>`S027-0278-SC-OBJECT-SOUND-ZERO-ID-TRAIL` | `play-object-sound-zero-id.hex` | 12 | sound ID 0; GUID `0xFEDC_BA98_7654_3210` | same; explicit zero-boundary regression |
| `S027-0278-SC-OBJECT-SOUND-MAX-ID-READ`<br>`S027-0278-SC-OBJECT-SOUND-MAX-ID-WRITE`<br>`S027-0278-SC-OBJECT-SOUND-MAX-ID-LENGTH`<br>`S027-0278-SC-OBJECT-SOUND-MAX-ID-PREFIX`<br>`S027-0278-SC-OBJECT-SOUND-MAX-ID-TRAIL` | `play-object-sound-max-id.hex` | 12 | sound ID `u32::MAX`; same GUID | same |
| `S027-02A7-SC-RESET-GUID-READ`<br>`S027-02A7-SC-RESET-GUID-WRITE`<br>`S027-02A7-SC-RESET-GUID-LENGTH`<br>`S027-02A7-SC-RESET-GUID-PREFIX`<br>`S027-02A7-SC-RESET-GUID-TRAIL` | `reset-state.hex` | 8 | GUID `0xFEDC_BA98_7654_3210` | `page_despawn_sound_and_reset_bodies_have_independent_exact_layouts` |
| `S027-00B1-CS-USE-FULL-GUID-ZERO-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `gameobject-use-guid-zero.hex` | 8 | Full GUID `0`; exact eight zero bytes | `gameobject_use_guid_zero_and_maximum_fixtures_are_exact` |
| `S027-00B1-CS-USE-FULL-GUID-MAX-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `gameobject-use-guid-max.hex` | 8 | Full GUID `u64::MAX`; exact eight `FF` bytes | `gameobject_use_guid_zero_and_maximum_fixtures_are_exact` |
| `S027-0481-CS-REPORT-USE-FULL-GUID-ZERO-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `report-use-guid-zero.hex` | 8 | Full GUID `0`; exact eight zero bytes | `report_use_guid_zero_and_maximum_fixtures_are_exact` |
| `S027-0481-CS-REPORT-USE-FULL-GUID-MAX-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `report-use-guid-max.hex` | 8 | Full GUID `u64::MAX`; exact eight `FF` bytes | `report_use_guid_zero_and_maximum_fixtures_are_exact` |
| `S027-00B3-SC-CUSTOM-ANIM-FULL-GUID-ZERO-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `custom-animation-guid-zero.hex` | 12 | Full GUID `0`; animation ID `0x11223344` | `custom_animation_guid_zero_and_maximum_fixtures_are_exact` |
| `S027-00B3-SC-CUSTOM-ANIM-FULL-GUID-MAX-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `custom-animation-guid-max.hex` | 12 | Full GUID `u64::MAX`; animation ID `0x11223344` | `custom_animation_guid_zero_and_maximum_fixtures_are_exact` |
| `S027-01DF-SC-PAGE-FULL-GUID-ZERO-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `page-text-guid-zero.hex` | 8 | Full GUID `0`; exact eight zero bytes | `page_text_guid_zero_and_maximum_fixtures_are_exact` |
| `S027-01DF-SC-PAGE-FULL-GUID-MAX-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `page-text-guid-max.hex` | 8 | Full GUID `u64::MAX`; exact eight `FF` bytes | `page_text_guid_zero_and_maximum_fixtures_are_exact` |
| `S027-0215-SC-DESPAWN-FULL-GUID-ZERO-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `despawn-animation-guid-zero.hex` | 8 | Full GUID `0`; exact eight zero bytes | `despawn_animation_guid_zero_and_maximum_fixtures_are_exact` |
| `S027-0215-SC-DESPAWN-FULL-GUID-MAX-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `despawn-animation-guid-max.hex` | 8 | Full GUID `u64::MAX`; exact eight `FF` bytes | `despawn_animation_guid_zero_and_maximum_fixtures_are_exact` |
| `S027-0278-SC-OBJECT-SOUND-FULL-GUID-ZERO-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `play-object-sound-guid-zero.hex` | 12 | Sound ID `0x89ABCDEF`; full GUID `0` | `object_sound_guid_zero_and_maximum_fixtures_are_exact` |
| `S027-0278-SC-OBJECT-SOUND-FULL-GUID-MAX-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `play-object-sound-guid-max.hex` | 12 | Sound ID `0x89ABCDEF`; full GUID `u64::MAX` | `object_sound_guid_zero_and_maximum_fixtures_are_exact` |
| `S027-02A7-SC-RESET-FULL-GUID-ZERO-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `reset-state-guid-zero.hex` | 8 | Full GUID `0`; exact eight zero bytes | `reset_state_guid_zero_and_maximum_fixtures_are_exact` |
| `S027-02A7-SC-RESET-FULL-GUID-MAX-{READ,WRITE,LENGTH,PREFIX,TRAIL}` | `reset-state-guid-max.hex` | 8 | Full GUID `u64::MAX`; exact eight `FF` bytes | `reset_state_guid_zero_and_maximum_fixtures_are_exact` |
| `S027-0032-SC-DAMAGE-MIXED-PACKED-READ`<br>`S027-0032-SC-DAMAGE-MIXED-PACKED-WRITE`<br>`S027-0032-SC-DAMAGE-MIXED-PACKED-LENGTH`<br>`S027-0032-SC-DAMAGE-MIXED-PACKED-PREFIX`<br>`S027-0032-SC-DAMAGE-MIXED-PACKED-TRAIL` | `destructible-damage-mixed-packed.hex` | 21 | packed GUIDs `0x0807060504030201`, zero, `0x0000000400000002`; signed `change = -1985229329`, raw `spell_id = 0xFEDCBA98` | `destructible_damage_reads_mixed_packed_guids_and_signed_change` |
| `S027-0032-SC-DAMAGE-MINIMUM-READ`<br>`S027-0032-SC-DAMAGE-MINIMUM-WRITE`<br>`S027-0032-SC-DAMAGE-MINIMUM-LENGTH`<br>`S027-0032-SC-DAMAGE-MINIMUM-PREFIX`<br>`S027-0032-SC-DAMAGE-MINIMUM-TRAIL` | `destructible-damage-min.hex` | 11 | three zero GUIDs and zero scalars | `destructible_damage_covers_minimum_maximum_and_noncanonical_packed_inputs` |
| `S027-0032-SC-DAMAGE-POSITIVE-CHANGE-READ`<br>`S027-0032-SC-DAMAGE-POSITIVE-CHANGE-WRITE`<br>`S027-0032-SC-DAMAGE-POSITIVE-CHANGE-LENGTH`<br>`S027-0032-SC-DAMAGE-POSITIVE-CHANGE-PREFIX`<br>`S027-0032-SC-DAMAGE-POSITIVE-CHANGE-TRAIL` | `destructible-damage-positive-change.hex` | 11 | three zero GUIDs; signed `change = i32::MAX`; spell ID `0xA1B2C3D4` | `destructible_damage_covers_minimum_maximum_and_noncanonical_packed_inputs` |
| `S027-0032-SC-DAMAGE-MAXIMUM-READ`<br>`S027-0032-SC-DAMAGE-MAXIMUM-WRITE`<br>`S027-0032-SC-DAMAGE-MAXIMUM-LENGTH`<br>`S027-0032-SC-DAMAGE-MAXIMUM-PREFIX`<br>`S027-0032-SC-DAMAGE-MAXIMUM-TRAIL` | `destructible-damage-max-packed.hex` | 35 | all GUID octets; `change = i32::MIN`; `spell_id = u32::MAX` | same |
| `S027-0032-SC-DAMAGE-NONCANONICAL-SELECTED-ZERO-READ`<br>`S027-0032-SC-DAMAGE-NONCANONICAL-SELECTED-ZERO-LENGTH`<br>`S027-0032-SC-DAMAGE-NONCANONICAL-SELECTED-ZERO-PREFIX`<br>`S027-0032-SC-DAMAGE-NONCANONICAL-SELECTED-ZERO-TRAIL` | `destructible-damage-noncanonical-selected-zero.hex` | 12 | selected packed GUID octet is zero; decodes as zero and canonical write equals minimum fixture's independent `WRITE` case | same |
| `S027-02B8-SC-AREA-MESSAGE-HELLO-READ`<br>`S027-02B8-SC-AREA-MESSAGE-HELLO-WRITE`<br>`S027-02B8-SC-AREA-MESSAGE-HELLO-LENGTH`<br>`S027-02B8-SC-AREA-MESSAGE-HELLO-PREFIX`<br>`S027-02B8-SC-AREA-MESSAGE-HELLO-TRAIL` | `area-trigger-message.hex` | 10 | count 6; raw ASCII `Hello`; final NUL | `area_trigger_message_preserves_counted_raw_bytes_and_exact_length` |
| `S027-02B8-SC-AREA-MESSAGE-EMPTY-READ`<br>`S027-02B8-SC-AREA-MESSAGE-EMPTY-WRITE`<br>`S027-02B8-SC-AREA-MESSAGE-EMPTY-LENGTH`<br>`S027-02B8-SC-AREA-MESSAGE-EMPTY-PREFIX`<br>`S027-02B8-SC-AREA-MESSAGE-EMPTY-TRAIL` | `area-trigger-message-empty.hex` | 5 | count 1; empty content plus final NUL | same |
| `S027-02B8-SC-AREA-MESSAGE-RAW-BYTES-READ`<br>`S027-02B8-SC-AREA-MESSAGE-RAW-BYTES-WRITE`<br>`S027-02B8-SC-AREA-MESSAGE-RAW-BYTES-LENGTH`<br>`S027-02B8-SC-AREA-MESSAGE-RAW-BYTES-PREFIX`<br>`S027-02B8-SC-AREA-MESSAGE-RAW-BYTES-TRAIL` | `area-trigger-message-raw-bytes.hex` | 8 | count 4; content `[FF, 00, 80]` plus final NUL | same |
| `S027-02B8-SC-AC-MULTILINE-MISMATCH-READ` | `area-trigger-message-ac-multiline-mismatch.hex` | 8 | Source-derived malformed AC output for `A\nB`: count 2, counted bytes `A 0A`, extra suffix `B 00`; local decoder reports invalid final NUL | `area_trigger_message_rejects_azerothcore_multiline_c_string_suffix` |

The final malformed-output row is a source-derived witness, not an accepted
native fixture or independent proof of native rejection. The 35 valid body
fixtures remain the compatibility fixture denominator. The fourteen added
full-GUID boundary literals exercise Guid(0) and Guid(u64::MAX) independently
for every admitted body that carries a full GUID; packed-GUID cases do not stand
in for these full-width fields. Table entries are full
operation IDs; read/write/length/prefix/trail cases that share a literal have
distinct IDs.

Every accepted fixture has literal read assertions and independently
constructed write assertions. All 35 valid fixtures receive strict-prefix and
trailing-byte rejection tests, including count-feasibility cases. Zero-ID
fixtures independently test read, write, and length for animation, area-trigger,
and sound u32 values. The separate
`S027-02B8-SC-AC-MULTILINE-MISMATCH-READ` source-derived malformed witness is
not an accepted native fixture; its named test verifies local final-NUL rejection
without claiming how the native outer dispatcher handles it. Additional
malformed sized-NUL cases have operation IDs
`S027-02B8-SC-AREA-MESSAGE-ZERO-COUNT-READ`,
`S027-02B8-SC-AREA-MESSAGE-TRUNCATED-SPAN-READ`,
`S027-02B8-SC-AREA-MESSAGE-MISSING-TERMINATOR-READ`,
`S027-02B8-SC-AREA-MESSAGE-OVERLONG-COUNT-READ`, and
`S027-02B8-SC-AREA-MESSAGE-TRAILING-BYTES-TRAIL`; they test zero count,
truncated declared span, missing terminator/nonzero final byte, overlarge
count and trailing bytes.
The 8000-byte content regression exceeds pinned generated reader's 7999-byte
content ceiling; its structured-case IDs are
`S027-02B8-SC-AREA-MESSAGE-8000-CONTENT-READ`,
`S027-02B8-SC-AREA-MESSAGE-8000-CONTENT-WRITE`,
`S027-02B8-SC-AREA-MESSAGE-8000-CONTENT-LENGTH`, and
`S027-02B8-SC-AREA-MESSAGE-8000-CONTENT-BOUNDARY`; it has direct
constructor/write/read expectations.
`gameobject_id_newtypes_keep_distinct_namespaces_and_all_u32_bits` verifies
public `new`/`value` observations at `u32::MAX`; all four body codecs also take
and return their own ID type while independent zero, asymmetric, and maximum
literals verify unchanged wire bytes. This API-only regression needs no new
wire fixture. The arbitrary-input property checks no-panic behavior and, for
every valid literal fixture, successful decode, encode/length agreement, and
re-decode.
Packed-GUID canonicalization is compared by decoded meaning. Structured
properties cover arbitrary packed GUIDs, signed i32 changes, and u32 spell IDs.
Fuzz infrastructure remains unavailable; property tests are not fuzz assurance.
No client/server execution or native capture is claimed.
