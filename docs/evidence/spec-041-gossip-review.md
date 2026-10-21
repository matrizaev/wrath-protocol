# SPEC-041 gossip/NPC-dialog evidence review

## Scope, pins, and limits

Completed owner review covers eight opcode rows: six implemented directional
bodies and two reviewed catalog-only/nonblocking rows (`0x0181`, `0x01B6`).
For `0x01B6`, the registered native receiver was traced through its fixed-error
branch; no body layout or EOF contract is admitted. This is not an empty-body or
universal-absence claim. Pinned sources:

- Native 3.3.5a build 12340 client SHA-256:
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore WotLK: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.

Native artifact identity is recorded in
[the retained-cache manifest](../../.upstream/native-12340/manifest.json).
The opcode reports and extracted paths are under
`.upstream/native-12340/spec-041/`; reproducible extraction entry point is
`.upstream/native-12340/cache-spec-041-evidence.py`. These ignored research
artifacts reuse cached build-12340 disassembly. Corrected stale retained-cache
README digest; full `.upstream/native-12340/SHA256SUMS` verification passes for
all 2,134 listed artifacts. Static disassembly establishes
executed code paths and field accesses, not captures, transport packet
boundaries, or exact-EOF/trailing-byte policy. The codec APIs intentionally
consume a complete body slice and reject unconsumed bytes; that API rule is not
attributed to native EOF behavior.

Evidence priority is native instructions, pinned wowdecomp, exercised
AzerothCore, then wow_messages. AzerothCore's handler availability, `STATUS_*`,
application menu limits, and gameplay checks are not native wire-validity
rules.

## Native endpoint and literal-hit audit

Reused cached `.text` disassembly and exact-value cross-reference reports from
`.upstream/native-12340/spec-041/`; reports are search aids, not proof. The
all-literal reports contain 163 instruction-immediate hits across these eight
opcode values (`0x017B`, `0x017C`, `0x017D`, `0x017E`, `0x0180`, `0x0181`,
`0x01B6`, `0x0224`). Every candidate send was traced through packet construction
and generic `ClientServices` calls; every registration was traced through the
native handler map. A function-name match or same-function send call is not an
opcode write.

| Opcode | Native endpoint proof | Near-value/send-candidate adjudication |
| --- | --- | --- |
| `0x017B` | `CGPlayer_C__TalkToGossip` pushes `0x017B` at `0x006D1E29`, writes the full GUID at `0x006D1E5D`, and calls `ClientServices::Send` at `0x006D1E69`; no handler registration. | Of four literal hits, `0x0053BAD0` is a local spellbook event argument, `0x005718C3` is a mail-result code passed to a local helper, and `0x00634160` is a `StaticDBLoadAll` table/type argument. Only `0x006D1E29` constructs the gossip request. |
| `0x017C` | `CGGossipInfo__SelectGossipOption` pushes `0x017C` at `0x0058AFE3`, writes GUID/menu/option fields, conditionally writes code when bit 0 is set, and calls `ClientServices::Send` at `0x0058B040`; no handler registration. | Of 25 literal hits, `0x005718CE` is a mail-result code; `0x00617152` and `0x008F9461` are local diagnostic/assertion paths; `0x00634171` is a `StaticDBLoadAll` selector; `0x006B5012` and `0x006B8961` are local script-event arguments. Remaining hits are stack/stride arithmetic. No other hit constructs an opcode. |
| `0x017D` | `CGGossipInfo__InitializeGame` registers `0x017D` at `0x0058B6E7` to `CGGossipInfo__OnGossipMessage` via `SetMessageHandler` at `0x0058B6EC`; `CGGossipInfo__ShutdownGame` clears it at `0x0058A520`. Handler reads body described below. | Of 11 literal hits, `0x0046E962` and `0x0090E978` are assertion/source diagnostics; `0x0057193A` is a mail-result code; petition/rename hits (`0x005CEAA8`, `0x005CEC0D`, `0x005CF6F7`, `0x005CF814`, `0x006DD33A`) are local UI/script events; `0x00634182` is a `StaticDBLoadAll` selector. Send-call candidates `0x0058B040` and `0x006D1E69` are distinct requests `0x017C` and `0x017B`, not `0x017D`. |
| `0x017E` | `CGGossipInfo__InitializeGame` registers `0x017E` at `0x0058B6F8` to `CGGossipInfo__OnGossipComplete` via `SetMessageHandler` at `0x0058B6FD`; shutdown clears it at `0x0058A52A`. Handler performs no body reads. | Of seven literal hits, `0x0046E159` is assertion/source metadata, `0x005718FE` is a mail-result code, `0x00634193` is a `StaticDBLoadAll` selector, and `0x006CF042` is a local signed-results event. In `CGPetitionInfo__SetPetition`, generic send at `0x005CEF7B` precedes `0x017E` at `0x005CEF91`; that value reaches `FrameScript_SignalEvent` at `0x005CEFAE`, not the sent opcode. |
| `0x0180` | `DBCache_RegisterHandlers` passes `0x0180` at `0x00635B90` to `SetMessageHandler` at `0x00635B95`, mapping it to `ReceiveNPCText`; `DBCache_ClearHandlers` removes it at `0x00635606`. | Of 86 literal hits, those two are registration/cleanup. `0x006341B5` is a `StaticDBLoadAll` selector. Name overlap `DBCache__NPCText__SendSingleQuery` (`0x00668C30`) has a generic send at `0x00668CA5` but no `0x0180` immediate in its function; it does not establish an outbound `0x0180`. Remaining hits are local allocation/resource sizes, array strides, masks/flags, rendering state, or other non-network operands. |
| `0x0181` | No native `SetMessageHandler`/handler-map entry or send endpoint found in bounded image search. | All six hits are adjudicated below. `0x006341C6` is a `StaticDBLoadAll` table/type argument, not protocol registration. |
| `0x01B6` | `CGPlayer_C__PlayerInitializeMessageHandlers` registers `0x01B6` at `0x006E888B` (call at `0x006E8890`) to `OnPlayerEvent`; shutdown clears it at `0x006CE744`. No sender found. | All seven hits are adjudicated below. `0x0063454B` is a `StaticDBLoadAll` table/type argument, not a sender. |
| `0x0224` | `CGGossipInfo__InitializeGame` registers `0x0224` at `0x0058B709` to `CGGossipInfo__OnGossipPOI` via `SetMessageHandler` at `0x0058B70E`; shutdown clears it at `0x0058A534`. Handler reads the POI body described below. | Of 17 hits, `0x0045C5D8`, `0x004FE533`, `0x00537243`, and `0x006DE873` reserve `0x224` bytes of stack; `0x0050D2B9` passes local error ID `0x0224` to `0x005216F0` and returns on that branch. `0x004FFEE2`, `0x004FFFA7`, `0x0050053B`, `0x0050101D`, `0x00503C5D`, `0x005042AB`, and `0x00504476` are chat UI event arguments; `0x0077E438` and `0x007FAEFB` are local data/update values; `0x008E208C` is an assertion argument. Generic sends in `ChannelDisplayCommand`, `Script_SendChatMessage`, and `CGPlayer_C__Dance` are function-level correlations, not writes of opcode `0x0224`. |

Direct handler-map entries establish only the server-to-client rows listed
above. Direct sender dataflow establishes only `0x017B` and `0x017C` as
client-to-server gossip bodies. These traces do not establish packet framing,
observed captures, or receiver EOF policy.

## Native CString capacity evidence

Native `CDataStore::GetString` at `0x0047B480` receives destination pointer and
capacity. Its bounded copy includes the terminator. If it copies `maxChars`
non-NUL bytes without finding a terminator, it sets the datastore read offset
to `m_size + 1` and clears the destination; it does not scan past that capacity
to consume a longer string. Longer content therefore does not leave subsequent
fields correctly consumable.

| Message fields | Native caller evidence | Destination capacity | Maximum content |
| --- | --- | ---: | ---: |
| Gossip option `message`, `accept_text` | `Packet_SMSG_GOSSIP_MESSAGE` pushes `0x800` at `0x0058B25C` and `0x0058B2A0`, calling `GetString` at `0x0058B26A` and `0x0058B2AE`; source declares `char text[2048]`. | 2048 | 2047 |
| Gossip quest `title` | `GossipInfo.h::GossipQuestInfo::m_title[512]`; handler pushes `0x200` at `0x0058B35C` and calls at `0x0058B36A`. | 512 | 511 |
| NPC-text alternatives | `NPCText__Unpack` uses `char buffer[3000]`; pushes `0xBB8` at `0x0098E2FE` and `0x0098E34F`, calls at `0x0098E30C` and `0x0098E35D`. | 3000 | 2999 |
| Gossip POI `location_name` | `Packet_SMSG_GOSSIP_POI` uses `char name[64]`; pushes `0x40` at `0x0058A8B1` and calls at `0x0058A8B9`. | 64 | 63 |

The maxima include exactly the longest content whose terminating NUL fits in
the native destination. The codecs enforce these limits on decode, encode, and
encoded-length calculation; no evidence shows longer values remain correctly
consumed.

## Admitted message contracts

### `0x017B CMSG_GOSSIP_HELLO`, C→S

Native `CGPlayer_C__TalkToGossip` (`0x006D1E20..0x006D1E9A`) writes one full
u64 GUID at `0x006D1E5D` and sends opcode `0x017B` at `0x006D1E69`.
AzerothCore `WorldSession::HandleGossipHelloOpcode`
(`Handlers/NPCHandler.cpp:139–142`) reads one `ObjectGuid`. Pinned wow_messages
`wow_message_parser/wowm/world/gossip/cmsg_gossip_hello.wowm:3–7` and
`wow_world_messages/src/world/shared/cmsg_gossip_hello_vanilla_tbc_wrath.rs`
also specify one little-endian u64. Contract: exactly 8 body bytes; GUID bits
are raw. Fixture `S041-017B-CS-GOSSIP-HELLO-FULL-GUID` is independently
constructed and tests read, write, length, every strict prefix, and trailing
bytes. Prior detailed trace: [SPEC-070 native review](spec-070-native-review.md).

### `0x017C CMSG_GOSSIP_SELECT_OPTION`, C→S

Native `CGGossipInfo__SelectGossipOption`
(`0x0058AF10..0x0058B067`) selects opcode `0x017C` at `0x0058AFE3`, writes a
full GUID at `0x0058AFFB`, then u32 menu and option IDs at `0x0058B000` and
`0x0058B00F`. If the selected option is coded, it writes a NUL-terminated code
string at `0x0058B030`; otherwise tail is absent. This is a sender-side menu
state branch, not a selector bit in the body. The wire contract is a 16-byte
fixed prefix plus either no tail or one CString consuming the remainder; a
present empty CString differs from an absent tail.

AzerothCore `WorldSession::HandleGossipSelectOptionOpcode`
(`Handlers/MiscHandler.cpp:89..`) reads GUID, menu ID, option ID, then code for
a coded menu option. wow_messages
`cmsg_gossip_select_option.wowm:12–22` and its Wrath manual codec agree on the
fields and optional CString. Fixtures
`S041-017C-CS-GOSSIP-SELECT-OPTION-NO-CODE`,
`S041-017C-CS-GOSSIP-SELECT-OPTION-CODE`, and
`S041-017C-CS-GOSSIP-SELECT-OPTION-EMPTY-CODE` cover absent, nonempty, and
present-empty tails with independent expected bytes.

### `0x017D SMSG_GOSSIP_MESSAGE`, S→C

Native registration `0x0058B6EC` maps to
`CGGossipInfo__OnGossipMessage` (`0x0058B1B0..0x0058B395`). The handler reads
full u64 GUID, menu ID, title-text ID, and u32 option count. Each option is
u32 ID, u8 icon, raw u8 coded, u32 money, message CString, accept-text CString.
It then reads u32 quest count; each quest is u32 quest ID, icon, raw u32 level,
flags, raw u8 repeatable, and title CString. Native loop paths are
`0x0058B224..0x0058B300` and `0x0058B320..0x0058B37B`. The native client clamps
option count to 32 at `0x0058B1FD..0x0058B20A`, processes
`min(declared_count, 32)` option records, then reads quest count at
`0x0058B306`. Decoder follows this cursor when declaration exceeds 32. The
independent fixture has declaration 33, exactly 32 option records, and a valid
quest count at native cursor; decode yields 32 records and re-encoding emits
canonical count 32. More than 32 supplied options remain rejected by
encoded-length and encode APIs because a 33rd record would be parsed as the
quest-count field. The reader stores `coded` without validation; the
selection path tests only bit 0 (`0x0058AF81`, `0x0058B023`). It stores the
repeatable octet into its u32 field without checking 0/1, and later uses it as a
truth value.

Pinned wowdecomp `WoW/Source/Ui/GossipInfo.cpp::Packet_SMSG_GOSSIP_MESSAGE`
reconstructs the same 32 clamp and reads quest count immediately after the
clamped option loop. AzerothCore `GossipDef.h:30` sets
`GOSSIP_MAX_MENU_ITEMS` to 32, but `GossipDef.cpp:201` comments “max count
0x10”; `SendGossipMenu` serializes the collection count without clamping. Its
API assertion and contradictory comment are application behavior, not native
wire authority. Pinned wow_messages `smsg_gossip_message.rs::read_inner` uses
the declared count (with its own allocation cap) and does not implement native
32-option cursor behavior; its writer also has no 32-option check.

AzerothCore `PlayerMenu::SendGossipMenu` (`Entities/Creature/GossipDef.cpp:197`)
writes the same order and widths, with canonical 0/1 boolean octets and signed
`int32` level bits. wow_messages `smsg_gossip_message.wowm:42–57` agrees on
field order but narrows `Level32` to a u8-backed `Level` and rejects boolean
octets outside 0/1 in its generated reader. Native reads preserve the full u32
level word and raw flag octets, so this codec does too; see
[ORACLE-041-GOSSIP-RECORD-RAW-VALUES](../../specs/KNOWN-ORACLE-BUGS.md#oracle-041-gossip-record-raw-values-generated-quest-level-narrows-and-flags-reject-native-octets).
Contract count fields are u32; record minima including CString terminators are
12 bytes per option and 18 bytes per quest. The four-byte quest count must fit
after options. Native option count is clamped to 32 before allocation or
iteration; the quest count is not clamped by the client, but `m_quests` has
exactly 32 entries and the native loop writes each declared row into that array
at `0x0058B320..0x0058B37B`. Therefore decode, encode, and encoded-length
calculation reject more than 32 quests before feasibility checks, allocation,
or iteration. Option text is capped at 2047 bytes; quest title at 511 bytes.
Fixtures
`S041-017D-SC-SMSG_GOSSIP_MESSAGE-MIXED-OPTIONS-QUESTS` includes coded octets
`0x81` and `0x02`, repeatable `0x80`, and level `0xA1B2C3D4`, independently
checking raw flags and full-width level. Fixture
`S041-017D-SC-SMSG_GOSSIP_MESSAGE-EMPTY` covers zero counts;
`S041-017D-SC-SMSG_GOSSIP_MESSAGE-OPTIONS-32` and
`S041-017D-SC-SMSG_GOSSIP_MESSAGE-OPTIONS-33-DECLARED-CLAMPED` independently
cover the native limit and count-clamp cursor behavior.

### `0x017E SMSG_GOSSIP_COMPLETE`, S→C

Native registration `0x0058B6FD` maps to
`CGGossipInfo__OnGossipComplete` (`0x0058A840..0x0058A863`), which performs no
body reads. AzerothCore `GossipMenu::SendCloseGossip`
(`Entities/Creature/GossipDef.cpp:243–244`) sends an empty body. wow_messages
`smsg_gossip_complete.wowm:3–5` and its Wrath codec specify no fields. Contract:
zero body bytes. Fixture `S041-017E-SC-GOSSIP-COMPLETE-EMPTY` asserts exact empty
encoding/decoding and rejects nonempty complete bodies. Native unread-suffix
behavior remains unproven.

### `0x0180 SMSG_NPC_TEXT_UPDATE`, S→C

Native handler map entry `0x00635B95` registers numeric `0x0180` under internal
name `SMSG_QUERY_NPC_TEXT_RESPONSE` to `ReceiveNPCText`
(`0x00635210..0x0063522A`). `ReceiveNPCText` calls
`DBCache__NPCText__AddItems` (`0x0067D270..0x0067D464`), which reads text ID
u32 and invokes `NPCText__Unpack` (`0x0098E2C0..0x0098E3E9`). `Unpack` reads
exactly eight records: f32 probability, two CStrings, u32 language, then three
(u32 delay, u32 emote) pairs. `CDataStore::GetString` is the NUL-string helper
at `0x0047B480`; each alternative must fit its 3000-byte destination, for a
2999-byte content maximum. The bounded helper's over-cap cursor behavior is
detailed in the native CString capacity evidence above.

AzerothCore `WorldSession::HandleNpcTextQueryOpcode`
(`Handlers/QueryHandler.cpp:286–357`) writes text ID and eight records with
`Language:u32`; missing-text fallback keeps same shape. Pinned wow_messages
`world/gossip/smsg_npc_text_update.wowm:10–15` names Language, but generated
Wrath `world/wrath/npc_text_update.rs::NpcTextUpdate::read` reads it as u8.
Native instructions and exercised AzerothCore writer control: preserve raw u32.
The reconstructed native enum `WoW/Source/Net/Types.h:392` uses name
`SMSG_QUERY_NPC_TEXT_RESPONSE`; the public/AzerothCore name remains canonical
`SMSG_NPC_TEXT_UPDATE`, with native name retained as alias. Contract minimum is
276 bytes: text ID plus eight 34-byte minimum records. Fixture
`S041-0180-SC-SMSG_NPC_TEXT_UPDATE-EIGHT-RECORDS` has distinct probabilities,
strings, language `0x11223344`, and emotes. See
[ORACLE-041](../../specs/KNOWN-ORACLE-BUGS.md#oracle-041-npc-text-language-width-native-field-is-u32-generated-field-is-u8).

### `0x0224 SMSG_GOSSIP_POI`, S→C

Native registration `0x0058B70E` maps to
`CGGossipInfo__OnGossipPOI` (`0x0058A870..0x0058A8F2`). Reads u32 flags, two
f32 coordinate words, u32 icon, u32 data, then a NUL string at calls
`0x0058A880..0x0058A8B7`. The native 64-byte `name` buffer gives a 63-byte
content maximum. AzerothCore `PlayerMenu::SendPointOfInterest`
(`Entities/Creature/GossipDef.cpp:261`) writes these same fields; wow_messages
`smsg_gossip_poi.wowm:3–11` and its shared Wrath codec agree. Contract minimum
is 21 bytes. Preserve raw flag bits, float words, IDs, and string bytes.
Fixture `S041-0224-SC-SMSG_GOSSIP_POI-ASYMMETRIC-COORDINATES` checks unknown
flags and unequal signed coordinate bit patterns.

## Reviewed catalog-only / nonblocking rows

Both rows remain in `world::opcode` with S→C catalog direction metadata and no
payload type or body codec. Neither disposition claims universal nonexistence
or empty-body validity. `0x01B6` has a positive native receiver branch; its
bounded review and nonblocking rationale are detailed below.

### `0x0181 SMSG_NPC_WONT_TALK` — reviewed catalog-only / nonblocking

Pinned wowdecomp `WoW/Source/Net/Types.h:393` supplies the enum name/value only;
no reconstructed receiver or sender was found. AzerothCore `Opcodes.h:415` and
`Opcodes.cpp:516` supply catalog/direction metadata and `STATUS_NEVER`, but the
reviewed game-source tree contains no packet writer. wow_messages has no
`0x0181` declaration, body codec, or tests.

Native handler-map query and `0181` focused report have zero direct
`SetMessageHandler`/handler-map rows and no protocol-context candidates. All
six material `0x0181` immediate hits in
`.upstream/native-12340/spec-041/0181-SMSG_NPC_WONT_TALK-all-literals.txt` were
reviewed:

| Native address | Context | Disposition |
| --- | --- | --- |
| `0x0046E980` | Unnamed local routine passes `0x0181` with a source-file pointer to `AssertAndCrash`; it is a source-line diagnostic (decimal 385), not a message send/registration. | Local assertion metadata. |
| `0x005AD323` | `CGGMTicketInfo__OnTicketMessage` passes decimal 385 to `FrameScript_SignalEvent`; native event enum `SCRIPT_EVENT_UPDATE_TICKET=385`. | Local UI event. |
| `0x005AD3EB` | Same event helper and event ID in another GM-ticket branch. | Local UI event. |
| `0x005AD452` | Same event helper and event ID in another GM-ticket branch. | Local UI event. |
| `0x006341C6` | `StaticDBLoadAll` passes `0x0181`, a common label pointer, and a table-specific pointer to its local table/type helper. | Local DBC table/type argument; not a packet endpoint. |
| `0x00711632` | `CGGameObject_C_TypeBase__CanUseNow` stores `0x0181` as `GAME_ERROR_TYPE`; `Ui/Types.h` names it `ERR_USE_CANT_IMMUNE`. | Local game error. |

`CGGMTicketInfo__OnTicketMessage`'s actual native registrations are GM-ticket
opcodes (`0x0206`, `0x0208`, `0x0212`, `0x0218`, `0x04EE`, `0x04EF`, `0x04F1`,
`0x0328`), not `0x0181`. The disassembly review is bounded to the cached
build-12340 image, handler map, focused/all-literal searches, and source paths
listed here. No computed endpoint is inferred from enum names or source silence.
No native sender/receiver/body contract is admitted; no empty payload is
inferred.

### `0x01B6 SMSG_PLAYERBINDERROR` — reviewed catalog-only / nonblocking

Native handler registration at `0x006E8890` maps `0x01B6` to
`OnPlayerEvent` (`0x006E2E90..0x006E418F`), confirming S→C direction. The
handler dispatch table at `0x006E4190..0x006E42EF` routes opcode `0x01B6` to
`0x006E3492..0x006E34AA`; this branch calls local
`CGGameUI__DisplayError` with `0x014A` and returns handled without a datastore
read. wowdecomp `WoW/Source/Object/ObjectClient/Player_C.cpp:4491,9288–9290`
confirms registration and `case SMSG_PLAYERBINDERROR:
DisplayError(ERR_DEATHBINDALREADYBOUND); return 1;`. This proves receiver
direction and no field reads on this client branch. It does not establish body
length, accepted suffixes, packet boundary, or EOF behavior, so empty-body shape
must not be inferred.

AzerothCore revision `015976f5298ad374c4e6f8a8d22665946cb4ec32`,
`Opcodes.h:468` and `Opcodes.cpp:569`, supplies metadata and `STATUS_NEVER`;
reviewed game sources contain no sender/writer. Pinned wow_messages revision
`c649e09477528a36472f8c05baff60c0fc7db4d6` has no declaration, codec, or test.
Pinned wowdecomp revision `b1c71b8bd108823bca952f16c6f83a7ad33b9648` supplies
the registration and fixed-error receiver path only. Supplemental TrinityCore
3.3.5 checkout at `92127cd6252edb96fbfa36540db0eba17d0031fa` has catalog
metadata/`STATUS_NEVER`, no writer. These source absences do not override the
positive native receiver. All seven material `0x01B6` immediate hits in
`.upstream/native-12340/spec-041/01B6-SMSG_PLAYERBINDERROR-all-literals.txt`
were reviewed:

| Native address | Context | Disposition |
| --- | --- | --- |
| `0x004FD2C6` | Unlabelled local array-cleanup path passes this value beside a pointer, file-name pointer, and zero to a cleanup helper, then clears local slots. | Local cleanup argument; no network call. |
| `0x0056588D` | `CGUIMacros__LoadIcons` passes decimal 438 to `SStrDupA` as source-line metadata. | Local string-allocation diagnostic. |
| `0x00572F9F` | `CGRaidInfo__ClearRoster` passes the value to `CGGameUI__DisplayError`; `Ui/Types.h` names `ERR_RAID_YOU_LEFT=0x01B6`. | Local UI error. |
| `0x005E9131` | `CGCharacterInfo__UpdateInventoryAlerts` passes decimal 438 to `FrameScript_SignalEvent`; `Ui/Types.h` names event 438 `UPDATE_INVENTORY_DURABILITY`. | Local UI event. |
| `0x0063454B` | `StaticDBLoadAll` passes `0x01B6`, a common label pointer, and a table-specific pointer to its local table/type helper. | Local DBC table/type argument; not a packet endpoint. |
| `0x006CE744` | `CGPlayer_C__PlayerShutdownMessageHandlers` clears the registered `0x01B6` handler. | Genuine handler cleanup, not sender. |
| `0x006E888B` | `CGPlayer_C__PlayerInitializeMessageHandlers` installs `0x01B6` with `Packet_Group_9`; handler map resolves that group to `OnPlayerEvent`. | Genuine receiver registration. |

Native `.text` trace proves a registered S→C receiver and its full branch:
`0x006E4190..0x006E42EF` dispatches to `0x006E3492..0x006E34AA`, which displays
local error `0x014A` and returns handled without reading body fields. The branch
also performs no packet-buffer length/remaining check. The generic dispatcher's
exact body-boundary/EOF policy is outside this reviewed trace. AzerothCore's
pinned `STATUS_NEVER` slot has no sender/writer; wow_messages has no declaration;
no capture or independent body contract exists. Thus the native receiver has
been reviewed, but no typed body contract can be admitted. Under the bounded
criteria in `specs/CONTRACT.md`, retain the S→C opcode metadata as reviewed
catalog-only/nonblocking and add no codec or payload fixture. This disposition
is limited to “no body contract admitted for build 12340”; it does not assert
that the opcode is universally unused, that arbitrary suffixes are accepted, or
that an empty body is required. Reopen if a build-specific writer, capture,
length check, or other concrete body-layout evidence is found.

## Fixture and test record

Eleven independent synthetic body literals cover the six implemented codecs:

- `S041-017B-CS-GOSSIP-HELLO-FULL-GUID`
- `S041-017C-CS-GOSSIP-SELECT-OPTION-NO-CODE`
- `S041-017C-CS-GOSSIP-SELECT-OPTION-CODE`
- `S041-017C-CS-GOSSIP-SELECT-OPTION-EMPTY-CODE`
- `S041-017D-SC-SMSG_GOSSIP_MESSAGE-MIXED-OPTIONS-QUESTS`
- `S041-017D-SC-SMSG_GOSSIP_MESSAGE-EMPTY`
- `S041-017D-SC-SMSG_GOSSIP_MESSAGE-OPTIONS-32`
- `S041-017D-SC-SMSG_GOSSIP_MESSAGE-OPTIONS-33-DECLARED-CLAMPED`
- `S041-017E-SC-GOSSIP-COMPLETE-EMPTY`
- `S041-0180-SC-SMSG_NPC_TEXT_UPDATE-EIGHT-RECORDS`
- `S041-0224-SC-SMSG_GOSSIP_POI-ASYMMETRIC-COORDINATES`

`tests/spec_041.rs` exercises independent decode/encode/length, strict-prefix
and trailing behavior, count feasibility before allocation, acceptance at 32
options and quests, rejection of quest count 33 on decode/encode/length,
decoder clamping of declared option count 33 (and `u32::MAX`) to 32 processed
records, encoder rejection above 32 supplied options, and exact-maximum plus
maximum-plus-one cases for each native CString field. It also covers raw
language/flag/level/float bits and arbitrary bounded inputs. `0x0181` is tested through public
opcode metadata/resolution and has no synthetic payload fixture. `0x01B6` has
no payload fixture because no body contract is admitted. These fixtures are not
captures; no client execution or fuzz assurance is claimed.
