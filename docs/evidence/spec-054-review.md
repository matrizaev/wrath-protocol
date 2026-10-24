# SPEC-054 achievement source and native review

Owner: [implemented SPEC-054](../../specs/implemented/SPEC-054-achievements.md).
Fixture index: [SPEC-054 independent bodies](../../tests/fixtures/spec_054/README.md).

## Pins and review method

- Repository revision at review start: `1b06f97579c3872b51678fcfc67d69697782b4c8`.
- Native client: unmodified 3.3.5a build 12340, PE32 i386, SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
  Reused `.upstream/native-12340/client-12340.text.disassembly.txt`, original
  cached PE, handler map, and `.upstream/native-12340/extract-message-evidence.py`;
  LLVM `llvm-objdump` 18.1.3. The original image was not executed or
  redisassembled for this review.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.

Native conclusions below come from reviewed instructions and control flow;
static names, opcode literals, cached indexes, and reconstructed C++ are
navigation/corroboration, not standalone wire proof. No live-client execution,
packet capture, framing, or EOF policy is claimed.

## Admitted message contracts

| Opcode / direction | Native build-12340 contract | wowdecomp and AzerothCore corroboration | wow_messages comparison / decision |
| --- | --- | --- | --- |
| `0x0468` S→C `SMSG_ACHIEVEMENT_EARNED` | `CGAchievementInfo::InitializeGame` registers handler at `0x005B6E01–0x005B6E06`; `Packet_SMSG_ACHIEVEMENT_EARNED` at `0x005B3020–0x005B315B` reads packed player GUID (`0x76DC20`), raw `u32` ID (`0x47B3C0`), raw packed-time word (`0x76CB60`), and raw `u32 silent` (`0x47B3C0`). Handler branches on silent as zero/nonzero; no wire validation. | wowdecomp `AchievementInfo.cpp::Packet_SMSG_ACHIEVEMENT_EARNED` at `0x005B3020` reads `SmartGUID`, ID, `WowTime`, and `silent`. AC `AchievementMgr.cpp::SendAchievementEarned` writes packed player GUID, ID, `AppendPackedTime`, and u32 zero (around line 765). | `smsg_achievement_earned.wowm` and generated Rust agree on field widths/order, but attached source fixtures are absent. Raw ID, calendar bits, and final u32 retained. |
| `0x046A` S→C `SMSG_CRITERIA_UPDATE` | Handler registered at `0x005B6E11–0x005B6E16`; `Packet_SMSG_CRITERIA_UPDATE` at `0x005B3160–0x005B32E4` reads u32 ID, packed counter GUID, packed player GUID, u32 flags, packed-time u32, and two u32 timer fields. It forwards/stores raw flags and timer words. | wowdecomp handler at `0x005B3160` performs same reads and passes values into `UpdateCriteria`. AC `AchievementMgr.cpp::SendCriteriaUpdate` writes ID, packed counter/player, u32 timed flag, packed time, elapsed u32 and second elapsed u32 (around line 775); zero/one are sender values, not codec restrictions. | `smsg_criteria_update.wowm` uses `Bool32`/date abstractions. Native has no bool validation; flags, calendar, and both timer words stay raw. |
| `0x046B` C→S `CMSG_QUERY_INSPECT_ACHIEVEMENTS` | `Script_SetAchievementComparisonUnit` at `0x005B1AB0–0x005B1BAC` builds a packed GUID message, places `0x046B` in message metadata, and sends with `ClientServices::Send2` at `0x005B1B62`. This is a sender path, not inferred from a catalog literal. | wowdecomp `AchievementInfo_Scripts.cpp` at `0x005B1690` writes opcode and a `SmartGUID`, finalizes, and calls `Send2`. AC `WorldSession::HandleQueryInspectAchievements`, `MiscHandler.cpp:1590–1598`, reads `guid.ReadAsPacked()`. | Matching `cmsg_query_inspect_achievements.wowm` declares one packed GUID. Exact body is one packed GUID. |
| `0x046C` S→C `SMSG_RESPOND_INSPECT_ACHIEVEMENTS` | Handler registered at `0x005B6E21–0x005B6E26`; `Packet_SMSG_RESPOND_INSPECT_ACHIEVEMENTS` at `0x005B34A0–0x005B3603` reads packed player GUID, completed signed-ID/date records through a negative-ID terminator, then progress signed-ID/packed-counter/packed-player/four-u32 records through a second negative-ID terminator. | wowdecomp `AchievementInfo.cpp` handler at `0x005B34A0` mirrors this order. AC `SendRespondInspectAchievements` writes packed inspected-player GUID then calls shared `BuildAllDataPacket` (`AchievementMgr.cpp:2407–2412, 2418+`). | `smsg_respond_inspect_achievements.wowm` composes the same two arrays. The native handler establishes stream order and packed GUID use. |
| `0x047D` S→C `SMSG_ALL_ACHIEVEMENT_DATA` | Handler registered at `0x005B6E31–0x005B6E36`; `Packet_SMSG_ALL_ACHIEVEMENT_DATA` at `0x005B32F0–0x005B3498` reads completed IDs as signed i32 until `< 0`, then performs a separate progress-ID read and second `< 0` loop. Completed record is ID + packed time. Progress record is ID + packed counter + packed player + flags u32 + packed time + two timer u32s. No count exists. | wowdecomp `AchievementInfo.cpp` at `0x005B32F0` shows both loops and field order. AC `SendAllAchievementData`/`BuildAllDataPacket` (`AchievementMgr.cpp:2400–2404, 2418+`) emit completed records, `int32(-1)`, progress records, and another `int32(-1)`. | `smsg_all_achievement_data.rs` delegates to `read_achievement_done` and `read_achievement_in_progress`; those helpers stop only on `u32::MAX`, while native stops on any signed-negative ID. Native controls: decode any high-bit marker and preserve its exact word. The generated `Bool32` progress field is also narrower than native raw-u32 handling. |
| `0x0498` S→C `SMSG_SERVER_FIRST_ACHIEVEMENT` | `CGChat::InitializeGame` registers at `0x0050F3D9–0x0050F3DE`; handler `CGChat__OnServerFirstAchievement` at `0x0050B010–0x0050B0E1` reads NUL name using `GetString(dest, 0x60)`, full eight-byte GUID (`0x47B400`), achievement u32, and link u32 (`0x47B3C0`). Handler tests full u32 link for zero/nonzero. Cached helper `0x47B480` copies through NUL within destination width; a name needs at most 95 content bytes plus NUL to leave later fixed fields readable. | wowdecomp `ChatFrame.cpp::OnServerFirstAchievement` declares `char name[96]`, full `WOWGUID`, ID u32, and `linked` u32; native trace confirms its `GetString`/GUID/scalar sequence. AC `AchievementMgr.cpp:732–749` writes NUL string, full GUID, ID, and u32 link values 0 and 1 (including a later zero patch). | wowm declares `AchievementNameLinkType` as u8 and generated Rust reads/writes one byte. Generated `read_inner` also uses generic `read_c_string_to_vec` plus UTF-8 `String`, unlike native's 96-byte destination and byte-oriented reader. Native u32 and AC u32 writers override the one-byte candidate. Local codec uses raw bounded `WireCString`, lossless u32, preserves zero/nonzero branches, and tests a value above 255. |
| `0x049E` S→C `SMSG_CRITERIA_DELETED` | Handler registered at `0x005B6E41–0x005B6E46`; `Packet_SMSG_CRITERIA_DELETED` at `0x005B36F0–0x005B37C0` reads one u32 ID. | wowdecomp handler at `0x005B36F0` reads a u32; AC criteria deletion sends a u32 at `AchievementMgr.cpp:506` and `2195`. | wowm declares one u32. Raw ID retained. |
| `0x049F` S→C `SMSG_ACHIEVEMENT_DELETED` | Handler registered at `0x005B6E51–0x005B6E56`; `Packet_SMSG_ACHIEVEMENT_DELETED` at `0x005B3610–0x005B36E7` reads one u32 ID. | wowdecomp handler at `0x005B3610` reads a u32; AC achievement deletion sends a u32 at `AchievementMgr.cpp:499`. | wowm declares one u32. Raw ID retained. |

Additional pinned generated-code findings are adjudicated by native helper
instructions:

- Calendar fields are read as one u32 at native `0x76CB60`, then passed to
  `0x76C970`, which extracts packed fields and maps all-ones component values to
  `-1`; it has no invalid-date rejection path. In contrast,
  `wow_world_base/src/manual/shared/datetime_vanilla_tbc_wrath.rs::DateTime::try_from`
  validates month/day/weekday and may reject raw words accepted by the native
  field reader. Local `PackedCalendarTime` preserves every input bit without
  Gregorian validation or normalization.
- `wow_world_messages/src/util/functions/wrath.rs::read_achievement_done` and
  `read_achievement_in_progress` compare only against `u32::MAX`, while native
  signed `jl` branches accept every negative i32. The local codecs retain exact
  negative terminator words. The generated array helper converts its flags u32
  to `value != 0`, losing the original word; generated writing emits only 0/1.
  The standalone generated record reader also narrows to `bool`. Native stores
  the raw flags u32.
- Generated `smsg_all_achievement_data.rs::size` and
  `smsg_respond_inspect_achievements.rs::size` undercount: they use
  `done.len() * 4` although each completed record is eight bytes, and omit both
  four-byte sentinels. The write helpers emit full records and both sentinels.
  Local checked lengths match those writers; named regression
  `achievement_data_length_counts_full_records_and_both_terminators` checks
  independent empty, one-record, and inspect literals. The pinned wow_messages
  tree has no matching standalone achievement tests/fixtures; its generated
  print-testcase path panics for the two array fields, so those outputs are not
  treated as independent expected bytes.

`PackedCalendarTime` therefore preserves all u32 bits. GUIDs use the shared
packed/full `Guid` primitives. Standard server-side achievement array writers
emit `0xFFFFFFFF`; native receivers use any negative signed i32 as the
terminator. The implementation preserves both exact terminator words, while
constructors default to all-ones. Record IDs 0 through `0x7FFFFFFF` are
admitted; the sign-bit range is reserved by native sentinel semantics. No
application/game-content ID membership checks are made.

## `0x04A2` bounded catalog-only disposition

`CMSG_CHECK_LOGIN_CRITERIA` remains metadata-only: no codec, empty-body type,
fixture, or claim that traffic cannot occur.

- Native exhaustive exact-immediate census has one `0x04A2` hit and the cached
  handler map has zero registrations for it; no native client send path or
  receiver path is admitted. At `0x00910718`, the value is passed as the line
  argument to allocator cleanup call `0x008CFF30` in object teardown function
  `0x009106F0`. Its neighboring arguments include the source pointer at
  `0x00A97A44`; pinned PE RVA-to-file mapping resolves that pointer to
  `.rdata` bytes `..\\..\\src\\fmod_codec_fsb.cpp`. The same cleanup function
  passes other source-line values (`0x4A8`, `0x4AD`, `0x4B3`, `0x4BF`, `0x4C5`,
  `0x4CA`, `0x4D3`, and `0x4DD`) to the same release path and clears pointers.
  `0x04A2` here is source line 1186, not a packet opcode.
- Native `extract-message-evidence.py CMSG_CHECK_LOGIN_CRITERIA` reports zero
  function-name candidates, zero direct handler registrations, zero raw
  handler-map rows, one literal hit, and zero sends. The full cached `.text`
  literal census was reviewed for this exact hit; the bounded search is not a
  universal nonexistence claim.
- wowdecomp has no matching message handler/body path. Pinned wow_messages has
  no `CMSG_CHECK_LOGIN_CRITERIA` declaration or codec; its separate numeric
  `0x4A2` hit is `FIELD_NEGSTAT4` update-field index in
  `wow_message_parser/src/rust_printer/update_mask/vanilla_fields.rs`, not an
  opcode.
- AzerothCore `Opcodes.h`/`Opcodes.cpp` retains the name/value with
  `STATUS_NEVER`, `Handle_NULL`; no game handler or packet read path was found.
  This is corroboration, not sufficient alone for disposition.

Together, matching native no-endpoint review, no wowdecomp body path, and
AzerothCore/wow_messages catalog-only evidence close this row as reviewed
catalog-only/nonblocking for build 12340. No body layout is established.

## Exhaustive native literal-hit dispositions

`extract-message-evidence.py` outputs are exhaustive exact immediate hits for
each reviewed value; hit totals include non-wire constants. All hits have been
adjudicated against instructions/control flow:

| Opcode | Hits | Adjudication |
| --- | ---: | --- |
| `0x0468` | 2 | `CGAchievementInfo::InitializeGame` handler registration and `ShutdownGame` unregister; registration plus traced reader establishes S→C. |
| `0x046A` | 2 | Matching achievement handler registration/unregister. |
| `0x046B` | 1 | Packed-GUID sender `Script_SetAchievementComparisonUnit`; traced `Send2` establishes C→S. |
| `0x046C` | 4 | Handler registration/unregister; `0x0070AA43` is `subl $0x46C,%esp` stack allocation; `0x0093C6F8` passes line `0x46C` and source `..\\src\\fmod_output_dsound.cpp` to an allocation helper. |
| `0x047D` | 2 | Matching achievement handler registration/unregister. |
| `0x0498` | 3 | Chat handler registration/unregister; `0x00430A53` is `subl $0x498,%esp` stack allocation. |
| `0x049E` | 3 | Criteria-deletion handler registration/unregister; `0x007EA807` passes line `0x49E` and source `.\\FFXEffects.cpp` to an allocation helper. |
| `0x049F` | 2 | Achievement-deletion handler registration/unregister. |
| `0x04A2` | 1 | `0x00910718` allocator cleanup source-line argument described above; no message registration or send. |

The file-path disambiguations were checked in the identity-verified cached PE
`.rdata`; they do not require new native extraction artifacts.

### Focused-index and endpoint-candidate review

The extractor was run by both native name and numeric opcode for all nine rows,
including `--all-literals`. The filtered
`opcode-immediate-reference-index.tsv` has no rows for these values: its
transport-name filter misses the achievement handler/sender functions. That miss
was followed through the handler API/send-call indexes and exhaustive literal
cross-reference, not treated as absence. Direct registration hits establish the
seven S→C handler routes; `0x046B`'s only exhaustive hit is in
`Script_SetAchievementComparisonUnit` and its send-call index entry at
`0x005B1B62` establishes C→S. `0x04A2` has no handler/send entry and its one
exhaustive hit is the allocator source-line argument described above.

The exact-token function-name index produced: the matching receiver for
`0x0468`, `0x047D`, `0x0498`, and `0x049E`; three `0x046A` candidates
(`UpdateCriteria` at `0x005B2520`, `UpdateInspectCriteria` at `0x005B2CB0`, and
`OnCriteriaUpdate` at `0x005B3160`); and two `0x049F` candidates (`OnAchievementDeleted`
at `0x005B3610` and `OnCriteriaDeleted` at `0x005B36F0`). The `0x046A`
update routines are local state-update helpers, not opcode endpoints; only
`OnCriteriaUpdate` is registered for `0x046A`. `OnCriteriaDeleted` is the
separately registered `0x049E` handler, not a `0x049F` route. The index has no
name candidates for `0x046B`, `0x046C`, or `0x04A2`. Candidate names are not
wire proof; each endpoint disposition above follows instruction/control-flow
review and exhaustive literal-hit adjudication.

## Local contract and verification

The implementation lives in `src/world/messages/achievement/`, uses shared
checked `Reader`/`Writer`, `Guid`, `PackedCalendarTime`, and `WireCString`, and
has no feature-local byte engine or arbitrary sentinel-list cap. Each loop
consumes an i32 ID; completed records reserve their four-byte date before
allocation, and progress records require the 18-byte minimum after ID before
reading packed GUIDs/fixed fields. Every complete decoder rejects trailing
bytes. Writers compute checked lengths and reserve before serialization; failed
local output never escapes. Native and reference EOF behavior is not claimed.

The fixture index records 13 valid synthetic bodies (including separately
constructed writes), seven malformed literals, exact lengths, directions, and
expected fields/errors. `S054-0498-SC-SERVER-FIRST-MAXIMUM-NAME` independently
proves the valid 95-byte name plus NUL and full 16-byte suffix for both decode
and separately constructed encode. `S054-BAD-0498-SERVER-FIRST-NAME-96-BYTES`
contains 96 name bytes, a following NUL, and all 16 suffix bytes; the public
decoder rejects it.
`tests/spec_054.rs` has eleven focused tests and covers every admitted direction,
all strict prefixes and suffixes, exact writes, empty/one/multiple lists,
zero record/counter values, noncanonical terminators, stream order, raw u32 link
values, maximum name boundary, malformed stream placement/truncation, and
arbitrary-input/re-encode properties. Fixtures are independently constructed,
not captures or production-encoder output. The project has no approved fuzz
infrastructure; property tests are not fuzz assurance.
