# SPEC-017: Queries and template responses

Status: implemented. All33 inventory rows resolved: 25 admitted opcode rows,
26 directional body codecs (0216 has two), eight reviewed catalog-only /
nonblocking rows without codecs.

**Final delivery:** `world::messages::query` implements every admitted body,
including complete item/gameobject/creature templates and native19-slot inspect
updates. `tests/spec_017.rs` and `tests/spec_017_inspect.rs` cover independent
literal bytes, lengths, frame/direction metadata, conditional masks/selectors,
truncation/trailing failures and arbitrary/structured input. Eight exclusions:
0004/0005/0006/0007/04A0/04A1/04F4/04F5; exact pinned source/native review,
material literal disambiguation and bounded limitations are in
[native catalog dossier](../../tests/fixtures/spec_017/native-catalog-review.md).
These are not codec-supported. No original server binary, captures, native
exact-EOF guarantee or fuzz assurance claimed. Receiver-established syntax
resolves0058's signed count and0115's fixed19 slots/high bits; details below.

Local `make check` passes: nightly format, warning-denied all-target/all-feature
Clippy, all tests/doctests including13 architecture guards, warning-denied
rustdoc. No new dependency or lint exception. Shared `Writer::write_i32_le` is
introduced with item/inspect signed-word use. Reader/Writer, raw string, GUID
and float primitives remain single shared implementations. Caller-owned state
unchanged on returned errors; encode reserves/checks lengths before exposing
complete output. Hosted CI and fuzz infrastructure remain unavailable.

Review repair: ORACLE-017 now also tracks005B's marked-key/no-tail correction
and0244's arbitrary nonzero no-tail results, using existing named public
regressions and independent fixture IDs. Both catalog rows retain `Implemented`
and now expose `CorrectionRequired` rather than `LayoutCandidate`; independent
snapshot, public metadata assertions and coverage agree. Aggregate evidence
counts:822 layout candidates,15 corrections. No body contract changed.

Historical pass records below retain chronology, including superseded candidate
labels/counts and research questions. Final scope table, item/inspect contracts
and catalog dossier override those provisional states; they are not outstanding
gates. Independent fixture dossier records final provenance and test IDs.

Prerequisites: [SPEC-009](SPEC-009-wire-primitives-and-bounds.md), [SPEC-010](SPEC-010-world-opcode-catalogs.md), [SPEC-011](SPEC-011-world-framing.md). Numeric implementation order still applies.

## Goal

Cover assigned name, creature, gameobject, item, page, quest, corpse, time and other query payloads and responses.

## Scope

Own the following 33 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0004` | `CMSG_QUERY_OBJECT_POSITION` | C→S | reviewed catalog-only / nonblocking |
| `0x0005` | `SMSG_QUERY_OBJECT_POSITION` | S→C | reviewed catalog-only / nonblocking |
| `0x0006` | `CMSG_QUERY_OBJECT_ROTATION` | C→S | reviewed catalog-only / nonblocking |
| `0x0007` | `SMSG_QUERY_OBJECT_ROTATION` | S→C | reviewed catalog-only / nonblocking |
| `0x0050` | `CMSG_NAME_QUERY` | C→S | gt-layout |
| `0x0051` | `SMSG_NAME_QUERY_RESPONSE` | S→C | native-reviewed, corrected selectors; implemented |
| `0x0056` | `CMSG_ITEM_QUERY_SINGLE` | C→S | gt-layout |
| `0x0058` | `SMSG_ITEM_QUERY_SINGLE_RESPONSE` | S→C | native-reviewed signed count/full template; implemented |
| `0x005A` | `CMSG_PAGE_TEXT_QUERY` | C→S | gt-layout |
| `0x005B` | `SMSG_PAGE_TEXT_QUERY_RESPONSE` | S→C | native-reviewed; corrected high-bit missing selector; implemented |
| `0x005E` | `CMSG_GAMEOBJECT_QUERY` | C→S | gt-layout |
| `0x005F` | `SMSG_GAMEOBJECT_QUERY_RESPONSE` | S→C | native-reviewed; corrected 24-word data and key selector; implemented |
| `0x0060` | `CMSG_CREATURE_QUERY` | C→S | gt-layout |
| `0x0061` | `SMSG_CREATURE_QUERY_RESPONSE` | S→C | native-reviewed; full family word and key selector; implemented |
| `0x0115` | `SMSG_INSPECT_RESULTS_UPDATE` | S→C | native-reviewed19-slot receiver; implemented |
| `0x0147` | `SMSG_INSTANCE_LOCK_WARNING_QUERY` | S→C | gt-layout |
| `0x017F` | `CMSG_NPC_TEXT_QUERY` | C→S | gt-layout |
| `0x01CE` | `CMSG_QUERY_TIME` | C→S | gt-layout |
| `0x01CF` | `SMSG_QUERY_TIME_RESPONSE` | S→C | gt-layout |
| `0x0216` | `MSG_CORPSE_QUERY` | C↔S | both directions native-reviewed; corrected missing tail; implemented |
| `0x0243` | `CMSG_ITEM_TEXT_QUERY` | C→S | gt-layout |
| `0x0244` | `SMSG_ITEM_TEXT_QUERY_RESPONSE` | S→C | native-reviewed; corrected zero/nonzero result predicate; implemented |
| `0x02C4` | `CMSG_ITEM_NAME_QUERY` | C→S | gt-layout |
| `0x02C5` | `SMSG_ITEM_NAME_QUERY_RESPONSE` | S→C | native-reviewed; corrected u32 inventory and key selector; implemented |
| `0x02E2` | `CMSG_AREA_SPIRIT_HEALER_QUERY` | C→S | gt-layout |
| `0x04A0` | `CMSG_SERVER_INFO_QUERY` | C→S | reviewed catalog-only / nonblocking |
| `0x04A1` | `SMSG_SERVER_INFO_RESPONSE` | S→C | reviewed catalog-only / nonblocking |
| `0x04B6` | `CMSG_CORPSE_MAP_POSITION_QUERY` | C→S | gt-layout |
| `0x04B7` | `SMSG_CORPSE_MAP_POSITION_QUERY_RESPONSE` | S→C | gt-layout |
| `0x04F4` | `CMSG_SERVERINFO` | C→S | reviewed catalog-only / nonblocking |
| `0x04F5` | `SMSG_SERVERINFO` | S→C | reviewed catalog-only / nonblocking |
| `0x04F6` | `CMSG_WORLD_STATE_UI_TIMER_UPDATE` | C→S | gt-layout |
| `0x04F7` | `SMSG_WORLD_STATE_UI_TIMER_UPDATE` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](../CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Each response has its own not-found marker or conditional tail. High-bit ID sentinels, packed versus full GUIDs, localized strings, and fixed repeated fields must be field-table facts, not a generic found boolean inferred from object presence.
- Item/creature/gameobject/quest templates retain all Wrath stat, resistance, spell, socket, duration, model, flag, and localized-name fields in wire order. Do not import shorter vanilla/TBC tails.
- NUL strings and explicit-length strings are distinct; preserve integer IDs without requiring corresponding DBC rows. Query success does not establish application content validity.
- Catalog-only multiple-query/object-position/server-info forms require evidence for count, terminators and response shape before coding. Shared structures are listed in WIRE-TYPES.md.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](../CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Freeze found/not-found fixtures for every response family, including a high-bit missing-entry marker and an empty but present string.
- Use full nonzero template tails to catch omitted Wrath fields; test each fixed array's exact element count and every count/string truncation.
- Named regressions cover signed sentinels carried in unsigned words, packed/full GUID differences, localized string slots, and trailing-data rejection.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](../COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/QueryHandler.cpp`
- `src/server/game/Server/Packets/QueryPackets.cpp`

### Name request closure (0050; partial feature delivery)

Pinned wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
`wow_message_parser/wowm/world/queries/cmsg_name_query.wowm:3–5`
declares full GUID; `wow_world_messages/src/world/shared/cmsg_name_query_vanilla_tbc_wrath.rs::{read_inner,write_into_vec,size_without_header}`
reads/writes eight LE bytes and sizes eight. No attached source fixture.
Pinned AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
`src/server/game/Server/Packets/QueryPackets.cpp::NameQuery::Read`
reads full `ObjectGuid`; `QueryPackets.h::NameQuery` declares that field;
`Handlers/QueryHandler.cpp::HandleNameQueryOpcode` uses it for lookup.
Lookup restrictions are policy, not wire validity.

Original client build-12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`:
`.text` `0x009CB770..0x009CB791` supplies opcode `0x50` and zero
GUID flag to `DBCache__NameCache__constructor` (`0x00676270`);
name-cache constructor `0x00676298..0x006762A7` stores selected opcode
at `+0x3C` and flag at `+0x44`. `DBCache__NameCache__SendSingleQuery`
`0x00668CE0..0x00668D93` writes opcode via `0x0047B0A0`, then
request GUID words via full eight-byte writer `0x0047B100` at
`0x00668D1C..0x00668D27`, then sends at `0x00668D5C`.
Flag zero skips optional extra GUID at `0x00668D2C..0x00668D55`.
Pet-name writer `0x00668FB0` is a distinct cache; name overlaps alone
cannot assign its opcode to 0050. Extractor `--all-literals` yields 329
numeric hits (many stack offsets and constants); this positive writer proof
is not an exhaustive classification of other hits or indirect paths.
Contract: C→S full LE u64 GUID, exactly eight body bytes. No count,
selector, nested region or nonzero-ID restriction. Native sender does not
establish receiver EOF behavior; local complete decoder rejects tails.
Synthetic, not captured, `S017-0050-CS-FULL-GUID-{READ,WRITE,LENGTH,PREFIX,TRAIL,BOUNDARY}`:
`08 07 06 05 04 03 02 01`, GUID `0x0102030405060708`.
Public fixture `tests/fixtures/spec_017/name-request.hex`, test
`name_query_full_guid_exact_bytes_and_boundaries`; arbitrary and
structured properties supplement it. No fuzz infrastructure or native
capture claimed. Other rows remain pending.

### Server-time query closure (01CE/01CF; partial feature delivery)

Pinned wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
`wow_message_parser/wowm/world/queries/cmsg_query_time.wowm:3–7`
and shared `cmsg_query_time_vanilla_tbc_wrath.rs::{read_inner,write_into_vec,size_without_header}`
specify an empty request; attached test is Vanilla only. Wrath variant in
`smsg_query_time_response.wowm:20–28` and shared
`smsg_query_time_response_tbc_wrath.rs::{read_inner,write_into_vec,size_without_header}`
read/write/size two LE u32 words (eight bytes); its attached four-byte
fixture is explicitly Vanilla, not a Wrath fixture. Pinned AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`:
`Server/Packets/QueryPackets.h::TimeQuery::Read` is empty;
`QueryPackets.cpp::TimeQueryResponse::Write` appends `ServerTime` then
`TimeResponse` (two u32), and `Handlers/QueryHandler.cpp::HandleTimeQueryOpcode/SendTimeQueryResponse`
exercise both paths. Its calculation of the reset interval is application
policy, not a wire restriction.

Original build-12340 client SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`:
`CGQuestLog__EnterWorld` `0x005E6FA9..0x005E6FD7` writes opcode 0x01CE
via u32 store writer `0x0047B0A0`, then calls `ClientServices::Send` without
body writes. `CGQuestLog__Update` `0x005E6D79..0x005E6D9F` repeats the same
opcode-only send. `CGQuestLog__InitializeGame` `0x005E7261..0x005E7266`
registers 0x01CF to `CGQuestLog__OnQueryTimeResponse` `0x005E08A0..0x005E08E0`;
this reader calls LE-u32 reader `0x0047B3C0` twice before passing the two
words to `0x005DFF40`. Native reader does not prove exact EOF. Extractor
`--all-literals` finds eight hits each; other hits (including StaticDBLoadAll
and quest-log cleanup) have not all been traced, so this is positive endpoint
proof, not exhaustive negative classification. Body contract: zero-byte C→S
request; S→C `u32 server_time, u32 time_until_daily_reset` (8 bytes), raw
words, no selectors or counts. Local complete decoders reject trailing bytes.
Independent synthetic fixture `S017-01CE-CS-EMPTY-{READ,WRITE,LENGTH,TRAIL}`
and `S017-01CF-SC-TWO-WORDS-{READ,WRITE,LENGTH,PREFIX,TRAIL,BOUNDARY}`
(`78 56 34 12 fe dc ba 98`) exercise both directions; not captures.

### Corpse query reviewed contract (0216, both directions)

Pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`;
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`; native executable
SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Inspected wow_messages `queries/msg_corpse_query_{client,server}.wowm`,
shared `msg_corpse_query_client_vanilla_tbc_wrath.rs` and Wrath
`msg_corpse_query_server.rs::{read_inner,write_into_vec,size}`. No applicable
attached fixture. Request empty. Reference incorrectly places final unknown u32
outside found branch, requiring five-byte missing reply. AC
`Handlers/QueryHandler.cpp::HandleCorpseQueryOpcode:226–272` ignores request
body, emits one-byte zero for missing, otherwise one + map u32 + three float
words + corpse-map u32 + unknown u32 (25 bytes). Map lookup/entrance substitution
and unknown zero are sender policy.

Native extractor rerun with exhaustive literal output. Positive request sender
`CGGameUI__UpdateCorpseLocation` `00524AB3..00524AE1` constructs opcode 0216
via `0047B0A0` and sends without body writes. Registration `0052B569..0052B56E`
selects shared `00526530`. Dispatch `00526680..00526697` subtracts 0216;
byte table `00526F24` first byte is zero and jump table `00526EF0` entry zero
is `005266F2`. Reader `005266F2..00526741` consumes u8; zero jumps to
`00526787` without further reads; nonzero reads u32, three float words via
`00401190..004011BE` (three calls to `0047B440`), then two u32 words.
Both return paths end without another wire read. This independently resolves
reference's misplaced final word; native predicate is zero/nonzero, not enum
membership. Preserve nonzero result octet and raw map/float/unknown words.
No native exact-EOF claim: local complete decoder rejects tails. No counts,
allocations or nested variable regions. Empty request; reply exactly 1 or 25.
Other seven-literal sweep hits are not certified exhaustive endpoint exclusions.

Independent synthetic fixture IDs `S017-0216-CS-EMPTY-*`,
`S017-0216-SC-MISSING-*` (`00`), `S017-0216-SC-FOUND-*`
(`01 78 56 34 12 00 00 80 3f 00 00 00 80 01 00 c0 7f ef cd ab 89 40 30 20 10`).
No captures or fuzz assurance. Test all nonzero octets, every strict prefix,
trailing data, raw high words, signed zero and NaN payload.

### Item-name request reviewed contract (02C4)

Same source/native pins as above. Inspected `.wowm`
`queries/cmsg_item_name_query.wowm` and shared
`cmsg_item_name_query_vanilla_tbc_wrath.rs::{read_inner,write_into_vec,size_without_header}`:
u32 item then full LE GUID; exactly 12 bytes; no attached test. AC
`ItemHandler.cpp::HandleItemNameQueryOpcode:1061–1065` reads u32 then skips
u64, agreeing in widths/order. Content lookup is application policy.
Native constructor call `009CB6E0..009CB6FC` initializes item-name cache
`00C5D7A0` with opcode 02C4 and GUID flag one. Constructor
`00675F08..00675F17` stores opcode at +3C and GUID flag at +44. Its query
path `0067C469..0067C46C` passes cache to writer `00668AD0..00668B73`;
`00668AFE/00668B0D` write opcode/item via u32 helper, and flag-selected
`00668B12..00668B33` writes full GUID via `0047B100` (zero GUID if no
valid pointer). Send at `00668B3F`. Positive sender resolves C→S, with no
nonzero/content restriction or counts. Complete decoder rejects tails;
server-native EOF behavior unknown. Independent synthetic
`S017-02C4-CS-FIXED-*`: `78 56 34 12 08 07 06 05 04 03 02 01`, 12 bytes.

Additional response research (not implementation permission): registration
`00635B63..00635B68` selects `006351D0`, which passes single-item flag one
to `0067C570`. Key reader `0067C5A3..0067C5D2` tests high bit; marked keys
skip unpack. Ordinary branch calls `0098D8C0` at `0067C68D`; unpack
`0098D8DE..0098D8FE` reads CString then **u32**, matching AC
`HandleItemNameQueryOpcode` response writer but contradicting shared reference
`smsg_item_name_query_response_tbc_wrath.rs`'s **u8** inventory type. A 400-byte
local name buffer is not an established wire cap. No response codec or high-bit
sender/capture claim added here. Response branch closure/fixtures remain needed.

### Name reply reviewed contract (0051)

Same pins. Inspected wow_messages `queries/smsg_name_query_response.wowm`
Wrath declaration and `world/wrath/smsg_name_query_response.rs` read/write/size:
packed GUID, forced zero result, two CStrings, three octets, 0/1 declined
selector and five selected strings. Attached fixtures are Vanilla, not Wrath.
AC `Server/Packets/QueryPackets.{h,cpp}::NameQueryResponse::Write` writes
packed GUID, raw u8 NameUnknown; any nonzero returns immediately. Zero writes
two strings, race/sex/class u8, raw u8 Declined, five strings if nonzero.
`HandleNameQueryOpcode/SendNameQueryResponse` exercise writer. ByteBuffer
strings append raw bytes + NUL; ObjectGuid packed helper follows presence mask.

Native registration `00635BA4..00635BA6` selects `ReceiveName` `006357D0`.
`006357FD` reads packed GUID via `0076DC20`; `00635817..00635830` reads
result octet and separates zero, two, three and other nonzero values. Every
nonzero branch reaches `006359B4` without further wire reads: results two
and three have distinct cache effects, not different wire tails. Zero branch
`006358BD..0063591C` reads two CStrings and race/sex/class/declined u8.
`00635921..00635960` tests declined against zero; nonzero reads exactly five
CStrings (loop offset increments 0x40 until 0x140). Cache allocation buffers
48/256/64 bytes are not native wire limits. Shared reader `0047B480` consumes
NUL strings; packed GUID `0076DC20..0076DC7F` consumes selected octets.
No content-catalog, UTF-8 or arbitrary generated 1806-byte cap. Native EOF
policy unestablished; local complete decoder rejects tails.

Frozen body: packed GUID + nonzero result only (minimum 2), or packed GUID +
zero + two CStrings + three raw octets + declined selector (minimum 8), then
five CStrings iff declined nonzero. Preserve nonzero selectors rather than
normalize. Independent synthetic `S017-0051-SC-{MISSING,PRESENT,DECLINED}-*`
fixtures include GUID 0x0100000000000008 (`81 08 01`), raw strings and unequal
selected names. Sparse GUID selected-zero bytes canonicalize as shared Guid.
No captures/fuzz assurance. Full fixture/error/property matrix required.

### Reviewed response contracts: 02C5, 005F, 0061

Pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, original
12340 image SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Extractor rerun uncapped with `--all-literals --max-refs 100000` for all three.
Native registration 00635B47..00635B68 selects 00635190 (61), 006351B0
(5F), 006351D0 (2C5). Each callback supplies single-item flag one, so no
leading item count. AddItems 0067B840 (creature), 0067BEE0 (gameobject),
0067C570 (item-name) read u32 key; bit31 selects missing, skipping unpack;
ordinary keys call corresponding unpacker. Missing is exactly four bytes.
Notification callbacks receive cache key/object, not wire reader. Native
receiver branches establish this syntax without requiring an independently
observed server sender for every key. AC emits missing 61/5F; its item-name
handler emits only present replies. No claim of observed missing 2C5 sender.

02C5: `ItemHandler.cpp::HandleItemNameQueryOpcode:1061–1082` emits u32 key,
raw CString, **u32** inventory type. Native `0098D8C0..0098D908` agrees;
`0098D890..0098D8B2` independently writes CString/u32. wow_messages
`queries/smsg_item_name_query_response.wowm:8–14` and shared
`smsg_item_name_query_response_tbc_wrath.rs::{read_inner,write_into_vec,size}`
incorrectly use u8 inventory type, mandatory tail, UTF-8 and 261-byte cap.
No applicable attached fixture. Frozen present length = 9 + name bytes;
missing length 4. Preserve raw inventory word, including unknown/high bits.
All eight literal hits reviewed: 006355EE/00635B63 clear/register; 005383FB
and 0053842F pass diagnostic line to 005326D0 (varargs forwarding to 0081AC90),
0054B317/006CCEB7 pass UI-error ID to 005216F0, 005F7A6E is source-line
argument to free helper 0076E5A0, 009207E1 is allocation source-line argument
to 008CFDA0 (pool allocator, 008CFDA0..008CFE86), not opcode writers.

005F: AC `QueryHandler.cpp::HandleGameObjectQueryOpcode:166–224` plus
`SharedDefines.h::MAX_GAMEOBJECT_DATA=24`, GameObjectData.h quest count six.
Native `GameObjectStats_C__Unpack` 0098D750..0098D886 reads u32 type/display,
four CStrings, icon/caption/unknown CStrings, **24 u32 data**, one float
word, six u32 quest items. Loops 0098D841..0098D857 (24) and
0098D867..0098D87E (6). Native writer 0098D680..0098D746 agrees, including
24-word loop. wow_messages Wrath declaration and
`smsg_gameobject_query_response.rs::{read_inner,write_into_vec,size}`
incorrectly specify six data words and choose presence by remaining size,
not high key bit; no attached fixture. Frozen present minimum 143 =
4 key + 8 type/display + 7 NULs + 96 data + 4 float + 24 quests.

0061: AC `QueryHandler.cpp::HandleCreatureQueryOpcode:88–164` and native
`CreatureStats_C__Unpack` 0098D4C0..0098D67A agree: four name CStrings,
subname CString, icon CString; u32 flags/type/family/rank, two kill-credit
u32, four display u32; two float words; raw racial-leader u8; six quest
u32; movement u32. Native four-name loop 0098D4D4..0098D535; scalar reads
0098D5B5..0098D63F; six-quest loop 0098D651..0098D667; final word
0098D669..0098D66F. Native converts nonzero leader locally; preserve wire
byte. wow_messages Wrath declaration and
`smsg_creature_query_response.rs::{read_inner,write_into_vec,size}` agree
on order/counts but truncate family to u8/closed enum and infer presence
from remaining size. Attached test is explicitly Vanilla, not Wrath.
Frozen present minimum 87 = 4 key + 6 NULs + 40 scalar/model bytes +
8 float bytes + 1 leader + 24 quests + 4 movement.

For all three: raw NUL strings, no content-membership, UTF-8 or destination
buffer cap; checked aggregate sizes, fixed arrays, no wire counts. Local
complete decoders reject tails; native EOF policy unknown. Independent
synthetic fixture IDs `S017-{02C5,005F,0061}-SC-{MISSING,PRESENT}-*`,
including nonzero full template tails, high family/inventory words, unequal
localized strings and float payloads. Not captures or fuzz assurance.

### Inspect-update receiver contract (0115; continuation decision)

Re-read original `006CDF30..006CE0BB` in full, including both early exits,
all 19 iterations, every submask bit, final reads and returns. Earlier demand
for an original server sender is not an independent syntactic ambiguity: native
receiver fixes low-19 slot selection and **does not** select records for bits
19..31. Preserve those bits as uninterpreted metadata with no selected records;
never copy WPP's 32-slot loop. This decision admits receiver-established wire
syntax, not observed high-bit server output. No native server/capture claimed.
Exact EOF remains local complete-decoder policy, as for other query replies.

Both mandatory pins inspected: wow_messages has no Wrath 0115 body/codec/test;
Vanilla `item/smsg_inspect.wowm` and `vanilla/smsg_inspect.rs` are full-GUID
version-1-only, not applicable. AC `Opcodes.h:307`, `Opcodes.cpp:408` is
server metadata only; repository-wide body search finds no 0115 writer.
`MiscHandler.cpp::HandleInspectOpcode` sends 03F4, not 0115. Supplemental
WPP pin/functions and all eleven native literal classifications remain as
recorded below; agreement is limited to low-19 nested field order, not high-bit
semantics. Original receiver overrides WPP's higher-slot interpretation.

Frozen S→C: packed GUID, u32 outer mask; for each set bit 0..18, ascending:
i32 raw item ID (retain sign, do not negate), u16 enchantment mask, one u16
per selected bit 0..15 ascending, u16 unknown, packed creator GUID, u32 unknown.
Native `006CDF70..006CE05C` iterates exactly 19; `006CDFC4..006CDFEC`
shifts u16 submask through highest set bit; `006CDFEE..006CE04A` reads
unconditional u16/GUID/u32. No selector changes these terminal fields. Minimum
body five bytes, each selected slot minimum13 plus two bytes per enchantment
and packed GUID's nonzero octets. Maximum body 1020 (9+4+19*(4+2+32+2+9+4)).
GUID mismatch and null cache are application-local discard paths, **not** short
wire forms. Decode complete structure without application GUID/cache context.
Masks derive from fixed optional arrays; independent raw high13 bits retained.
Fixed arrays bound all loops; check minimum selected-slot/enchantment feasibility
before nested reads. No wire-driven dynamic allocation except final encoding.

Independent synthetic `S017-0115-SC-{EMPTY,SPARSE,FULL,HIGH-MASK}-*` fixtures:
zero mask, unequal slots0/18, enchantment bits0/15, negative/minimum IDs,
unknown full words, sparse/full GUIDs, every prefix/trailing byte and canonical
selected-zero GUID regression. These test reviewed syntax, not captured traffic.
Earlier provisional sender/high-mask questions below are superseded by this
explicit receiver-based contract; no catalog-only exclusion for 0115.

### Supplemental literal disambiguation at completion

Same source/native pins; full disassembly hash rechecked as
`cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
Earlier unclassified 02E2 literal008F8D1B is allocator source-line input:
008F8D0C..008F8D2B passes block, file00A97238, line02E2 and zero to
008CFF30..008CFFE9. Full allocator loop/return does not interpret line as
opcode; catalog dossier records its callback-argument trace.

0147's other literals:00633DEC belongs to sequential StaticDBLoadAll source
lines0145/0146/0147/0148 with fixed file pointer00A26E8C, not packet builder;
0072B594 passes UI error ID to005216F0;007FEE0F forwards local script-signal
ID to0060BF60..0060BFD4, which resolves unit tokens and passes event/format
arguments to0081B530..0081B548;00921C95 passes allocator source-line to
008CFF30 after unlinking a node. None adds0147 wire fields.
0216's other candidates:00571CA1 allocates mail record via0076E540 with
source line0216;006C74F4 frees string storage via0076E5A0 with source line;
006CCA38 sets UI error ID passed by006CCA8A..006CCAD6 to005216F0, not a
message writer;007DC691 selects script signal0216/0217 via00615020..00615041.
The latter forwards zero GUID + event ID to Script_SendUniqueSignal006143F0,
not a packet CDataStore. Positive request/register paths remain as reviewed.

01CF's006346F4 is sequential DB-load source line;005E764B/005E7AD5/
005E7BD6 call FrameScript_SignalEvent0081B530..0081B548 with01CF as event ID,
forwarding varargs to0081AC90.00757123 passes it as source-line to GUID/type
lookup004D4DB0..004D4E01.0073D121 supplies animation-local virtual-method
argument before duration lookup0082CED0, not opcode word writer.01CE's
004729E8 is realloc source-line (008D0280..008D02A4);0049E43E is allocation
source-line (0076E540);005A963F is object lookup source-line (004D4DB0).
006346E3 is DB source-line.006E5671/006E5D9B use01CE as callback user data
in object-mirror registration004D5A80..004D5B33/unregistration004D5B40..004D5B9B,
not transport handler registration. Callback006CDDD0..006CDDEF forwards that
user data to0081B530 as script event ID. These are not new query bodies.
No universal whole-program or capture claim follows from literal classification.

### Historical implementation and verification (superseded by final delivery)

Latest continuation implements `query/{item_name_response,gameobject_response,
creature_response}.rs` from reviewed contracts above: 23 opcode rows / 24
bodies; 50 focused public tests. Independent present/missing literals, full
24-word data and six-item tails, unknown full-width family/inventory/type words,
raw strings/float bits/leader octets, exact lengths/frames/directions, all
representative prefixes, marked constructors, tails, zero/max keys and
arbitrary/structured properties. No new dependency, lint exemption or shared
byte engine. Catalog status/expected snapshot retain corrections. Remaining:
0004/0005/0006/0007, 0058, 0115, 04A0/04A1/04F4/04F5. No unresolved
catalog candidate is promoted; no archive or feature-completion claim.
Local `make check` passes: nightly formatting, warning-denied all-target/
all-feature Clippy, tests/doctests (including 13 architecture tests), rustdoc.
Hosted CI and fuzz infrastructure remain unavailable.

Earlier continuation adds `item_name_request.rs` with independent S017-02C4-CS-FIXED fixture,
all prefixes/trailing data, raw maxima/zero, frame/direction assertions and
arbitrary/structured properties. Current total: 20 opcode rows, 21 bodies,
43 public tests. Item-name response remains unimplemented; native u32 inventory
width correction and marked-key branch findings recorded above, without claiming
an independently observed high-bit sender.

Continuation adds `name_response.rs`, `corpse_request.rs`, `corpse_response.rs`
from reviewed tables above. Seven new public fixture/property tests bring
SPEC-017 to 40 passing tests and 19 implemented opcode rows (20 bodies).
All 255 nonzero name-result, declined-selector and corpse-result octets are
tested. Native predicate corrections recorded as ORACLE-017; independent literal
files, every representative prefix, trailing bytes, packed GUID canonicalization,
long/raw names, IEEE-754 words and structured/arbitrary inputs are covered.
Checked five-string minimum feasibility before selected-string allocation;
aggregate size arithmetic checked before reservation; no caller state changes
or partial output on returned errors. No dependencies, lint exceptions or
shared byte-kernel changes. Direction metadata for 0216 now admits both reviewed
directions. Catalog snapshot and exact aggregate counts updated for corrected
metadata; no guard weakened. Focused tests, 13 architecture tests and local
`make check` pass. Hosted CI and decoder fuzz infrastructure remain unavailable.

Earlier partial delivery: eight additional bodies are implemented under `src/world/messages/query/`:
`item_request.rs`, `gameobject_request.rs`, `creature_request.rs`,
`npc_text_request.rs`, `item_text_request.rs`, `item_text_response.rs`,
`corpse_map_request.rs`, `corpse_map_response.rs`. Reviewed tables below
preceded implementation. Shared checked Reader/Writer, Guid, F32Bits and
WireCString are reused; no dependency or byte-kernel addition. Fixed arrays
and bounded raw strings own their representations. Item-text nonzero results
use NonZeroU8; selected zero always includes GUID and text. All errors leave
caller input/state unchanged and expose no partial output.

`tests/spec_017.rs` has 33 passing public fixture/property tests; architecture
has 13 passing tests. `make check` passes locally (nightly format, all-target /
all-feature Clippy, all-feature tests/doctests, warning-denied rustdoc).
An initial full run exposed stale catalog codec-status expectations; updated
both actual metadata and corresponding SPEC-010 fixture to reflect implemented
bodies, retaining numeric/name/direction/evidence expectations. No test or guard
was weakened. Hosted CI and fuzz infrastructure remain unavailable.

Earlier-pass remaining rows (superseded by latest continuation):
0004/0005/0006/0007, 0058, 005F, 0061, 0115, 02C5, 04A0/04A1, 04F4/04F5. No unreviewed
catalog-only candidate was promoted. 0115 still has its positive native reader
and unresolved complete-contract obligations documented below.

### Item-template continuation contract (0058)

Continuation rechecked both pinned oracles and full original unpack/pack paths.
Native receiver is sufficient positive wire evidence; a separate original server
binary is not required to establish its syntactic signed-count predicate. AC's
normal nonnegative counts agree; negative counts are native receiver/cache-writer
representations, not claimed exercised AC output. Preserve signed count <= 0
with zero stat records; positive count selects exactly that many eight-byte
records. Do not interpret bit31 as a huge unsigned allocation or impose storage
capacity ten as wire validity. Native cache packer is not a network sender.

Registration `00635B74..00635B76` selects `ReceiveSingleItem` 006354D0;
`006354D6..006354DE` passes single-item flag one to 0067CBD0. This skips
leading count byte. `0067CC03..0067CC1F` reads key/tests bit31;
marked path `0067CC32..0067CC9D` performs cache/listener updates with no
unpack; ordinary `0067CCF0..0067CCFE` invokes 0098D910.
`0098D910..0098DDA7` reads complete template; `0098DDB0..0098E1E7`
independently packs same order and signed stat loop. No other wire selector.
Native helpers 0047B3C0/0047B440 consume four bytes; 0047B480 consumes NUL
strings. Destination capacities 400/1024 and cache-array ten are not wire caps.

Frozen S→C body: u32 key, bit31 => missing/no tail. Otherwise three raw u32
class/subclass/sound; four raw CStrings; 21 words display through container
slots in appendix order; i32 stat count; max(count,0) records (u32 kind/i32
value); two scaling u32; two (F32Bits min/max,u32 school); seven i32 armor/
resistances; u32 delay/ammo, F32Bits range; five (u32 spell/trigger,i32
charges/cooldown,u32 category,i32 category cooldown); u32 bonding; CString
description; 16 words page through totem in appendix order; three (u32
color/content); u32 socket bonus/gem/disenchant, F32Bits armor modifier,
u32 duration/limit/holiday. Minimum present 421 bytes; missing four.
After count, require checked 8*max(count,0) plus minimum 313-byte suffix
before allocation/iteration. Complete decoder rejects tails; native EOF
policy unestablished. Unknown catalog words, mask bits and float payloads
remain raw. AC spell cooldown/content-selection branches all emit same six
words, so no spell-dependent wire selector exists.

Inspected pinned `smsg_item_query_single_response.wowm:836–922`, Wrath Rust
`read_inner/write_into_vec/size`, shared.rs itemstat/itemdamagetype/itemspells/
itemsocket read/write helpers; no applicable attached fixture. Reference
incorrectly infers presence by remaining length, allocates unsigned stat count
before feasibility, narrows many catalog words and uses UTF-8 strings. AC
`ItemHandler.cpp::HandleItemQuerySingleOpcode:389–547` and `ItemTemplate.h`
field widths confirm normal field order/counts; its reserve 600 and template
lookup/cooldown policies are not validity rules. Native resolves count conflict.
Independent synthetic IDs `S017-0058-SC-{MISSING,PRESENT,ZERO,NEGATIVE}-*`;
present uses unequal two stats, full nonzero nested tails and high catalog
words. No capture or fuzz claim. This freezes 0058 before implementation.

Earlier research, superseded by signed-count decision above:

Inspected AC `ItemHandler.cpp::HandleItemQuerySingleOpcode:389–547`,
wow_messages `queries/smsg_item_query_single_response.wowm:836–922` and
Wrath reader's scalar/count/nested paths, and original
`ItemStats_C__Unpack` `0098D910..0098DDA7`. Additional discrepancy:
stat-count word read at `0098DA81..0098DA87` is tested with **signed**
`jle` at `0098DAB3..0098DAB6`; positive loop uses signed `jl`
`0098DADD..0098DAE3`. Negative words skip stat records in this reader,
unlike reference's u32 loop. Local cache writer `0098DEFE..0098DF44`
writes raw count and uses the same signed condition; it is not a native
server sender. AC emits u32 count and checks template content elsewhere.
Do not import a ten-record cap from native storage or assume every high
count bit selects billions of entries. Native reads full class/subclass/
sound words, four strings; two damage triples, seven resistances, five
six-word spell records, description and three sockets/seven final words.
Signed-count validity and sender applicability still require reconciliation;
no 0058 fixture or codec admitted here. Preserve this concrete discrepancy
rather than repeating the earlier generic template-layout candidate.

### Additional reviewed fixed contracts (0056/005E/0060/017F/0243/04B6/04B7)

Pins remain wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, native image
SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Reran extractor for all 33 assigned names with `--all-literals --max-refs
100000`; saved uncapped results locally. Reviewed full `.text` windows below,
not merely symbol names. These positive endpoints establish fixed contracts;
remaining literal occurrences and catalog-only rows still need bounded review.

| Opcode/direction | Frozen complete body | Native instructions | Pinned AC operational path |
| --- | --- | --- | --- |
| 0056 CS | u32 item ID (4 bytes) | constructor call `009CB710..009CB731` selects 56 and GUID flag zero; `00676038..00676047` stores opcode/flag; `00668B80..00668C29` writes opcode then u32 and skips GUID | `Handlers/ItemHandler.cpp::HandleItemQuerySingleOpcode:389–394` reads u32 |
| 005E CS | u32 entry, full u64 GUID (12) | `009CB6B0..009CB6CE` selects 5E and flag one; `00675DD8..00675DE7` stores them; `00668A20..00668AC9` writes opcode, u32, full GUID, sends | `QueryHandler.cpp::HandleGameObjectQueryOpcode:166–173` reads u32/full GUID |
| 0060 CS | u32 entry, full u64 GUID (12) | `009CB680..009CB69E` selects 60 and flag one; `00675CA8..00675CB7` stores them; `00668970..00668A19` writes opcode, u32, full GUID, sends | `QueryHandler.cpp::HandleCreatureQueryOpcode:88–95` reads u32/full GUID |
| 017F CS | u32 text ID, full u64 GUID (12) | `009CB740..009CB761` selects 17F/flag one; `00676168..00676177` stores them; `00668C30..00668CD9` writes opcode, u32, full GUID, sends | `QueryHandler.cpp::HandleNpcTextQueryOpcode:274–284` reads u32/full GUID |
| 0243 CS | full u64 item GUID (8) | `009CB890..009CB8B1` selects 243/flag zero; `006769B8..006769C7` stores them; `00669110..006691C0` writes opcode, full GUID, skips extra GUID, sends | `ItemHandler.cpp::HandleItemTextQuery:1461–1464` reads full GUID |
| 04B6 CS | u32 unknown (4) | `CGGameUI__GetCorpsePosition` `0051F521..0051F550` writes 4B6 then one u32 and sends | `Server/Packets/QueryPackets.cpp::CorpseMapPositionQuery::Read` reads u32 `unk`; handler ignores value |
| 04B7 SC | four F32Bits in order (16) | registration `0052B745..0052B74A` to shared `00526530`; opcode-minus-413 dispatch (documented above) selects `00526E4A..00526E8B`: three float words via `0047B5F0`, then fourth via `0047B440`; passes all to `00512BD0` | `QueryHandler.cpp::HandleCorpseMapPositionQuery:399–409` writes four floats (zero is policy) |

Native `0047B0A0..0047B0F0` stores four LE bytes and advances by four;
`0047B100..0047B157` stores two words and advances by eight. GUID-flag
branches choose zero GUID for absent/tagged pointers; this does not impose
nonzero validity. Float-array helper `0047B5F0` multiplies count by four;
there is no wire count here: caller supplies three. No conditional wire tail,
count or nested allocation in these seven fixed bodies. Local complete decode
rejects tails; native EOF policy remains unestablished.

Pinned wow_messages `.wowm` declarations in `world/queries/` and Rust
`read_inner/write_into_vec/size_without_header` agree on these contracts:
shared `cmsg_item_query_single_tbc_wrath.rs`,
`cmsg_gameobject_query_vanilla_tbc_wrath.rs`,
`cmsg_creature_query_vanilla_tbc_wrath.rs`,
`cmsg_npc_text_query_vanilla_tbc_wrath.rs`; Wrath
`cmsg_item_text_query.rs`, `cmsg_corpse_map_position_query.rs`,
`smsg_corpse_map_position_query_response.rs`. No attached fixture exists for
these applicable declarations. LE helpers/full GUID paths agree with AC
ObjectGuid and ByteBuffer scalar extraction. No content lookup, float-finiteness,
zero-constant or sender UI restriction becomes wire validity.

Independent synthetic fixture IDs:
`S017-{0056,005E,0060,017F,0243,04B6,04B7}-{CS or SC}-FIXED-{READ,WRITE,LENGTH,PREFIX,TRAIL,BOUNDARY}`.
Bodies: 0056/04B6 `78 56 34 12`; 005E/0060/017F
`78 56 34 12 08 07 06 05 04 03 02 01`; 0243
`08 07 06 05 04 03 02 01`; 04B7
`00 00 80 3f 00 00 00 80 01 00 c0 7f 00 00 80 ff`.
Last fixture retains negative zero, NaN payload and negative infinity, not
claims of observed native content. No captures/fuzz assurance claimed.

### Item-text response closure (0244)

Both mandatory pins above inspected: wow_messages
`queries/smsg_item_text_query_response.wowm:9–24` and Wrath
`smsg_item_text_query_response.rs::{read_inner,write_into_vec,size}` use
u8 result, zero => full GUID + CString, one => no tail. No source fixture;
reference 265-byte maximum/UTF-8 conversion is not native wire validity.
AC `ItemHandler.cpp::HandleItemTextQuery:1461–1481` emits zero + full GUID
+ string for found item, one alone for missing. ObjectGuid writes u64;
ByteBuffer string append includes one NUL.

Native registration `00635BFE..00635C03` selects opcode 244 and
`ReceiveItemText` `00635A40..00635AA9`. It reads u8 via `0047B340` at
`00635A5E`; `00635A63..00635A67` branches on zero/nonzero. Zero reads full
u64 via `0047B400` at `00635A6F`, CString via `0047B480` at `00635A82`,
then calls cache update `0067F680`; nonzero returns without more reads.
All nonzero result octets therefore have the same no-tail structure; preserve
the raw octet, rather than falsely rejecting 2..255 or canonicalizing to 1.
No matching exercised AC sender for 2..255 is claimed. Native 8000-byte
local destination and reference 265-byte limit are implementation details,
not admitted wire limits. Original EOF policy remains unknown.

Frozen SC body: zero + full GUID + raw NUL string (minimum 10 bytes),
or any nonzero result alone (one byte). Independent synthetic fixtures
`S017-0244-SC-{PRESENT,MISSING}-*`: respectively
`00 08 07 06 05 04 03 02 01 ff 00` (11 bytes) and `01` (one).
Present empty text is distinct from missing. Complete decoder rejects tails;
no content lookup, UTF-8 or item-ownership restriction. No capture claimed.

### Implementation-pass evidence triage (unresolved; no codec changes)

Read-only source revisions verified locally: wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. Native cache is the
identity-verified Windows build 12340 executable, SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`
(static disassembly, **not** packet captures). Checked the query declarations
and Rust world codec trees for all nine **Wrath names**: no matching Wrath body declaration,
codec, size computation or source test. There is a numeric-alias trap:
`wow_message_parser/wowm/world/item/smsg_inspect.wowm:1–5` declares
`SMSG_INSPECT = 0x0115` with a full GUID for version `1` only;
`wow_world_messages/src/world/vanilla/smsg_inspect.rs` is the corresponding
Vanilla codec. It is not the Wrath `SMSG_INSPECT_RESULTS_UPDATE` contract:
the original client reader first consumes a **packed** GUID and then the
conditional 19-slot region. Do not borrow the Vanilla one-field body. Checked AzerothCore
`src/server/game/Server/Protocol/Opcodes.{h,cpp}` and searched
`src/server/game` for body references outside opcode registration: no body
reader/writer for these nine; inbound entries use `STATUS_NEVER/Handle_NULL`.
These absences are not exclusion evidence by themselves.

Native `native-message-handler-map.tsv`, `opcode-immediate-reference-index.tsv`,
`opcode-function-name-candidates.tsv`, `opcode-literal-crossrefs.tsv`,
`extract-message-evidence.py`, and original `.text` instruction windows were
consulted for **each** of `0004/0005/0006/0007/0115/04A0/04A1/04F4/04F5`.
No direct receiver registration was indexed for eight rows. The `0004..0007`
small-integer immediate matches include stack adjustment and connection-state
constants, not established message paths; their exhaustive literal crossref
corpus is large and not fully disambiguated. `04A0/04A1` have no opcode-literal
hits in that index; `04A1`'s function-name overlaps are generic server names,
not dispatch. Specifically extractor's one `04A1` correlated send at
`0x00716F66` is `CGUnit_C__RequestMirrorImageDataFromServer`:
`0x00716F26..0x00716F66` initializes a CDataStore with immediate **0x0401**,
appends two object words, then calls `ClientServices::Send`; it cannot establish
an `0x04A1` writer. Correlation came from function-name token `Server`, not
opcode dataflow. This excludes that send site, not an indirect sender. `04F4` has one literal at `0x0091095B`, passed among other
arguments to `0x008CFF30` in an unrelated teardown path; `04F5` has one
literal at `0x0060CC89` passed among arguments to `0x004D4DB0` in
`Script_UnitIsAFK`. Follow-up `.text` windows confirm `0x00910941..0x0091096B` tests a
non-null teardown object at offset `+0xA8`, passes that object, pointer
`0x00A97A44`, `0x04F4`, and zero to `0x008CFF30`, then clears `+0xA8`;
no `ClientServices::Send` is present in this window. At
`0x0060CC61..0x0060CCAA` (`Script_UnitIsAFK`), `0x04F5` is passed with
`0x00A22CD4`, a `0x10` argument and script data to `0x004D4DB0`,
followed by a conditional branch; no message send is shown there. Do not
interpret either integer as an opcode without following its call target.
The exhaustive literal index reports 33,919/4,839/2,583/1,902 immediate
hits for `0004/0005/0006/0007` respectively (most small-integer arithmetic
or stack adjustment); `04A0/04A1` have zero, `04F4/04F5` one each. Next
research pass: filter small-integer hits for transport writer argument dataflow
rather than dropping the full index, trace `0x008CFF30`/`0x004D4DB0` and
indirect name-driven send/dispatch, then document each material hit as wire
or unrelated with a reason. These eight remain **unresolved candidates**, not approved catalog-only
nonblocking rows: sender/indirect dispatch and material literal paths have not
been exhaustively closed under CONTRACT.md.

**Positive native exception — `0x0115`:**
`CGPlayer_C__PlayerInitializeMessageHandlers` (`0x006E86CC..0x006E86D8`)
registers `0x0115` with callback `0x006CE070` via
`ClientServices::SetMessageHandler` (`0x006B0B80`); shutdown unregisters it at
`0x006CE644`. Callback reads a packed GUID (`0x0076DC20`), compares it with
local GUID and, on match, calls `0x006CDF30`; on mismatch it advances the
reader to its end. `0x006CDF30..0x006CE067` then reads a u32 presence mask,
iterates 19 fixed slots (`0x558 / 0x48`), and for each selected slot reads a
signed u32, a u16 submask, selected u16 values, another u16, packed GUID, and
u32. This **prevents catalog-only exclusion**. No matching AzerothCore sender
or wow_messages codec exists. Further original `.text` instruction review (`llvm-objdump` 18.1.3 cache,
manifest SHA-256 as above) resolves **reader behavior**, not a complete sender
contract: `0x006CDF59..0x006CDF67` calls `0x0047B3C0` for the little-endian
u32 outer mask; `0x006CDF70..0x006CE05C` shifts that mask once for each of
19 slots (`0x558 / 0x48`). A set bit reads a signed u32 at
`0x006CDF7A..0x006CDF9D`; negative values set an internal flag and are
negated before storage (do not impose that transformation on wire validity).
`0x006CDFA1..0x006CDFB3` reads a little-endian u16 submask via
`0x0047B380`; `0x006CDFC4..0x006CDFEC` reads one u16 per set bit, from low
bit through bit 15 (loop ends when shifted mask reaches zero, so there are no
terminator or extra padding words). `0x006CDFEE..0x006CE04A` then reads an
unconditional u16, packed GUID via `0x0076DC20`, and u32. The shared u16
reader `0x0047B380..0x0047B3B0` advances the cursor by two only when its
capacity check succeeds; packed GUID helper `0x0076DC20..0x0076DC7F`
reads presence octet followed by one octet per set GUID bit. Hence the
matched-GUID branch has a conditional per-slot wire region of
`4 + 2 + 2*popcount(submask) + 2 + packed_guid_len + 4` bytes; 19-slot
outer mask only uses low 19 bits for this handler. The loop's `shrl -0x8(%ebp)` at `0x006CE050` executes exactly 19 times,
so this receiver ignores high 13 mask bits, without establishing whether a
server can emit them or whether they denote another supported extension.
Wire validity of those outer high bits, end-of-body, and an independently
constructed sending path remains unsettled; unchecked copying of native's permissive read or treating the
mismatched-GUID branch as an empty message is forbidden. No independent literal fixture ID can yet be
promoted. Follow the server-side sender in additional build-12340-compatible evidence;
this is a client binary and cannot itself prove what an independent server emits.
Trace the remaining indirect dispatch/send paths and determine high-mask-bit,
truncation and end-of-body policy before promoting synthetic fixtures.

**Second native `.text` pass (`0x0115` literal classification):** extractor
`SMSG_INSPECT_RESULTS_UPDATE --all-literals` reports eleven hits. The only
message-registration hits are `0x006E86D3` (register) and `0x006CE644`
(unregister). At `0x0046D41D..0x0046D42D` the literal is a source line number
passed with a file pointer to `0x008D02B0`, not a message constructor.
`StaticDBLoadAll` `0x00633A89..0x00633AB0` passes sequential 0x114/0x115/0x116
with the same source-file pointer to an indirect callback; the consecutive
numbers and no packet builder make these source lines, not established opcodes.
`FriendList__HandleStatus` `0x006B761A..0x006B763A` stores 0x115 in EBX,
then passes it with a source pointer and zero to a cleanup/assertion path;
`0x006B3D10..0x006B3D60` called just before it searches 100 entries of a
friend-list record by two words and sets a byte. Neither path builds this
packet. `CGPlayer_C__ReadItemResult` `0x006D5E48..0x006D5E6D` passes 0x115
alongside a floating value and source pointer to `0x0081B530`; this call
pattern also occurs in `OnGuildEvent` with 0x21a/0x21c/0x21d at
`0x006D96D6..0x006D97B2`. `OnGuildEvent`'s 0x115
`0x006D96AF..0x006D96C0` instead passes a local string buffer and the integer
to `0x005216F0`, which bounds the integer below 0x2da and indexes a formatting
table (`0x00521719..0x00521748`); its subsequent `ClientServices::Send` at
`0x006D979B..0x006D97A2` constructs opcode 0x3fe, not 0x115. Thus the
send-calls-in-same-function index is a false opcode association.
`0x008609A7..0x008609B4` passes 0x115 to `0x0085ED90`; its
`0x0085ED93..0x0085EDFD` compares local record offsets and passes the value
through `0x0085D8E0` to formatter/error call `0x0085D9E0`, not a visible
`ClientServices::Send` or CDataStore writer (nested formatter targets still
need review); `0x008C5160..0x008C5179`
passes it as source line to `0x0076E5A0`; `0x0092714D..0x00927165`
passes it as source line with pointer to `0x008CFF30`, whose
`0x008CFF30..0x008CFF8E` adjusts allocator bookkeeping; and
`CSimpleMessageScrollFrame__AddMessage` `0x0096AA9F..0x0096AAC2` passes it
as source line with file pointer to `0x0076E5A0`. No second `0x0115`
packet endpoint follows from these hits. `.text` references to global
`0x00C9EAE0` occur at `0x006CDF33..0x006CE044` (slot reader),
`0x006CE0FF..0x006CE120`, `0x006DE363`, `0x006E4816..0x006E4851`, and
`0x006E611E`; the last three involve local player state initialization,
comparison or reset, not a server writer. Direct call search for packed-GUID
writer `0x0076DC80` finds only wrapper `0x0076DD0B`; the reader uses
`0x0076DC20`. Neither negative search proves sender absence; indirect callers
and external sender evidence remain open. Further nested formatter trace: `0x008609AA..0x008609B4` pushes 0x115 as the `edi` argument to `0x0085ED90` (with 0x106 in `edi` before the call); `0x0085ED93..0x0085EDFD` forwards that value through `0x0085D8E0`, not into a CDataStore. `0x0085D8E0..0x0085D934` compares its numeric argument to 0x101, and below that threshold selects one of two formatting strings via `0x00414452` and passes the value to `0x0084D840`; above it indexes `0x00A48184` as a string/diagnostic lookup table. `0x0085D9E0..0x0085D9F8` forwards its arguments to `0x0085D940`; `0x0085D940..0x0085D9D2` calls `0x0084D860` and `0x0084D840` to format an error and `0x008562E0` to report it. This rules out the literal at 0x008609AA as a visible sender, including the previously unreviewed nested target, but not opcode-independent indirect sends or an external server writer. Also `0x006CE070..0x006CE0BB` confirms that the matched local GUID takes the nested slot-reader branch and mismatched GUID jumps directly to the reader's end; it does not prove that mismatched GUIDs originate in a valid sender. Native evidence here remains static instruction review, not a capture. `0x004D4DB0..0x004D4E01`, target
of `Script_UnitIsAFK`'s unrelated `0x04F5` literal, looks up a thread-local
object keyed by two words and tests a flag; it does not write a packet.
`0x008CFF30..0x008CFF8E`, target of the other `0x04F4` call at
`0x0091095B`, manipulates allocator accounting and locks, not message bytes.
These target traces rule out those two *literal occurrences*, not indirect
senders or all paths using either opcode.
Native artifact/tool/revision and source pins are stated above. This pass
produced no independent native capture or fixture. This concrete
admitted native receive path and incomplete conditional contract block SPEC-017
completion even if the other eight rows later receive reviewed nonblocking
dispositions. No production or coverage-status change was
made; complete native helper/branch and independent sender/fixture review is
required before coding.

Supplemental build-12340 parser review for `0x0115` (not a server sender or
capture): TrinityCore WowPacketParser revision
`bdb1f22f134a7b324b689aa0462677d7b5125dea`,
`WowPacketParser/Enums/Version/V3_3_5a_12340/Opcodes.cs:730` maps
`SMSG_INSPECT_RESULTS_UPDATE` to `0x115`.
`WowPacketParser/Parsing/Parsers/TalentHandler.cs:31–63,91–102`
`HandleInspectResultsUpdate` reads packed GUID for pre-4.0.6 builds and calls
`ReadInspectPart`: u32 slot mask, for each selected bit u32 item ID, u16
enchantment mask, one u16 per selected enchantment bit, u16 unknown, packed
creator GUID, u32 unknown. Its `while (slotMask > 0)` visits **all 32** bits;
original client `0x006CDF70..0x006CE05C` visits only 19. Thus this parser
corroborates the low-19-bit field order and widths but is **not** evidence that
high 13 bits have native slot bodies; its unsigned item-ID display also cannot
settle native signed-ID semantics. It does not check the local-player GUID and
cannot establish what a native server emits for a mismatched GUID. No packet
capture is supplied by this parser. Do not adopt its 32-slot loop or infer a
valid high-mask-bit extension. Search for a server-side 12340 writer or actual
12340 capture that selects high bits; if found, compare remaining bytes with
native callback's end-of-reader path, and determine whether extra bytes are a
separate region or invalid.

Supplemental server search for `0x0115`: TrinityCore 3.3.5 checkout
`92127cd6252edb96fbfa36540db0eba17d0031fa` has only
`src/server/game/Server/Protocol/Opcodes.{h,cpp}` catalog entries for
`SMSG_INSPECT_RESULTS_UPDATE` in `src/server/game`; pinned AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32` likewise has no
`src/server/game` sender beyond its opcode catalog. CMaNGOS WotLK revision
`a8321d4f948ac2431e1f920b09102995167f6be4`,
`src/game/Server/Opcodes.cpp:306` registers `0x115` as `STATUS_NEVER` /
`WorldSession::Handle_ServerSide`; repository-wide search finds no separate
`SMSG_INSPECT_RESULTS_UPDATE` body writer. Whoa revision
`6923b07f6c6d3d923a20c9d866c7fcb3da443b17` has its name only in
`src/net/Types.hpp:249`. Neither absence proves
that the native server never sends the registered client message; continue
looking for an independent sender/packet trace rather than inferring body from
older `SMSG_INSPECT`.

**Research continuation, native index sweep (not field-table closure).** Ran
`extract-message-evidence.py NAME --all-literals --max-refs 12` for each of the
33 assigned opcode names against the manifest-pinned native cache. Among
source-layout rows, direct receive registrations were indexed for `005B`,
`005F` (`0x00635B57 → 0x006351B0`), `0061`, `0147`
(`0x006E8BFF → 0x006E2E90`), `01CF`, `0216`
(`0x0052B56E → 0x00526530`, dynamic `%ebx` operand), `0244`, `02C5`
(`0x00635B68 → 0x006351D0`), `04B7`
(`0x0052B74A → 0x00526530`, dynamic `%ebx` operand), and `04F7`.
Names `CMSG_ITEM_QUERY_SINGLE`, `CMSG_PAGE_TEXT_QUERY`,
`CMSG_CREATURE_QUERY`, `CMSG_NPC_TEXT_QUERY` and
`CMSG_ITEM_TEXT_QUERY` have `DBCache::*::SendSingleQuery` symbol leads;
these have not yet been traced through their writers. Name overlaps are
not evidence of an opcode or body contract. The remaining rows have not
received complete registration/send/reader traces; no rows beyond `0115`
were promoted to admitted based on this index sweep. In particular the
`04A1` "Server" function-name overlaps include streaming-manifest and login
functions; they do not establish packet writers. Repeat searches on complete
`.text` for each mapped registration, `ClientServices::Send` caller and
literal hit with dataflow into byte writer, rather than treating a capped
extractor output as exhaustive. Compare AC packet classes and pinned gtker
read/write/size and nested helpers per row; construct fixtures only after
full conditional contracts resolve. For `0115` specifically, next inspect
supplemental build-12340 server senders (including TrinityCore/CMaNGOS and
packet-parser traces if present), compare high outer-mask bits and not-found
forms against `0x006CDF30..0x006CE067`, and establish exact enclosing body
boundary and sender-side submask semantics. No fixture/capture or local codec
was added by this sweep.

**Follow-up native body trace — `0x005B` (high-bit branch resolved; row still awaits full matrix).**
Extractor `SMSG_PAGE_TEXT_QUERY_RESPONSE --all-literals --max-refs 10`
locates the registration at `0x00635BC7..0x00635BD4`: opcode `0x5B`
with `ReceivePageText` `0x006352A0`, not a zero-opcode handler (the
extractor's `0x0` is the third registration argument). The callback at
`0x006352A0..0x006352B9` pushes `1` to shared
`DBCache__PageTextCache_C__AddItems` (`0x0067E570..0x0067E73C`), so that
helper **does not read** its optional leading u8 item count (`0x0067E576..0x0067E59E`).
It reads a u32 key (`0x0067E5A3..0x0067E5BF`), strips its sign bit and
marks the resulting cached entry missing if set; this is a response key,
not an independent one-byte found flag. Normal cached entries reach an
indirect record-unpack call after lookup/allocation at
`0x0067E682..0x0067E68D`. `PageTextCache_C__Unpack`
(`0x0098E4D0..0x0098E51B`) reads a NUL-terminated text via
`0x0047B480` into a 4000-byte local buffer, duplicates it via `SStrDupA`
(`0x0076F9E0`), then reads a u32 next-page key with `0x0047B3C0`.
The fixed record shape is therefore u32 page key + CString + u32 next-page
key for the ordinary branch. Native cache has a distinct high-bit key branch
that does not invoke the unpacker: do **not** assume a universal string/next
word on that branch merely because the reference defines one shape. The high-bit branch is reconciled with a separately inspected build-12340
server writer below: its body ends immediately after the key. Native's
`0x0067E5CE..0x0067E634` branch updates the cache and notifies listeners but
never calls the record unpacker. The ordinary branch at
`0x0067E634..0x0067E692` calls `0x0098E4D0` to consume the CString and u32.
An indirect listener callback at `0x0067E611` is cache notification, not
proof of an extra wire field.
Native 4000-byte destination is an implementation bound, not an established
protocol-validity cap. This is static instruction evidence, not a capture.

Pinned wow_messages definition
`wow_message_parser/wowm/world/queries/smsg_page_text_query_response.wowm:3–9`
and generated shared Rust codec
`wow_world_messages/src/world/shared/smsg_page_text_query_response_vanilla_tbc_wrath.rs::{read_inner,write_into_vec,size}`
use u32 key, UTF-8 CString, u32 next key; `read_inner` imposes body size
9..=264, not an established native maximum. Pinned AzerothCore
`src/server/game/Handlers/QueryHandler.cpp::HandlePageTextQueryOpcode`
(lines 361–396) writes u32 page ID, CString text and u32 next page ID in
both its present and missing-page branches; missing-page text is the server
policy string `Item page missing.`. That output does not cover high-bit missing replies; its ordinary branch
agrees on field order but conflicts if its tail is applied to a high-bit key.
Supplemental TrinityCore 3.3.5 revision
`92127cd6252edb96fbfa36540db0eba17d0031fa`,
`src/server/game/Server/Packets/QueryPackets.cpp:90–106`,
`QueryPageTextResponse::Write`, emits u32 `(PageTextID | 0x80000000)`
when `Allow == false` and **only** that word; with `Allow == true` it writes
u32 ID, CString text, u32 next page. `QueryPackets.h:108–132` defines
`Allow` and `PageTextInfo`, and `Handlers/QueryHandler.cpp:242–265`
sends `Allow=false` when page lookup misses; no missing text is appended.
This independent 12340 server sender matches native's skip-unpack branch.
Contract decision for this selector: high-bit key => four-byte missing body;
low-bit key => u32 + CString + u32 (minimum nine bytes). Reject tails in
complete-message decoder; native's exact-EOF behavior is not established.
The high bit is wire presence, not a separate found byte. Candidate
independently hand-built body fixtures (not captures):
`S017-005B-SC-MISSING-READ/WRITE/LENGTH`: `34 12 00 80` (4 bytes),
`S017-005B-SC-EMPTY-PRESENT-READ/WRITE/LENGTH`:
`34 12 00 00 00 78 56 34 12` (9 bytes). Their value `0x1234`
is a synthetic page ID, not a DBC lookup. Do not import the generated
264-byte cap or AC's policy string as validity rules. Additional source
and native direction/size/fixture matrix review for other rows remains open;
these IDs are not implemented tests. The associated request's AC handler reads u32
page ID and skips full u64 GUID; its native request writer remains to trace.

**Native request-writer closure for `0x005A` (one row, not feature closure).**
At the manifest-pinned original-client revision, ran
`extract-message-evidence.py CMSG_PAGE_TEXT_QUERY --all-literals --max-refs 25`;
its function-name match is `DBCache__PageTextCache_C__SendSingleQuery`
`0x00668F00..0x00668FA6`, with actual send at `0x00668F6F`.
The cache constructor call at `0x009CB800..0x009CB81E` passes opcode
`0x005A` and sets the constructor's `+0x18` argument to one; constructor
`0x00676628..0x00676637` stores opcode at cache offset `+0x3C` and the
one-byte GUID-selection flag at `+0x44`. The writer loads that opcode and
writes it into the CDataStore at `0x00668F0A..0x00668F2E`, writes page key
from request offset `+0x24` with the same u32 writer `0x0047B0A0` at
`0x00668F33..0x00668F3D`, and, because flag `+0x44` is set, writes two
further u32 words from request offset `+0x34` using `0x0047B100` at
`0x00668F42..0x00668F63`. The zero/tagged-pointer branch writes two zero
words. At `0x00668F68..0x00668F6F` the completed store reaches
`ClientServices::Send`. `0x0047B0A0..0x0047B0F0` writes four bytes; the
`0x0047B100` call is the eight-byte GUID writer (two pushed words), not a
packed-GUID path. Constructor flag and both branches therefore prove native
C→S body **u32 page ID + full u64 GUID**, 12 bytes, including zero GUID.
The other 58 numeric literal hits returned by the extractor are not needed to
identify this positive send path; their individual unrelatedness remains
unreviewed, so this is not an exhaustive literal disposition. Other
transport sends sharing the cache writer must still be checked for opcode
selection before generalizing its shape.

Pinned wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`,
`wow_message_parser/wowm/world/queries/cmsg_page_text_query.wowm:7–12`,
`wow_world_messages/src/world/shared/cmsg_page_text_query_tbc_wrath.rs::{read_inner,write_into_vec,size_without_header}`
require 12 bytes, read u32 then full GUID, write those words, and size 12;
no attached source fixture. Pinned AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`,
`src/server/game/Handlers/QueryHandler.cpp::HandlePageTextQueryOpcode`
(lines 361–365) reads u32 then skips a full u64; its response loop is
application policy, not request validity. Both sources agree on this request;
independent native writer confirms direction and field widths. Supplemental
TrinityCore `92127cd6252edb96fbfa36540db0eba17d0031fa`,
`Server/Packets/QueryPackets.cpp::QueryPageText::Read` also reads PageTextID
then ItemGUID. Synthetic request fixture candidate
`S017-005A-CS-PAGE-GUID-READ/WRITE/LENGTH`: body
`34 12 00 00 08 07 06 05 04 03 02 01` (12 bytes), page ID `0x1234`,
GUID `0x0102030405060708`; independently constructed, **not** a capture or
implemented test. Complete-body decoder must reject shorter bodies/trailing
bytes; native writer does not establish native receiver EOF behavior.

This continuation does not resolve `0x0115`: still no original server sender,
12340 capture, or high-mask-bit/EOF proof; its low-19-bit client loop and
supplemental parser's 32-bit loop disagree. Next concrete search: acquire a
version-identifiable 12340 world packet log with opcode `0x0115` (including
body size) or a server writer with an actual `0x0115` send, then trace the
high bits and GUID mismatch against `0x006CE070..0x006CE067`; do not
promote the Vanilla inspect codec. Also continue each outstanding row's
native send/registration/literal-to-writer dataflow and two-oracle branch
review before implementing it or assigning reviewed catalog-only status.
Local `git diff --check`, `git diff --cached --check`, 13 architecture tests
and `make check` passed for this documentation-only continuation. No SPEC-017
codec or public fixture test was added; no archive move is warranted.

Research continuation verification: reran native evidence extractor with
`--all-literals` for all 33 owned names; counts remain navigation leads, not
an exhaustive control-flow review. Independently checked the `04A1` correlated
send site and supplemental `0115` parser branch as above. `git diff --check`,
`cargo test --test architecture` (13/13) and `make check` pass locally again.
No new codec, fixture or closure disposition follows. Previous-pass verification:
`git diff --check`, `cargo test --test architecture`
(13/13), and `make check` (nightly format, warning-denied Clippy,
all-feature tests/doctests, warning-denied rustdoc) pass locally. No
SPEC-017 production codec or public fixture test was added; these gates do
not establish query compatibility. Existing unrelated dirty
`scripts/spec-loop.sh` and active-spec edits were not reset.

**Additional inspect-sender disambiguation (research pass, not closure).**
Rechecked pins with read-only `git rev-parse HEAD`: AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`, supplemental
TrinityCore 3.3.5 `92127cd6252edb96fbfa36540db0eba17d0031fa`.
Original-client cache manifest confirms `.text` VMA `0x00401000`,
size `0x005DD3B3`, SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Reran `extract-message-evidence.py SMSG_INSPECT_RESULTS_UPDATE
--all-literals --max-refs 30`: one direct registration, eleven immediate
hits, two correlated sends in `OnGuildEvent`; prior instruction-level
classification above still applies. Rechecked original `.text`
`0x006CDF30..0x006CE0BB`: null global `0x00C9EAE0` returns before mask
read (`0x006CDF33..0x006CDF40`); matching packed GUID enters 19-slot
reader, nonmatching GUID sets cursor to reader end
(`0x006CE08A..0x006CE0BB`). Neither early exit certifies a distinct
valid short server body. Mask shift at `0x006CE050` discards remaining high
bits after slot 18; no call reads their associated records in this path.

Crucial similar-name writer is **not** a `0x0115` sender. Pinned AC
`src/server/game/Handlers/MiscHandler.cpp::HandleInspectOpcode:977–1018`
constructs `WorldPacket data(SMSG_INSPECT_TALENT, ...)`, appends packed
GUID, talents and enchantments and sends that packet. Both projects' opcode
headers map `SMSG_INSPECT_TALENT` to **`0x03F4`** (AC `Opcodes.h:1042`,
TrinityCore `Opcodes.h:1041`), versus `0x0115` for results update. Supplemental TrinityCore
`src/server/game/Handlers/InspectHandler.cpp::HandleInspectOpcode:25–57`
uses `InspectResult::Write`, which
`src/server/game/Server/Packets/InspectPackets.h:53–65` explicitly constructs
`ServerPacket(SMSG_INSPECT_TALENT, ...)`; its
`InspectPackets.cpp::InspectResult::Write:61–71` writes packed GUID,
`TalentInfo`, 19-bit `ItemSlots`, then selected item records. Shared low-slot
record fields in this other opcode do **not** license its leading talent
region, mask width, or EOF policy for `SMSG_INSPECT_RESULTS_UPDATE`.
Both AC/Trinity opcode tables list `0x0115` but neither inspect request
path sends it. Pinned wow_messages Wrath still lacks matching body; Vanilla
`SMSG_INSPECT` numeric alias is inapplicable. This rules out a tempting
false-positive writer, not a version-identifiable `0x0115` sender/capture.
No new accepted `0x0115` fixture or codec, and this row remains admitted
native receiver with an unresolved sender/extension boundary. Other 32 rows
remain subject to their own full review; search of related inspect writers is
not evidence for their contracts. This pass's `git diff --check`,
`git diff --cached --check`, `cargo test --test architecture` (13/13) and
`make check` passed locally. Gates do not establish SPEC-017 compatibility;
no archive move is warranted.

Next concrete unresolved question: does any build-12340 server emit the
`0x0115` packed-GUID + 19-slot body with high outer-mask bits or a
mismatched GUID, and what exact sender-side end-of-body convention applies?
Search additional version-pinned server repositories or archived packet
captures for numeric 0x0115, then match each branch to native
`0x006CE070..0x006CE067`; do not substitute Vanilla `SMSG_INSPECT`.
For eight catalog-only candidates, trace remaining indirect dispatch/send
callers and transport-writer argument dataflow (especially `0004..0007`
numeric hits) before bounded disposition. For remaining source-layout rows,
review each native call graph, both pinned codecs/helpers and independent
fixture matrix; `0x005B` selector closure alone does not approve entire spec.

**Further native dispatch review — `0x04F6/0x04F7` (partial row closure, no codec yet).** At the manifest-pinned original client image, `extract-message-evidence.py` with `--all-literals` finds exactly two `0x04F6` literals: `CGWorldStateInfo__RequestUITime` `0x00548769` and `CEffect__EffectUpdate` `0x006FA2A9`. The latter passes the number to `0x004D4DB0` with an effect object's two words and a source pointer; that target is the previously reviewed lookup, not a packet writer. `RequestUITime` at `0x00548760..0x005487C5` constructs a CDataStore, writes only the opcode word with the four-byte writer `0x0047B0A0` at `0x0054878B`, then sends it via `ClientServices::Send` (`0x006B0B50`) at `0x00548797`. It writes **no body bytes**. `CGWorldStateInfo__TimerUpdate` `0x005488F0..0x00548962` calls this writer on its timer branch. Pinned wow_messages `wow_message_parser/wowm/world/queries/cmsg_world_state_ui_timer_update.wowm` and `wow_world_messages/src/world/wrath/cmsg_world_state_ui_timer_update.rs::{read_inner,write_into_vec,size_without_header}` declare/encode an empty body; AC `Handlers/MiscHandler.cpp::HandleWorldStateUITimerUpdate` (1614–1622) neither reads the request nor treats its payload as input. AC's lack of body parsing alone is not empty-body proof; the native writer supplies it.

For `0x04F7`, exhaustive literal crossrefs contain precisely registration `0x0052B765` and shutdown unregistration `0x00529526`, not a sender. Registration passes callback `0x00526530` to `ClientServices::SetMessageHandler`. This callback dispatches through the second switch `0x00526C55..0x00526C6C`. The index is **opcode minus `0x0413`**, not minus `0x0412`: for `0x04F7`, `.text` byte at `0x00527030 + 0xE4` is 7; jump table entry at `0x00527004 + 4*7` targets `0x00526E8C`. The same calculation maps `0x04B7` to `0x00526E4A` and `0x04FA` to `0x00526EB0`; treating the extractor's shared callback as an identical message reader would be wrong. At `0x00526E8C..0x00526EAF`, `0x0050F420..0x0050F445` reads exactly one little-endian u32 via `0x0047B3C0` and passes it to `0x005486E0` (local UI-time offset update). Pinned wow_messages `queries/smsg_world_state_ui_timer_update.wowm` and generated `world/wrath/smsg_world_state_ui_timer_update.rs::{read_inner,write_into_vec,size_without_header}` encode one u32 (four bytes), with no attached source fixture. AC `Server/Packets/MiscPackets.cpp::UITime::Write` (137–142), `MiscPackets.h::UITime` (204–211), and `MiscHandler.cpp::HandleWorldStateUITimerUpdate` write one u32 game-time word. All three support **S→C four-byte u32**; neither original receiver nor AC proves native exact EOF. Independent synthetic fixture candidate `S017-04F7-SC-TIME-READ/WRITE/LENGTH`: `78 56 34 12` (time `0x12345678`, four bytes); `S017-04F6-CS-EMPTY-READ/WRITE/LENGTH`: empty body. These are not captures or implemented tests. Disassembly ranges and the table bytes were checked against the identity-pinned executable, not guessed from Binana labels. This closes these two basic field tables, **not** their required error/property/fixture matrix or the other rows. No production/status change follows.

### Partial implementation: page-text and UI-time request and response

`src/world/messages/query::{CmsgPageTextQuery,SmsgPageTextQueryResponse}`
implements request `0x005A` as 12 bytes (u32 page key + full GUID), and
response `0x005B` as marked four-byte missing key or unmarked key + raw CString
+ u32 next key. Constructors reject high-bit keys supplied as unmarked page IDs;
wire missing key preserves its low 31 bits. A present empty text differs from
missing. No content-ID validation or UTF-8 restriction applies. Complete decoders
reject tails; native exact-EOF behavior is unknown. Sources and conflicts:
pinned wow_messages `.wowm` and shared Rust `read_inner/write_into_vec/size`
paths plus AC `QueryHandler.cpp::HandlePageTextQueryOpcode` described above;
original client `0x00668F00..0x00668F74` sends key/full GUID and
`0x006352A0 → 0x0067E570..0x0067E73C → 0x0098E4D0` branches on
high-bit key; supplemental TrinityCore `QueryPageTextResponse::Write:98–106`
ends missing branch after key. AC's missing-page policy text and generated
264-byte maximum do not become native wire rules. Independent synthetic bytes
`S017-005A-CS-PAGE-GUID-{READ,WRITE,LENGTH,PREFIX,TRAIL}` and
`S017-005B-SC-{MISSING,EMPTY-PRESENT}-{READ,WRITE,LENGTH,PREFIX,TRAIL}`
are saved in `tests/fixtures/spec_017/`; public tests cover them, malformed
NUL, raw non-UTF8, constructor high-bit rejection and arbitrary/structured
input. No capture or fuzz assurance claimed. Focused SPEC-017 (8/8), architecture
(13/13), and local `make check` pass after this addition. Hosted CI and fuzz
infrastructure remain unavailable. This partial implementation does not close
0115, other query/template layouts, or the feature.

### Partial implementation: UI-time request and response

`src/world/messages/query::{CmsgWorldStateUiTimerUpdate,SmsgWorldStateUiTimerUpdate}`
implements only `0x04F6/0x04F7` with complete-body decode, independent
encode and exact size. `tests/spec_017.rs` tests independent literal
`S017-04F7-SC-TIME-{READ,WRITE,LENGTH,PREFIX,TRAIL,BOUNDARY}` and empty
`S017-04F6-CS-EMPTY-{READ,WRITE,LENGTH,TRAIL}`, including raw u32 maxima,
framing/opcode checks and arbitrary input; fixture provenance lives in
`tests/fixtures/spec_017/README.md`. Pinned wow_messages
`wow_message_parser/wowm/world/queries/{cmsg,smsg}_world_state_ui_timer_update.wowm`
and `wow_world_messages/src/world/wrath/{cmsg,smsg}_world_state_ui_timer_update.rs::{read_inner,write_into_vec,size_without_header}`
encode zero versus four bytes. AC `MiscHandler.cpp::HandleWorldStateUITimerUpdate`
ignores incoming body, `Server/Packets/MiscPackets.cpp::UITime::Write` writes
u32. Native writer `0x00548760..0x005487C5` sends opcode only; receiver
registration `0x0052B765`, dispatch `0x00526530..0x00526EAF`, and reader
`0x0050F420..0x0050F445` read one u32. The second `0x04F6` native literal
`0x006FA2A9` is an effect lookup, not an additional sender. Original client
EOF behavior remains unknown; local complete decoder rejects trailing bytes.
No native captures claimed. Focused `cargo test --test spec_017 --test architecture`
passes (4/4 and 13/13), and local `make check` passes nightly format,
warning-denied Clippy, all-feature tests/doctests, and warning-denied rustdoc.
Hosted CI and fuzz assurance remain unavailable. No other row was promoted
by this partial work; feature remains active and MUST NOT be archived or
declared complete.

### Instance lock warning (0147; partial feature delivery)

Pinned wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
`wow_message_parser/wowm/world/queries/smsg_instance_lock_warning_query.wowm:1–7`
selects 3.3.5 and declares `Milliseconds time; u32 encounter_mask; u8 unknown`.
`wow_world_messages/src/world/wrath/smsg_instance_lock_warning_query.rs::{read_inner,write_into_vec,size_without_header}`
reads and writes four-byte LE milliseconds, four-byte LE mask and one octet;
its `Duration::as_millis() as u32` writer could truncate a caller-supplied
oversized duration; local codec stores native-width `u32`. No attached source
test. Pinned AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
`src/server/game/Maps/Map.cpp:2104–2110` constructs `WorldPacket` with
`SMSG_INSTANCE_LOCK_WARNING_QUERY`, appends uint32(60000), uint32 completed
encounter mask (or zero), uint8(0), and sends. Nine-byte reserve matches written
length; timeout and zero byte are sender choices, not wire validity.
`Opcodes.{h,cpp}:357/458` supply catalog/registration only.

Original build-12340 client SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`
(LLVM 18.1.3 static disassembly, not packet capture): registration
`0x006E8BF3..0x006E8C04` maps opcode 0x147 to `OnPlayerEvent`
`0x006E2E90`. Its switch subtracts `0x112` at `0x006E2F93`, selects byte
index `0x35` from table `0x006E41F4` (value 2), and jump-table entry 2 at
`0x006E4190` targets `0x006E38F4`. Branch `0x006E38F4..0x006E3923`
reads two words via `0x00401170` (which invokes LE-u32 reader
`0x0047B3C0` at `0x0040117F`), then one octet via `0x00464560`
(which invokes byte reader `0x0047B340` at `0x0046456C`), then calls
`0x00513B20` with all three values; no additional byte reads occur in
this branch. Extractor `--all-literals` lists six hits: registration,
unregistration at `0x006CE93F`, and four other numeric occurrences
(`StaticDBLoadAll`, `SetTrackingTarget`, `0x007FEE0F`, `0x00921C95`).
Those other occurrences have not been exhaustively traced and are not claimed
unrelated; positive receiver and server writer suffice to establish this
body but not exhaustive sender discovery. Native reader EOF policy unknown;
complete decoder rejects tails. No count, selector, or nested region; preserve
all mask and trailing-octet bits. Synthetic independent fixture
`S017-0147-SC-RAW-{READ,WRITE,LENGTH,PREFIX,TRAIL,BOUNDARY}`:
`78 56 34 12 ef cd ab 89 a5` (nine bytes), saved at
`tests/fixtures/spec_017/instance-lock-warning.hex`, tested via public API.
This tests raw widths, not a claim that native servers emit chosen values.
No fuzz infrastructure or capture claimed. Local focused `cargo test --test
spec_017 --test architecture` passes (21/21 and 13/13); `make check` passes
nightly formatting, warning-denied Clippy, all-feature tests/doctests and
warning-denied rustdoc. Hosted CI unavailable. Remaining 24 opcode rows
remain unfinished; `0x0115` is still an admitted native receiver with an
unresolved complete contract. No archive or feature-completion claim.

### Area spirit healer request (02E2; partial feature delivery)

Pinned wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
`wow_message_parser/wowm/world/queries/cmsg_area_spirit_healer_query.wowm:3–7`
declares full `Guid`; shared
`wow_world_messages/src/world/shared/cmsg_area_spirit_healer_query_vanilla_tbc_wrath.rs::{read_inner,write_into_vec,size_without_header}`
reads/writes eight LE bytes. No attached fixture. Pinned AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`:
`Handlers/MiscHandler.cpp::HandleAreaSpiritHealerQueryOpcode:1640–1660`
extracts full ObjectGuid using `WorldPacket >> guid`; spirit-service and
battleground checks are gameplay policy, not wire constraints. Original
client build-12340 SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`:
extractor `CMSG_AREA_SPIRIT_HEALER_QUERY --all-literals` reports two hits,
`0x00523F02` and `0x008F8D1B`; `CGGameUI__SetAreaSpiritHealer`
`0x00523EB0..0x00523F73` constructs store, writes opcode via u32 writer
`0x0047B0A0` at `0x00523F24`, writes two GUID words using full eight-byte
writer `0x0047B100` at `0x00523F39`, sends at `0x00523F45`.
Nonzero-GUID check at `0x00523EF4..0x00523F00` is a sender UI choice,
not a validity constraint on incoming bytes. `0x008F8D1B` remains an
unclassified literal; no exhaustive exclusion claim. Contract C→S eight LE
GUID bytes; no selector/count/nested region or nonzero requirement. Native
server EOF behavior unknown; local complete decoder rejects tails. Synthetic
independent `S017-02E2-CS-FULL-GUID-{READ,WRITE,LENGTH,PREFIX,TRAIL,BOUNDARY}`
in `tests/fixtures/spec_017/area-spirit-healer-request.hex`: `08 07 06 05 04 03 02 01`.
Public test exercises exact fields/bytes/frame, all prefixes, trail, zero,
maximum, arbitrary and structured GUIDs; no capture or fuzz assurance claimed.
Other rows remain unfinished.

Blocking rows (9; plus remaining unreviewed source-layout rows):

- `0x0004` `CMSG_QUERY_OBJECT_POSITION` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0005` `SMSG_QUERY_OBJECT_POSITION` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0006` `CMSG_QUERY_OBJECT_ROTATION` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0007` `SMSG_QUERY_OBJECT_ROTATION` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x0115` `SMSG_INSPECT_RESULTS_UPDATE` — admitted native receiver; complete conditional layout and high-mask-bit validity unresolved; cannot classify catalog-only.
- `0x04A0` `CMSG_SERVER_INFO_QUERY` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04A1` `SMSG_SERVER_INFO_RESPONSE` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04F4` `CMSG_SERVERINFO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.
- `0x04F5` `SMSG_SERVERINFO` — catalog-only; resolve actual native layout/direction or document reviewed non-wire evidence.

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](../WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `CMSG_NAME_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_name_query.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `SMSG_NAME_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_name_query_response.wowm:39–56`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_name_query_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: PackedGuid
early_terminate: u8; reference constant 0
character_name: CString<NUL>
realm_name: CString<NUL>
race: Race<u8; numeric catalog>
gender: Gender<u8; numeric catalog>
class: Class<u8; numeric catalog>
has_declined_names: DeclinedNames<u8; numeric catalog>
if selector(has_declined_names; YES):
    declined_names: CString<NUL>[5]
```

### `CMSG_ITEM_QUERY_SINGLE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_item_query_single.wowm:8–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Item
```

### `SMSG_ITEM_QUERY_SINGLE_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_item_query_single_response.wowm:836–922`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_item_query_single_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Item
optional tail found (review presence selector):
    class_and_sub_class: ItemClassAndSubClass<u64; numeric catalog>
    sound_override_sub_class: u32
    name1: CString<NUL>
    name2: CString<NUL>
    name3: CString<NUL>
    name4: CString<NUL>
    display_id: u32
    quality: ItemQuality<u32; numeric catalog>
    flags: ItemFlag<u32; mask>
    flags2: ItemFlag2<u32; mask>
    buy_price: Gold
    sell_price: Gold
    inventory_type: InventoryType<u32; numeric catalog>
    allowed_class: AllowedClass<u32; mask>
    allowed_race: AllowedRace<u32; mask>
    item_level: u32
    required_level: Level32
    required_skill: Skill<u32; numeric catalog>
    required_skill_rank: u32
    required_spell: Spell
    required_honor_rank: u32
    required_city_rank: u32
    required_faction: Faction<u32; numeric catalog>
    required_faction_rank: u32
    max_count: u32
    stackable: u32
    container_slots: u32
    amount_of_stats: u32; count/length for stats
    stats: ItemStat[amount_of_stats]
    scaling_stats_entry: u32
    scaling_stats_flag: u32
    damages: ItemDamageType[2]
    armor: i32
    holy_resistance: i32
    fire_resistance: i32
    nature_resistance: i32
    frost_resistance: i32
    shadow_resistance: i32
    arcane_resistance: i32
    delay: u32
    ammo_type: u32
    ranged_range_modification: f32 bits
    spells: ItemSpells[5]
    bonding: Bonding<u32; numeric catalog>
    description: CString<NUL>
    page_text: u32
    language: Language<u32; numeric catalog>
    page_text_material: PageTextMaterial<u32; numeric catalog>
    start_quest: u32
    lock_id: u32
    material: u32
    sheathe_type: SheatheType<u32; numeric catalog>
    random_property: u32
    random_suffix: u32
    block: u32
    item_set: ItemSet<u32; numeric catalog>
    max_durability: u32
    area: Area<u32; numeric catalog>
    map: Map<u32; numeric catalog>
    bag_family: BagFamily<u32; mask>
    totem_category: u32
    sockets: ItemSocket[3]
    socket_bonus: u32
    gem_properties: u32
    required_disenchant_skill: u32
    armor_damage_modifier: f32 bits
    duration: Seconds
    item_limit_category: u32
    holiday_id: u32
```

### `CMSG_PAGE_TEXT_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_page_text_query.wowm:7–12`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
page_id: u32
guid: Guid<u64>
```

### `SMSG_PAGE_TEXT_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_page_text_query_response.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
page_id: u32 (high bit signals missing page)
if page_id high bit clear:
    text: CString<NUL>
    next_page_id: u32
```

High-bit no-tail branch follows original native receiver and supplemental
TrinityCore 3.3.5 sender, not the unconditional wow_messages candidate;
see evidence above. Native exact-EOF behavior remains unknown.

### `CMSG_GAMEOBJECT_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_gameobject_query.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
entry_id: u32
guid: Guid<u64>
```

### `SMSG_GAMEOBJECT_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_gameobject_query_response.wowm:38–57`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_gameobject_query_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
entry_id: u32
optional tail found (review presence selector):
    info_type: u32
    display_id: u32
    name1: CString<NUL>
    name2: CString<NUL>
    name3: CString<NUL>
    name4: CString<NUL>
    icon_name: CString<NUL>
    cast_bar_caption: CString<NUL>
    unknown: CString<NUL>
    raw_data: u32[6]
    gameobject_size: f32 bits
    gameobject_quest_items: u32[6]
```

### `CMSG_CREATURE_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_creature_query.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
creature: u32
guid: Guid<u64>
```

### `SMSG_CREATURE_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_creature_query_response.wowm:61–92`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_creature_query_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
creature_entry: u32
optional tail found (review presence selector):
    name1: CString<NUL>
    name2: CString<NUL>
    name3: CString<NUL>
    name4: CString<NUL>
    sub_name: CString<NUL>
    description: CString<NUL>
    type_flags: u32
    creature_type: u32
    creature_family: CreatureFamily<u32; numeric catalog>
    creature_rank: u32
    kill_credit1: u32
    kill_credit2: u32
    display_ids: u32[4]
    health_multiplier: f32 bits
    mana_multiplier: f32 bits
    racial_leader: u8
    quest_items: u32[6]
    movement_id: u32
```

### `SMSG_INSTANCE_LOCK_WARNING_QUERY` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_instance_lock_warning_query.wowm:1–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_instance_lock_warning_query.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
time: Milliseconds
encounter_mask: u32
unknown: u8
```

### `CMSG_NPC_TEXT_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_npc_text_query.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
text_id: u32
guid: Guid<u64>
```

### `CMSG_QUERY_TIME` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_query_time.wowm:5–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_QUERY_TIME_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_query_time_response.wowm:22–29`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
time: u32
time_until_daily_quest_reset: u32
```

### `MSG_CORPSE_QUERY_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/msg_corpse_query_client.wowm:3–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `MSG_CORPSE_QUERY_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/msg_corpse_query_server.wowm:19–29`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_corpse_query_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
result: CorpseQueryResult<u8; numeric catalog>
if selector(result; FOUND):
    map: Map<u32; numeric catalog>
    position: Vector3d
    corpse_map: Map<u32; numeric catalog>
unknown: u32
```

### `CMSG_ITEM_TEXT_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_item_text_query.wowm:11–15`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_item_text_query.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Guid<u64>
```

### `SMSG_ITEM_TEXT_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_item_text_query_response.wowm:16–24`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_item_text_query_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
query: ItemTextQuery<u8; numeric catalog>
if selector(query; HAS_TEXT):
    item: Guid<u64>
    text: CString<NUL>
```

### `CMSG_ITEM_NAME_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_item_name_query.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Item
guid: Guid<u64>
```

### `SMSG_ITEM_NAME_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_item_name_query_response.wowm:8–14`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Item
item_name: CString<NUL>
inventory_type: InventoryType<u8; numeric catalog>
```

### `CMSG_AREA_SPIRIT_HEALER_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_area_spirit_healer_query.wowm:3–7`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
guid: Guid<u64>
```

### `CMSG_CORPSE_MAP_POSITION_QUERY` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_corpse_map_position_query.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_corpse_map_position_query.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown: u32
```

### `SMSG_CORPSE_MAP_POSITION_QUERY_RESPONSE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_corpse_map_position_query_response.wowm:2–9`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_corpse_map_position_query_response.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
unknown1: f32 bits
unknown2: f32 bits
unknown3: f32 bits
unknown4: f32 bits
```

### `CMSG_WORLD_STATE_UI_TIMER_UPDATE` (C→S declaration)

Definition: `wow_message_parser/wowm/world/queries/cmsg_world_state_ui_timer_update.wowm:3–4`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_world_state_ui_timer_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
(empty payload in this reference declaration; verify native applicability)
```

### `SMSG_WORLD_STATE_UI_TIMER_UPDATE` (S→C declaration)

Definition: `wow_message_parser/wowm/world/queries/smsg_world_state_ui_timer_update.wowm:3–7`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_world_state_ui_timer_update.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
time: u32
```
