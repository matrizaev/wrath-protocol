# SPEC-040 quest evidence checkpoint

Status: **complete for SPEC-040 row admission**. All 41 opcode slots now resolve
to 33 directional codec contracts across 32 codec-bearing slots, plus nine
reviewed catalog-only/nonblocking slots. Native artifacts are static build-12340
disassembly; they do not prove packet captures, server production, frame
boundaries, or native EOF policy.

## Pinned inputs

- Native client build 12340 SHA-256: `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- wow_messages revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wowdecomp revision: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- Reusable native per-opcode reports: ignored `.upstream/native-12340/spec-040/`; reproduce all 82 focused/exhaustive reports with `python3 .upstream/native-12340/cache-spec-040-evidence.py`. Script verifies client SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8` and `.text` SHA-256 `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`; cache provenance is documented in `.upstream/native-12340/README.md` and `manifest.json`.

## Implemented from completed native/source comparison

### `0x019B CMSG_QUEST_CONFIRM_ACCEPT` (C→S)

Native `Script_ConfirmAcceptQuest` (`0x0058C910`) constructs a CDataStore,
puts opcode `0x019B`, puts `CGQuestInfo::m_pendingQuest`, finalizes, and sends at
`0x0058C955`. Disassembly shows the opcode immediate at `0x0058C919` and send
call; `Engine/Source/Base/CDataStore.cpp::Put(uint32_t)` (`0x0047B0A0`) writes
four bytes. Native body is one LE u32 quest ID. Pinned wowm declaration and
Rust codec agree; AzerothCore `QuestConfirmAcceptClient::Read` in
`src/server/game/Server/Packets/QuestPackets.cpp:118–121` reads one u32.

Accepted codec: `CmsgQuestConfirmAccept` in
`src/world/messages/quest/confirm_accept.rs`. Independent fixture:
`S040-019B-CS-QUEST-CONFIRM-ACCEPT`.

### `0x019C SMSG_QUEST_CONFIRM_ACCEPT` (S→C)

Native registration is `ClientServices::SetMessageHandler` in
`Object/ObjectClient/Player_C.cpp:4502`; target `Packet_SMSG_QUEST_CONFIRM_ACCEPT`
is `0x006CBC50`. Native disassembly compares message ID with `0x019C`, reads
u32 through `CDataStore::Get(uint32_t)` (`0x0047B3C0`), reads NUL-terminated
title with `GetString` (`0x0047B480`), then reads full u64 GUID with
`Get(uint64_t)` (`0x0047B400`), and calls `CGQuestInfo::ConfirmAcceptQuest`.
The reconstruction at the same address agrees. AzerothCore
`QuestConfirmAccept::Write` in `QuestPackets.cpp:61–68` writes quest ID, title,
GUID; wowm declares the same order. Native disassembly at
`0x006CBC71..0x006CBC7F` passes `0x400` and calls `CDataStore::GetString`
(`0x0047B480`). In helper `0x0047B480..0x0047B55D`, instructions
`0x0047B504..0x0047B51D` copy bytes through NUL; exhausting supplied maximum
without NUL advances read position beyond datastore end (`0x0047B53E..0x0047B554`).
Thus NUL must fit within 1024 wire bytes; title content maximum is 1023 bytes.
Reviewed handler excerpt:
[`0x006CBC50_OnQuestConfirm.asm`](../../.upstream/native-12340/message-handler-excerpts/0x006CBC50_OnQuestConfirm.asm).
Codec enforces that native reader bound. wow_messages' generated Rust additionally
requires UTF-8 and caps body size at 268 bytes; neither restriction is native
wire evidence and neither is imposed here. This trace establishes string bound
and terminator consumption, not complete-body EOF behavior.

Accepted codec: `SmsgQuestConfirmAccept` in `confirm_accept.rs`. Independent
fixture: `S040-019C-SC-QUEST-CONFIRM-ACCEPT` (non-UTF8 title bytes). Boundary
test accepts 1023 content bytes and rejects 1024 for read and write.

### `0x019D CMSG_PUSHQUESTTOPARTY` (C→S)

Native `CGPlayer_C::PushQuestToParty` (`0x006D4F00`) puts opcode `0x019D`, then
quest ID as u32, finalizes, and sends (`0x006D4F43`). The cached disassembly
shows both values passed to `CDataStore::Put(uint32_t)`; source reconstruction
agrees. AzerothCore `PushQuestToParty::Read` (`QuestPackets.cpp:123–126`) and
pinned wowm both read one u32.

Accepted codec: `CmsgPushQuestToParty`. Independent fixture:
`S040-019D-CS-PUSH-QUEST-TO-PARTY`.

### `0x0276 MSG_QUEST_PUSH_RESULT`: direction-specific native bodies

Native client send paths include `CGQuestInfo::QuestGiverFinished`
(`0x0058CA70`; `QuestFrame.cpp:155–177`) and another quest response path in
`Player_C.cpp:6835–6841`. They put opcode, full u64 GUID, quest ID u32, and
result u8. The `CDataStore::Put` overloads at `0x0047B0A0` and `0x0047B100`
write the evidenced scalar widths. Client-to-server body length: 13 bytes.

Native receive registration is in `Player_C.cpp:4539` to `Packet_Group_9`;
`NetClient::ProcessMessage` dispatches only registered IDs. The selected native
`OnPlayerEvent` branch at `0x006E3A31` reads full u64 GUID and then one u8
result, and returns handled. Server-to-client body length: 9 bytes. This does
not include the client-only quest ID.

AzerothCore separates `QuestPushResultClient::Read` (GUID + quest ID + u8,
`QuestPackets.cpp:98–105`) from `QuestPushResult::Write` (GUID + enum u8,
`QuestPackets.cpp:70–74`). Pinned wowm's Wrath `MSG` declaration and generated
codec use only GUID + enum u8 for the bidirectional message; that declaration
matches native S→C but omits native C→S quest ID. Native build evidence controls.
The codec retains result octets raw rather than rejecting unknown enum values.

Accepted codecs: `CmsgQuestPushResult` (13 bytes) and `SmsgQuestPushResult`
(9 bytes), both in `push_result.rs`. Independent fixtures:
`S040-0276-CS-QUEST-PUSH-RESULT` and `S040-0276-SC-QUEST-PUSH-RESULT`.

## Final bounded dispositions for eight remaining rows

Each row below is retained as `reviewed catalog-only / nonblocking`: opcode
metadata remains visible, but no codec or guessed empty-body fixture is exposed.
This is a bounded build-12340 conclusion, not proof that no other client build or
custom server uses these opcodes. Complete native reports are in the ignored
cache under `.upstream/native-12340/spec-040/`; every report is generated with
`--max-refs 10000`, so exhaustive literal listings are not truncated.

### `0x002A CMSG_FLAG_QUEST` (catalog direction C→S only)

- **Native:** `002A-focused.txt` has zero handler registrations, zero handler
  operands, and zero transport-context literal candidates. Function-name hits
  `CGQuestInfo__SetRewardFactionFlags` (`0x0058BB90..0x0058BB9D`, stores a
  global UI flag) and `Script_QuestFlagsPVP` (`0x0058C3E0..0x0058C426`) are
  local quest/UI APIs, not packet endpoints. All 188 raw `.text` literal hits
  are retained in `002A-all-literals.txt` (130 move, 32 compare, 13 arithmetic,
  13 push). `CGChat__AddChatMessage` has two matches (`0x0050A12F`,
  `0x0050AD03`) and a direct send at `0x0050A718`; both are chat-type comparisons,
  while that send constructs opcode `0x0331` at `0x0050A6E4`. Other push contexts
  call local tutorial, calendar, model, item-stat, interaction, and text/UI APIs.
  No path writes `0x002A` as the sent opcode.
- **wow_messages:** no message schema or generated codec for this opcode; the
  pinned Wrath opcode-name table does not list it.
- **AzerothCore:** only `Opcodes.h:72` metadata and `Opcodes.cpp:173`
  `STATUS_NEVER/Handle_NULL`; no packet class, reader, or writer.
- **wowdecomp:** `Net/Types.h:50` declares numeric catalog value only; quest/UI
  references inspected do not construct or parse this message.

### `0x002B CMSG_FLAG_QUEST_FINISH` (catalog direction C→S only)

- **Native:** zero handler registrations and zero handler operands. Six focused
  candidates are unrelated allocator/connection stack arithmetic in
  `WoWConnection__FreeSendList` (`0x00466E87`, `0x00466EEA`),
  `WowConnection__DoMessageReads` (`0x00467D43`), and
  `WowConnection__DoWrites` (`0x004688C8`), plus `ClientConnection__GetCharacterList`
  (`0x006B14E8`, `0x006B1501`), where `0x2B` is stored in local connection
  state and passed to string formatting. All 74 raw hits are retained in
  `002B-all-literals.txt` (21 move, 28 compare, 11 arithmetic, 14 push).
  `CGChat__AddChatMessage` has one match (`0x0050A63A`) and a direct send at
  `0x0050A718`; the match is a chat-type branch, while the send constructs opcode
  `0x0331` at `0x0050A6E4`. No path writes `0x002B` as the sent opcode.
- **wow_messages:** no message schema or generated codec; no opcode-name entry.
- **AzerothCore:** `Opcodes.h:73`, `Opcodes.cpp:174` catalog metadata mapped to
  `STATUS_NEVER/Handle_NULL`; no packet codec.
- **wowdecomp:** `Net/Types.h:51` numeric catalog declaration only; no quest
  message constructor/reader found in reviewed quest and network paths.

### `0x002C CMSG_CLEAR_QUEST` (catalog direction C→S only)

- **Native:** no handler registration or sender. Five function-name overlaps
  are local clear operations: `TSList_COMPLETED_QUESTS__Clear` (`0x005B4CF0`),
  `CGQuestLog__ClearQuest` (`0x005DEC10`), and three DBCache clear helpers
  (`0x0066B510`, `0x0066F010`, `0x0066F0A0`). The sole focused transport-symbol
  match, `ClientServices__Report` at `0x006B280D`, is `addl $0x2c,%esp`
  argument cleanup. All 679 raw hits are in `002C-all-literals.txt` (484
  arithmetic, 51 compare, 62 move, 58 push, 24 other). Other-instruction hits
  include `ret $0x2c`, `enter $0x6c,$0x2c`, and packed shifts. Cross-reference
  against all 462 direct `ClientServices__Send` callsites finds 21 same-function
  overlaps; none receives `0x002C` as opcode. In `Script_SendAddonMessage`
  (`0x0050063D`) and `Script_SendChatMessage` (`0x0050D3BA`, `0x0050D3CC`,
  `0x0050D4C1`, `0x0050D675`), `0x2C` is a chat-type selector; both construct
  opcode `0x0095` (`0x005006C2`, `0x0050D824`) before their send calls at
  `0x0050071F` and `0x0050D870`. The other 19 send-call overlaps comprise 18
  stack/stride arithmetic overlaps (17 instruction hits): `Script_UseSoulstone`
  (`0x0051ADD3`), `CGGameUI__AcceptLevelGrant` (`0x00521B08`), `Script_GrantLevel`
  (`0x00523163`), `CGPartyInfo__ChangeRaidDifficulty` (`0x0052D946`),
  `Script_CommentatorUpdatePlayerInfo` (`0x005692A3`),
  `Script_CommentatorEnterInstance` (`0x005696E3`),
  `Script_CommentatorSetSkirmishMatchmakingMode` (`0x0056AC93`),
  `Script_TakeInboxItem` (`0x005711C3`), `Script_SwapRaidSubgroup` (`0x00573C93`),
  `Script_SetRaidTarget` (`0x00574AB3`), `Script_QueryAuctionItems` (`0x0059BE24`),
  `CGGuildBankInfo__EnterWorld` (`0x005A577D`),
  `Script_LearnPreviewTalents` (`0x005C6B49`), `CGPlayer_C__OnLootResponse`
  (`0x006D53B3`, shared by send calls `0x006D546C` and `0x006D5665`),
  `AreaTriggerCheck` (`0x006DBE33`), `LootRoll` (`0x006FBC73`), and
  `CGGameObject_C__Use` (`0x0070F683`). The remaining overlap is
  `Spell_C_SpellFailed` pushing tutorial ID `0x2C` (`0x00808356`) to
  `CGTutorial__TriggerTutorial` (`0x00530840`). Push contexts resolve to local
  UI, DBC, object, string, or helper calls, not opcode writes.
- **wow_messages:** no message schema or generated codec; no opcode-name entry.
- **AzerothCore:** `Opcodes.h:74`, `Opcodes.cpp:175` metadata plus
  `STATUS_NEVER/Handle_NULL`; no packet class/reader/writer.
- **wowdecomp:** `Net/Types.h:52` numeric catalog declaration; `QuestLog.cpp`
  `CGQuestLog::ClearQuest` is local UI state, not a wire codec.

### `0x0187 CMSG_QUESTGIVER_QUEST_AUTOLAUNCH` (catalog direction C→S only)

- **Native:** `0187-focused.txt` finds no registration/handler and no send
  call. Complete raw list has ten hits (`0187-all-literals.txt`): two auction
  validation constants (`0x0059D1B8/0x0059D1CE`); `StaticDBLoadAll` source-line
  argument at `0x0063422C`; object/cache/UI helper arguments at
  `0x006AA7E6`, `0x0072CE18`, `0x00754762`, `0x007D8684`, `0x007DA70A`; a
  `FrameScript_SignalEvent` argument in `OnPlayerEvent` (`0x006E39E9`); and a
  compare at `0x0099F7E6`. No literal is a packet send. The `StaticDBLoadAll`
  number is passed with source path `0x00A26E8C` (`.\\DBClient.cpp`), as are
  adjacent sequential values; it is not a wire registration.
- **wow_messages:** `wow_message_parser/wowm/world/quest/cmsg_questgiver_quest_autolaunch.wowm`
  declares `{}`; generated Wrath opcode decoder requires empty body.
- **AzerothCore:** `QuestPackets.h:162–168` has no-read `Read`; `QuestHandler.cpp:525–527`
  handler is empty. These are reference behavior, not native wire proof.
- **wowdecomp:** `Net/Types.h` catalog entry only; no matching packet reader or
  sender in inspected quest/network sources. Native endpoint/body contract is
  not established, so empty source candidates are not admitted.

### `0x0190 CMSG_QUESTGIVER_CANCEL` (catalog direction C→S only)

- **Native:** no handler registration, handler operand, or name overlap. The
  complete 35-literal report is `0190-all-literals.txt`: 9 arithmetic, 3
  compare, 9 move, 14 push. `Script_StartAuction` has direct send at
  `0x0059FC66`, but `0x0190` at `0x0059FA7F` is passed to
  `CGGameUI__DisplayError`; that failure branch returns at `0x0059FA94`, before
  the send path, which constructs opcode `0x0256` at `0x0059FBFA`.
  `WowConnectionNet__PlatformInit` (`0x004696E3`) is stack reservation
  `sub $0x190,%esp`; other push literals go to frame-script signaling,
  display-error, DBC/source-line, string/allocator, or unrelated UI helpers.
  `StaticDBLoadAll` occurrences pair numeric values with `.\\DBClient.cpp`.
- **wow_messages:** `cmsg_questgiver_cancel.wowm` declares `{}`; generated Wrath
  decoder requires empty body.
- **AzerothCore:** `QuestHandler.cpp:381–384` ignores raw `WorldPacket` and closes
  gossip; this does not establish native body length. No corresponding packet
  class reader is present.
- **wowdecomp:** `Net/Types.h` catalog value only; no client packet sender/reader
  found in inspected source paths. No native endpoint/body contract admitted.

### `0x0193 CMSG_QUESTLOG_SWAP_QUEST` (catalog direction C→S only)

- **Native:** no sender/receiver registration or transport-context hit.
  `CGAuctionHouse__OnAuctionCommandResult` has direct send at `0x005A01D5`,
  but that path constructs opcode `0x0102` and returns at `0x005A01F0`; the
  `0x0193` immediate at `0x005A01F9` is in the alternate failure branch and is
  passed to `CGGameUI__DisplayError`. All five raw hits are disambiguated in
  `0193-all-literals.txt`: `0x0057177E` and `0x00571A65` pass event IDs to
  `FrameScript_SignalEvent`; `0x006342F8` is a `.\\DBClient.cpp` source-line
  argument in `StaticDBLoadAll`; `0x007E5EB6` is an object-pointer helper
  argument in `PLAYERNAMEDESC__CreateWorldText`.
- **wow_messages:** `cmsg_questlog_swap_quest.wowm` and generated Wrath codec
  declare two ordered raw u8 slot fields.
- **AzerothCore:** `QuestPackets.cpp:107–112` reads `Slot1`, then `Slot2` as
  u8s; `QuestHandler.cpp:386–392` logs them and applies quest-log policy.
- **wowdecomp:** `Net/Types.h` catalog entry; no corresponding client-side
  sender/reader found in inspected quest/network code. Source agreement alone
  cannot establish build-12340 native sender or direction, so no two-byte codec
  is admitted.

### `0x0195 SMSG_QUESTLOG_FULL` (valid empty body, S→C)

- **Native:** `CGPlayer_C__PlayerInitializeMessageHandlers`
  (`0x006E83B0..0x006E866A`) registers opcode `0x0195` to
  `OnQuestGiverEvent` (`0x006D7F10..0x006D7FED`) at callsite
  `0x006E866F`; shutdown clears it at `0x006CE608`. The dispatcher range-checks
  the opcode, indexes byte table `0x006D8018`, and maps `0x0195` to selector 8;
  jump-table case `0x006D7FCA..0x006D7FDD` calls
  `CGGameUI__DisplayError(0xA6)` and returns handled without reading the supplied
  body pointer. Active message-specific handling with no field reads establishes
  the empty body; native trailing-byte and EOF behavior remain untraced. All ten literal hits
  are in `0195-all-literals.txt`; other occurrences are UI/event IDs, error
  paths, initialization/clear registration, and `StaticDBLoadAll` source-line.
- **wow_messages:** `smsg_questlog_full.wowm` and generated Wrath codec declare
  empty body.
- **AzerothCore:** `QuestPackets.h:29–34` constructs a zero-size packet and
  writes no fields; `PlayerQuest.cpp:1033–1034` sends it when quest log is full.
- **wowdecomp:** `Player_C.cpp` dispatches `SMSG_QUEST_LOG_FULL` to
  `CGGameUI::DisplayError(ERR_QUEST_LOG_FULL)` and returns handled without body
  reads. This corroborates the active empty-body handler.
- **Contract:** empty body. Complete-body decoding rejects suffix bytes as local
  API policy; native trailing-byte handling is not established.

### `0x019A SMSG_QUESTUPDATE_ADD_ITEM` (catalog direction S→C only)

- **Native:** no handler registration, handler operand, opcode-name overlap, or
  send path. All seven raw hits are in `019A-all-literals.txt`:
  `0x0056F46F/0x0056F4C3` are `FrameScript_SignalEvent` arguments in
  `Script_RespondMailLockSendItem`; `0x0058B2D3` is local string handling;
  `0x0063436F` is a `.\\DBClient.cpp` source-line argument in
  `StaticDBLoadAll`; `0x006B08E2` calls
  `CGGameUI__DisplayError(0x19A)` in `ClientConnection__HandleLogoutResponse`;
  `0x0070AED0` is a `ClntObjMgrObjectPtr` argument; `0x0093A7BB` is passed to
  an unnamed local helper in a data/validation path. No body read/write use is
  established.
- **wow_messages:** `smsg_questupdate_add_item.wowm` and generated shared Wrath
  codec require `required_item_id: u32`, then `items_required: u32` (8 bytes).
- **AzerothCore:** `QuestPackets.h:117–121` constructs size-zero packet and
  writes no fields; `PlayerQuest.cpp:2523–2524` sends it. This materially
  conflicts with wow_messages.
- **wowdecomp:** numeric catalog entry only; no client body reader found in
  inspected quest sources. Native evidence admits neither source layout. Keep
  conflict explicit; no codec or source-preferred guess.

## Completion disposition

SPEC-040 now has no unresolved row disposition: 33 directional codecs cover 32
opcode slots; nine opcode slots are documented `reviewed catalog-only /
nonblocking` (the eight above plus pre-existing `0x0489 CMSG_START_QUEST`).
Catalog-only rows remain visible in opcode and coverage catalogs and are excluded
from codec/fixture counts. No guessed empty codecs or fixtures were added.
Full source/native comparison records and fixture IDs for the admitted codecs
remain in the feature spec and fixture README. Static evidence limits above
remain; they are not compatibility claims.
