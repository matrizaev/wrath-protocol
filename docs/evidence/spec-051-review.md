# SPEC-051 native review and four-source adjudication

**Review scope:** 47 catalog slots, all admitted directions and conditional
bodies. Build-12340 support: 34 codec rows, 13 reviewed catalog-only rows.
No unresolved gate blocks bounded slice delivery. `0x046F` retains an explicit
body-shape evidence gap and is not claimed as codec coverage. Catalog-only means
no codec claim; catalog metadata stays present.

## Pinned evidence and limits

- Native client: 3.3.5a build 12340 PE32/i386, SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
  Cached image and disassembly identity: `.upstream/native-12340/manifest.json`.
- Native extraction: `.upstream/native-12340/spec-051/manifest.json`, binding
  the reviewed listing SHA-256
  `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`, 47
  opcode values, and 188 reports. Reports are navigation aids; their focused
  matches, literal references, symbols, and reconstructed source are not wire
  proof without the instruction/control-flow review recorded below.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.

Native handler dispatch is recorded in
`.upstream/native-12340/message-handler-excerpts.tsv`; reviewed receiver
instructions are retained as `message-handler-excerpts/*.asm`. Client sender
instructions are in the cached `.text` disassembly at the function addresses
below. The linked wowdecomp files are source-navigation aids; wire conclusions
come from native instructions and helper widths. The exact candidate wowm file
and line range for each schema-backed row are in the matching source-layout
section of [SPEC-051](../../specs/implemented/SPEC-051-battlegrounds-and-pvp.md). Exact
AzerothCore registration, reader, and writer locators are in that opcode's row
of [coverage](../../specs/COVERAGE.md). Those lower-priority sources are
compared against native behavior, not promoted to build-12340 proof.

Static code establishes field operations, control flow, and active message
handlers. It does not establish runtime captures, dispatcher suffix rejection,
packet boundaries, or server/client behavior outside the reviewed endpoints.
Complete-body APIs here reject trailing bytes by local codec policy; that is not
claimed as native EOF behavior. Where native handlers do not read all bytes,
other independent writer/schema evidence may establish the emitted body, but
must not be described as native EOF proof.

## Admitted codec rows

`D` is the pinned wowdecomp source location; `W` is the matching SPEC-051
candidate declaration; `A` is the AzerothCore body-use/source locator in the
coverage row. `W` and `A` are not independent native proof. Accepted literal
IDs link to exact synthetic bytes and named public-codec tests in the
[fixture index](../../tests/fixtures/spec_051/README.md).

| Opcode / direction | Native instruction/control-flow trace | Accepted body contract and four-source result | Literal |
| --- | --- | --- | --- |
| `0x014B` S→C | Registered `CGBattlefieldInfo__OnBattlefieldPortDenied` at `0x0054D4B0`; active handler performs its message-specific action without body reads. | Empty. D: `Ui/BattlefieldInfo.cpp`; W has no body declaration; A has no matching packet writer. Active-empty rule admits body; no EOF claim. | `S051-SC-014B-PORT-DENIED-EMPTY` |
| `0x0170` S→C | `CGGameUI::MessageHandler` at `0x00526530`, selected by registered opcode; branch reads one `u32` reason. | One raw `u32`. D: `Ui/GameUI.cpp`; no build-12340 W body declaration or A writer. Native branch admits layout. | `S051-SC-0170-QUEUE-REMOVED-ONE`, `...-ZERO`, `...-RAW` |
| `0x023C` C→S | `CGBattlefieldInfo::RequestBattlegroundInstanceInfo` at `0x0054E5B0`; body writes `u32` type, `u8` location and `u8` experience selector before send. | 6 bytes, preserve selector octets. D: `Ui/BattlefieldInfo.cpp`; W and A agree on byte widths. | `S051-CS-023C-LIST` |
| `0x023D` S→C | Registered `CGBattlefieldInfo__OnBattlefieldList` at `0x0054E390`; field helper calls establish GUID, `u8`, `u32`, two `u8`s, reward selectors/words, random conditional reward, `u32` count and `u32` instances. | Native order starts GUID, `fromAnywhere:u8`, type:`u32`, min/max:`u8`, then reward bytes; preserve raw selectors, branch on nonzero, count is `u32`. A writer has same byte order but labels min/max unknown and writes zero. W candidate instead places type before the first `u8`; rejected ordering. Variable count checked against remaining bytes. | `S051-SC-023D-LIST-MULTIPLE`, `...-RANDOM` |
| `0x0253` C→S | `Script_TogglePVP` at `0x00516840`; control flow sends empty toggle or one raw setter byte. | Empty or one raw `u8`; do not normalize boolean-like byte. D: `Ui/GameUI_Scripts.cpp`; W optional-byte candidate and A handler corroborate both paths. | `S051-CS-0253-TOGGLE-EMPTY`, `...-RAW` |
| `0x028C` S→C | Registered PvP-credit branch through `CGGameUI::MessageHandler` at `0x00526530`; reads honor `u32`, GUID `u64`, rank `u32`. | 16 bytes. D: `Ui/GameUI.cpp`; W/A widths and order agree. | `S051-SC-028C-PVP-CREDIT` |
| `0x02D3` C→S | `CGBattlefieldInfo::EnterWorld` at `0x0054CA50` sends opcode with no body writes. | Empty request. D: `Ui/BattlefieldInfo.cpp`; W and A handler agree; empty body does not establish transport EOF. | `S051-CS-02D3-STATUS-EMPTY` |
| `0x02D4` S→C | Registered `CGBattlefieldInfo__OnBattlefieldStatus` at `0x0054AE40`; queue slot `u32`; next 8 bytes retained as one raw word; fixed metadata; status selector read as `u32`; selector branches read distinct tails. | Empty queue-data case is 12 bytes. Otherwise fixed 23-byte header; `u32` status, then wait-queue `+8`, wait-join `+16`, in-progress `+21`; unknown selector has no tail. W's selector `u8` is wrong; A writes `u32`. Opaque 8-byte queue data avoids unproved decomposition. Raw selectors and joined-queue data preserved. | `S051-SC-02D4-STATUS-NONE`, `...-UNKNOWN`, `...-WAIT-QUEUE`, `...-WAIT-JOIN`, `...-IN-PROGRESS` |
| `0x02D5` C→S | `Script_AcceptBattlefieldPort` at `0x0054DA10`; writes the complete queue descriptor as `u64`, then action `u8`. | 9 bytes. D: `Ui/BattlefieldInfo_Scripts.cpp`; W splits same first eight octets into subfields; A handler reads compatible bytes. Keep descriptor opaque. | `S051-CS-02D5-PORT` |
| `0x02D6` C→S | `CGCharacterInfo` inspect request writer in `Ui/PaperDollInfoFrame.cpp:560–572` sends target GUID. | 8-byte GUID. W/A request side agrees. | `S051-CS-02D6-INSPECT-HONOR` |
| `0x02D6` S→C | Registered `CGCharacterInfo::Packet_MSG_INSPECT_HONOR_STATS` at `0x005E7A50`; after GUID, calls `u8`, `u16` twice, `u32` three times; destination fields confirm meanings. | 25 bytes: GUID, rank `u8`, two kill counts `u16`, three honor/kill words `u32`. W and A have same total but wrong boundaries/semantics; native wins. See ORACLE-051. | `S051-SC-02D6-INSPECT-HONOR-MIXED` |
| `0x02D7` C→S | Native battlemaster interaction sender writes one complete GUID before send. | 8-byte GUID. D: `Object/ObjectClient/Player_C.cpp` (`CGPlayer_C::TalkToBattleMaster`); W/A widths agree. | `S051-CS-02D7-BATTLEMASTER` |
| `0x02E0` C→S | `CGBattlefieldInfo::RequestScoreData` at `0x0054CE30` sends empty request. | Empty body. D: `Ui/BattlefieldInfo.cpp`; W client declaration is empty; A receives empty. | `S051-CS-02E0-PVP-LOG-EMPTY` |
| `0x02E0` S→C | Registered `Packet_MSG_PVP_LOG_DATA` at `0x0054D280`; raw arena selector gates two team rating blocks and names; raw completion selector gates winner byte; `u32` score count gates record variants and nested objective arrays. | Native score widths/order and conditional branches are implemented; preserve selector/score raw values. W Wrath schema absent (its server candidate is Vanilla); A writer is comparative only. `CGBattlefieldInfo::InitializeGame` (`0x0054E8D0–0x0054E8F1`) allocates score-record objects of `0x48` bytes and fills an 80-slot pointer table at `0x00BEA368` (4-byte stride, loop bound `0x140`). Separately, receiver `Packet_MSG_PVP_LOG_DATA` (`0x0054D280`) follows its declared `u32` count and does not validate it against 80; codec rejects counts over 80 as a fixed receiver-storage safety bound, not as an observed native count check. Each team-name `GetString` call receives a `0x60`-byte native destination (96 wire bytes including NUL); exact call/helper trace and limits are detailed below. Feasibility and limits are checked before allocation. | `S051-SC-02E0-PVP-LOG-ARENA`, `...-BG` |
| `0x02E1` C→S | `Script_LeaveBattlefield` at `0x0054C250` writes queue descriptor `u64`. | 8 opaque bytes. D: `Ui/BattlefieldInfo_Scripts.cpp`; W decomposes same eight bytes; A reader is compatible. | `S051-CS-02E1-LEAVE` |
| `0x02E3` C→S | Active spirit-healer queue sender writes full healer GUID. | 8-byte GUID. D: `Ui/GameUI.cpp`; W/A compatible. | `S051-CS-02E3-HEALER` |
| `0x02E4` S→C | Registered `CGGameUI::MessageHandler` branch at `0x00526530` reads healer GUID and `u32` time. | 12 bytes. D: `Ui/GameUI.cpp`; W/A agree. | `S051-SC-02E4-HEALER-TIME` |
| `0x02E9` C→S | `CGBattlefieldInfo::RequestPlayerPositions` at `0x0054CF60` sends empty request. | Empty body. D: `Ui/BattlefieldInfo.cpp`; W client declaration and A reader are empty. | `S051-CS-02E9-POSITIONS-EMPTY` |
| `0x02E9` S→C | Registered receiver `0x0054B3F0`; both teammate and carrier counts read as `u32`; each position is GUID plus two raw binary32 words; native arrays hold 40 teammates and two carriers. | Two `u32` counts and 16-byte records. W declares carrier count `u8` (rejected); A writes both counts as `u32`. Validate 40/2 storage capacities and feasibility before reserve/iteration. | `S051-SC-02E9-POSITIONS-EMPTY`, `...-MULTIPLE` |
| `0x02EC` S→C | Registered `Packet_Group_3` at `0x0054B510` reads complete player GUID. | 8 bytes. D: `Ui/BattlefieldInfo.cpp`; W/A agree. | `S051-SC-02EC-PLAYER-JOINED` |
| `0x02ED` S→C | Same registered handler at `0x0054B510`; complete GUID path. | 8 bytes. D: `Ui/BattlefieldInfo.cpp`; W/A agree. | `S051-SC-02ED-PLAYER-LEFT` |
| `0x02EE` C→S | `CGBattlefieldInfo::JoinBattlefield` at `0x0054CC70`, non-arena path; writes GUID, type, instance, group octet. | 17 bytes; retain raw group byte. D: `Ui/BattlefieldInfo.cpp`; W/A candidate widths agree. | `S051-CS-02EE-BG-JOIN` |
| `0x0358` C→S | Same `JoinBattlefield` function, arena path; writes GUID and three raw selector octets. | 11 bytes. D: `Ui/BattlefieldInfo.cpp`; W/A candidate widths agree. | `S051-CS-0358-ARENA-JOIN` |
| `0x03E4` C→S | `CGPlayer_C::ReportPVPAFK` at `0x006D74B0`; instructions `0x006D74BE–0x006D74FC` write opcode and full GUID via 8-byte helper, then send through `0x006B0B50`. | 8-byte full GUID. D: `Object/ObjectClient/Player_C.cpp`; W and A handler agree. Numeric all-literal report found sender missed by name-focused report. | `S051-CS-03E4-REPORT-AFK` |
| `0x03E5` S→C | Registered `OnPlayerEvent` at `0x006E2E90`; specific result branch reads three `u8`s then full GUID. | 11 bytes. D: `Object/ObjectClient/Player_C.cpp`; no W body schema or A writer. Native branch establishes fields. | `S051-SC-03E5-AFK-RESULT` |
| `0x04A6` S→C | Registered handler `0x006CBEA0` performs notification without reading body. | Active empty body. D: `Ui/GameUI.cpp`; W empty declaration corroborates; A has no body writer. No EOF claim. | `S051-SC-04A6-THROTTLED-EMPTY` |
| `0x04DE` S→C | Registered `CGBattlefieldInfo__OnBattlefieldManagerEntryInvite` at `0x0054B610`; three `u32` words. | Queue ID, area, expiry; 12 bytes. D: `Ui/BattlefieldInfo.cpp`; W/A agree. | `S051-SC-04DE-ENTRY-INVITE` |
| `0x04DF` C→S | `CGBattlefieldInfo::BattlefieldMgrEntryInviteResponse` at `0x0054D4F0`; queue ID and raw acceptance byte. | 5 bytes; do not coerce acceptance to bool. D: `Ui/BattlefieldInfo.cpp`; W/A byte widths agree. | `S051-CS-04DF-ENTRY-RESPONSE` |
| `0x04E0` S→C | Registered `CGBattlefieldInfo__OnBattlefieldManagerEntered` at `0x005498C0`; queue ID plus three raw octets. | 7 bytes. D: `Ui/BattlefieldInfo.cpp`; W/A widths agree; semantic labels remain raw where not established. | `S051-SC-04E0-ENTERED` |
| `0x04E1` S→C | Registered `CGBattlefieldInfo__OnBattlefieldManagerQueueInvite` at `0x0054B7A0`; queue ID plus raw warmup byte. | 5 bytes. D: `Ui/BattlefieldInfo.cpp`; W/A widths agree. | `S051-SC-04E1-QUEUE-INVITE` |
| `0x04E2` C→S | `CGBattlefieldInfo::BattlefieldMgrQueueInviteResponse` at `0x0054D630`; queue ID and raw acceptance byte. | 5 bytes. D: `Ui/BattlefieldInfo.cpp`; W/A widths agree. | `S051-CS-04E2-QUEUE-RESPONSE` |
| `0x04E3` C→S | `CGBattlefieldInfo::BattlefieldMgrQueueRequest` at `0x0054D590`; writes queue ID `u32`. | 4 bytes. D: `Ui/BattlefieldInfo.cpp`; no W declaration and A's registered handler is null/no-body. Native sender establishes client output. | `S051-CS-04E3-QUEUE-REQUEST` |
| `0x04E4` S→C | Registered `CGBattlefieldInfo__OnBattlefieldManagerQueueRequestResponse` at `0x0054B680`; two words and three selector octets. | 11 bytes; preserve all three raw octets. D: `Ui/BattlefieldInfo.cpp`; W/A widths agree. | `S051-SC-04E4-QUEUE-RESPONSE` |
| `0x04E5` S→C | Registered `CGBattlefieldInfo__OnBattlefieldManagerEjectPending` at `0x0054B750`; queue ID and raw removal selector. | 5 bytes. D: `Ui/BattlefieldInfo.cpp`; W has one unknown word and is wrong/truncated; no matching A writer. Native helper calls establish `u32+u8`. | `S051-SC-04E5-EJECT-PENDING` |
| `0x04E6` S→C | Registered `CGBattlefieldInfo__OnBattlefieldManagerEjected` at `0x005499C0`; queue ID plus three raw octets. | 7 bytes. D: `Ui/BattlefieldInfo.cpp`; W/A widths agree. | `S051-SC-04E6-EJECTED` |
| `0x04E7` C→S | `CGBattlefieldInfo::BattlefieldMgrExitRequest` at `0x0054D6D0`; writes queue ID `u32`. | 4 bytes. D: `Ui/BattlefieldInfo.cpp`; W/A widths agree. | `S051-CS-04E7-EXIT` |
| `0x04E8` S→C | Registered `CGBattlefieldInfo__OnBattlefieldManagerStateChanged` at `0x0054B7F0`; reads old and new state words. | 8 bytes, two distinct `u32`s. D: `Ui/BattlefieldInfo.cpp`; W uses unknown labels; native field destinations establish old/new ordering. | `S051-SC-04E8-STATE-CHANGE` |

## Exhaustive native `0x02E0` reference review

The numeric all-literal report contains ten immediate references. The focused
report has no opcode-name/function-name overlap or protocol-context candidate;
the handler-registration query resolves one direct `SetMessageHandler` call at
`0x0054E755`, mapping `0x02E0` to receiver `0x0054D280`. The related-function
send-call query returns `RequestScoreData` at `0x0054CE9B` and `SendCast` at
`0x0080B4EE`. Only the first carries this opcode: `RequestScoreData` pushes
`0x02E0` at `0x0054CE6D` into the message builder, then sends it. The `SendCast`
occurrence is not an opcode use; its sole `0x02E0` instruction is the function
prologue's `subl $0x2e0, %esp` stack reservation at `0x0080AC93`.

Every exhaustive immediate hit is accounted for:

| Address | Native context | Classification |
| --- | --- | --- |
| `0x0054CE6D` | `CGBattlefieldInfo::RequestScoreData` | Sender opcode; builds and sends empty request. |
| `0x0054E235` | `CGBattlefieldInfo::ShutdownGame` | Passes value to `ClientServices::ClearMessageHandler`; unregister, not body. |
| `0x0054E750` | `CGBattlefieldInfo::InitializeGame` | Passes value with receiver `0x0054D280` to `ClientServices::SetMessageHandler`. |
| `0x00725709`, `0x00725806` | `CGUnit_C::NamePlateAddOrUpdate` | `addl $0x2e0, %eax` computes an object-field address before copying three words; arithmetic, not opcode. |
| `0x0080AC93` | `SendCast` | `subl $0x2e0, %esp` reserves stack frame; its separate send at `0x0080B4EE` does not use this immediate as opcode. |
| `0x0082A616` | Unnamed routine beginning `0x0082A600` | `subl $0x2e0, %esp` reserves stack frame. |
| `0x009686D8` | `CSimpleMessageFrame::AddMessage` | `addl $0x2e0, %ecx` computes an object-field address before a helper call; arithmetic, not opcode. |
| `0x009C8190` | Unnamed short routine | Pushes `0x2e0` as an argument to helper `0x0095D080`; local code returns without a sender or handler call. No opcode meaning established. |
| `0x009CA2A2` | Unnamed short routine | Pushes `0x2e0` alongside `0x0A` to helper `0x0095D080`; local code returns without a sender or handler call. No opcode meaning established. |

Thus the three transport-relevant hits are request send, shutdown clear, and
receiver registration; remaining seven are unrelated arithmetic, stack
reservation, or unassociated helper arguments. The evidence index is an
exhaustive literal census, not proof by itself; classifications above use the
reviewed instruction contexts. The relevant 10-hit report is retained at
`.upstream/native-12340/spec-051/02E0-MSG_PVP_LOG_DATA-numeric-all-literals.txt`.

## Native arena team-name capacity

In native `Packet_MSG_PVP_LOG_DATA` (`0x0054D280`), the nonzero arena branch
reads both rating blocks, then loops twice at `0x0054D312–0x0054D32D`. At
`0x0054D320–0x0054D327`, it pushes `0x60`, passes the destination at
`0x00BEA0B0 + 0x60 * index`, and calls `CDataStore::GetString` at
`0x0047B480`; `0x0054D32A` advances to the second 96-byte slot. Thus each
native destination is exactly 96 bytes. The helper trace
`0x0047B480–0x0047B55D` treats `maxChars` as destination capacity, copies each
wire octet including a terminating NUL when present, and stops at NUL or the
capacity. If capacity is exhausted without NUL, it marks the datastore cursor
past its end and clears the first destination byte. Consequently, a complete
terminated team-name field consumed in this branch fits at most 96 wire bytes
(95 content bytes plus NUL). The helper does not return a protocol error for
missing/late NUL; this codec's strict C-string validation and exact-body policy
are local validation, not claims about native error or EOF handling.

Pinned wowdecomp corroborates the native path in
`WoW/Source/Ui/BattlefieldInfo.cpp:1616–1639`, declares
`CGBattlefieldInfo::m_teamNames` as `char[2][96]` in
`WoW/Source/Ui/BattlefieldInfo.h`, and reconstructs `GetString` at
`Engine/Source/Base/CDataStore.cpp:343–386`. AzerothCore
`Battleground::BuildPvPLogDataPacket` calls `ArenaTeamScore::BuildTeamInfoBlock`
for both teams; `Arena.cpp:60–63` writes `TeamName`, and pinned
`ByteBuffer.h:212–230` emits the string bytes plus NUL without an explicit
wire-size check. Its `ArenaTeam::SetName` 24-character rule is application
policy, not a wire bound. Pinned wowm's
`wow_message_parser/wowm/world/pvp/msg_pvp_log_data_server.wowm` is tagged only
`1.12` and has no arena-name branch; there is no Wrath server codec to adopt.
Therefore 96 is derived from the native destination/helper trace, not from
AzerothCore policy or the Vanilla candidate.

## Four-source conflicts and adjudications

1. **`SMSG_BATTLEFIELD_LIST` (`0x023D`).** Native and AzerothCore write
   `GUID, fromWhere:u8, type:u32, two u8 level/unknown words, rewards...`.
   Pinned wowm puts `type:u32` immediately after GUID and labels the following
   bytes unknown. The native order is implemented; AC's zero values do not
   establish native min/max semantics. Both random branches use nonzero
   selection and 32-bit instance counts. See `CGBattlefieldInfo` receiver and
   `BattlegroundMgr::BuildBattlegroundListPacket`.
2. **`SMSG_BATTLEFIELD_STATUS` (`0x02D4`).** Native reads the first post-slot
   eight bytes through one 64-bit operation and reads status selector as `u32`.
   AzerothCore emits the same 8-byte queue descriptor as component bytes and
   emits status `u32`; wowm's `u8` status selector conflicts. Preserve the
   descriptor as `u64` rather than treating lower-source field names as proven.
3. **Inspect-honor response (`0x02D6`).** Native destination/helper widths are
   GUID + `u8` + `u16` + `u16` + three `u32`s. Wowm and AzerothCore both have
   25-byte candidates with different word boundaries and meanings. Native
   wins; exact evidence is tracked in
   [ORACLE-051](../../specs/KNOWN-ORACLE-BUGS.md#oracle-051-inspect-honor-widths-and-report-afk-admission).
4. **Player positions (`0x02E9`).** Native and AzerothCore read/write both
   counts as `u32`; wowm declares carrier count `u8`. Native receiver capacities
   establish 40 teammate slots and two carrier slots; codec rejects larger
   counts before allocation. Count width and capacity are separate findings.
5. **PvP quest progress (`0x046F`).** Native `OnQuestUpdate` at
   `0x006D8030` reads quest ID and one further `u32` in the `0x046F` branch,
   then uses local quest data; it neither reads a third word nor checks packet
   end. Pinned wowm and AzerothCore writers both emit three `u32`s, but do not
   establish that native contract. Since complete body length and third-word
   semantics remain unproven, this row is reviewed catalog-only/nonblocking;
   no exact-length codec or accepted fixture is claimed.
6. **Battlefield join name collision (`0x023E`).** The wowm candidate
   `CMSG_BATTLEFIELD_JOIN` is explicitly 1.12-only; its source says it does not
   exist for 2.4.3/3.3.5. Build-12340 `JoinBattlefield` sends `0x02EE` or
   `0x0358`, never `0x023E`; do not apply the Vanilla `Map:u32` schema.
7. **Battlefield manager eject-pending (`0x04E5`).** Native reads queue ID and
   one selector byte. Wowm's one-`u32` candidate is incomplete; native wins.
8. **`CMSG_REPORT_PVP_AFK` (`0x03E4`).** Native send instructions prove the
   full GUID despite a name-focused search missing the sender. See ORACLE-051.
9. **Internal/reference spellings.** Pinned wowdecomp `WoW/Source/Net/Types.h` calls `0x02D5`
   `CMSG_BATTLEGROUND_PORT_AND_LEAVE`; the canonical catalog calls it
   `CMSG_BATTLEFIELD_PORT`. The `0x04E0` dispatch table labels the active
   handler `SMSG_BATTLEFIELD_MGR_ENTERING`, while the selected catalog/wowm name
   is `SMSG_BATTLEFIELD_MGR_ENTERED`. Native `0x046F` handler registration uses
   `SMSG_QUEST_UPDATE_ADD_PVP_CREDIT`, while the catalog/wowm name is
   `SMSG_QUESTUPDATE_ADD_PVP_KILL`. These are name differences, not alternate
   body contracts.
10. **Opaque selectors and words.** Any nonzero random/arena/completion/boolean-
   like selector follows the native branch predicate; raw input byte/word is
   retained. No enum coercion or application eligibility rule is imposed.

## Reviewed catalog-only rows (13)

These retain catalog entries but have no codec claim. Native absence statements
are bounded to the complete reviewed handler table, all focused/native literal
references and the target endpoint routines; they are not a universal proof
that no other build can use a value. `0x046F` is a special reviewed disposition:
a native handler reads an 8-byte prefix, but exact body layout is unestablished.
Each candidate was compared against pinned sources, including version tags and
AzerothCore `STATUS_NEVER`/`Handle_NULL` registrations. No unsupported or
arbitrary opaque codec is implemented.

| Opcode / direction candidate | Native review and lower-source disposition |
| --- | --- |
| `0x023E CMSG_BATTLEFIELD_JOIN` | 16 literal hits are reviewed. `CGCalendarEvent::SetInviteStatus` (`0x005F2750`) passes `0x023E` as a calendar status value to its state-update helper, then constructs/sends `CMSG_CALENDAR_EVENT_STATUS`; it is not the battleground opcode. Name-focused candidate points at `JoinBattlefield` (`0x0054CC70`), whose reviewed send branches emit `0x02EE` or `0x0358`, not `0x023E`. wowm schema is explicitly 1.12-only. AzerothCore `Handle_NULL`; do not admit cross-build `Map:u32`. |
| `0x046F SMSG_QUESTUPDATE_ADD_PVP_KILL` | Native handler registration is at `0x006E8935–0x006E893A` (opcode `0x046F` → `OnQuestUpdate`, `0x006D8030`); shutdown unregisters it at `0x006CE7A8`. `OnQuestUpdate` reads the common quest ID through the 4-byte helper at `0x006D803C–0x006D8045`; its opcode branch compares `0x046F` at `0x006D80EE` and reads one further `u32` at `0x006D82F7–0x006D8303`, then uses local quest data. No third-word read or packet-end check. The fourth numeric literal hit, `0x007E8EC7`, is an unrelated immediate passed by local helper code at `0x007E8E40` to `0x0076E5A0`, not a handler/sender path. Pinned wowm `smsg_questupdate_add_pvp_kill.wowm:1–7` and AzerothCore `QuestUpdateAddPvPKill::Write` (`QuestPackets.cpp:89–95`, packet declaration `QuestPackets.h:142`, caller `PlayerQuest.cpp:2559`) emit three `u32`s / 12 bytes; neither establishes complete native body or trailing policy. Final bounded disposition: no codec; do not treat the native 8-byte prefix, 12-byte source candidate, or missing EOF check as exact body length. Retain catalog metadata and explicit gap. All four numeric hits are in `.upstream/native-12340/spec-051/046F-SMSG_QUESTUPDATE_ADD_PVP_KILL-numeric-all-literals.txt`. |
| `0x028B CMSG_SET_PVP_TITLE` | Three literal hits (`CGWorldStateInfo::TimerUpdate` at `0x005488F0`, unresolved `0x006B0026` context, `OnGroupCommandResult` at `0x006CBEC0`); no `ClientServices::Send` or handler registration. AzerothCore `STATUS_NEVER`/null; no pinned wowm body schema. |
| `0x038A SMSG_JOINED_BATTLEGROUND_QUEUE` | No registered build-12340 receiver or native sender. The active joined/status notification is opcode `0x02E8`, outside this spec's 47 rows. No lower-priority build-12340 body evidence. |
| `0x04DB CMSG_PVP_QUEUE_STATS_REQUEST` | Sole literal hit is push-immediate `0x004A801A` inside `CSimpleAnimGroup_CreateAnimation` (`0x004A7E00`); no send/handler. AzerothCore null/never; no pinned body declaration. |
| `0x04DC SMSG_PVP_QUEUE_STATS` | Six literal hits are in `LoadMopaqFileSigningData`, `SFileAuthenticateArchiveEx`, and calendar-event arithmetic (`CGCalendarEvent::SetLockoutTime`, `ProcessUpdateEvent`); no send/handler. AzerothCore no active writer; no pinned body declaration. |
| `0x04E9 CMSG_BATTLEFIELD_MANAGER_ADVANCE_STATE` | Sole hit is push-immediate `0x0081CB72` in `CM2Scene::AllocateSpaceForHitList` (`0x0081CAD0`); no send/handler. AzerothCore null/never; no body schema. |
| `0x04EA CMSG_BATTLEFIELD_MANAGER_SET_NEXT_TRANSITION_TIME` | Two hits are push-immediates in `SpellVisualsComputeMountTransitionJumpVec` (`0x007FA930`) and `CM2Scene::AllocateSpaceForHitList` (`0x0081CAD0`); no send/handler. AzerothCore null/never; no body schema. |
| `0x0503 CMSG_AFK_MONITOR_INFO_REQUEST` | No native sender or body; AzerothCore null/never; no pinned body schema. |
| `0x0504 SMSG_AFK_MONITOR_INFO_RESPONSE` | No registered native receiver or send. Two hits are stack arithmetic in `GetAlphaMask` (`0x006176A0`) and `GruntLogin::Wait` (`0x008CA7F0`). AzerothCore never/no active writer; no pinned body schema. |
| `0x0505 CMSG_AFK_MONITOR_INFO_CLEAR` | No native sender or body; AzerothCore null/never; no pinned body schema. |
| `0x0519 CMSG_CLEAR_RANDOM_BG_WIN_TIME` | Sole hit is push-immediate `0x006E6357` in `OnItemEvent` (`0x006E6330`), passing `0x519` as a source line/immediate; no send/handler. AzerothCore null/never; no body schema. |
| `0x051A CMSG_CLEAR_HOLIDAY_BG_WIN_TIME` | No literal hit, sender, handler, or body in reviewed build-12340 endpoints. AzerothCore null/never; no pinned body schema. |

The earlier apparent blockers `0x014B`, `0x0170`, `0x03E5`, and `0x04A6`
are **not** catalog-only: native active message-specific handlers establish
their empty/field-bearing bodies as recorded in the admitted-row table. `0x046F`
is catalog-only for the narrower reason that native evidence does not establish
a complete codec body.

## Fixture and verification index

The accepted synthetic exact-byte cases, expected fields, lengths, public test
names, displaced inspect-honor candidate, and limits are listed in
[`tests/fixtures/spec_051/README.md`](../../tests/fixtures/spec_051/README.md).
The fixture suite covers empty/fixed/variable layouts, each status/list/PvP-log
branch, raw selectors, strict prefixes/suffixes, native count capacities,
score/name count bounds, and arbitrary byte inputs for every admitted decoder.
Twenty-two public tests include both battleground and arena `u32::MAX` objective
count fixtures rejected before allocation, plus an arena-name decoder fixture
with 96 content bytes before NUL rejected at offset 25. Five malformed count
fixtures and one malformed name fixture are catalogued in the fixture index.
This is not native execution, packet capture, or fuzzing. Fuzz infrastructure/smoke-run remains an explicitly
separate project gate; no fuzz assurance is claimed.
