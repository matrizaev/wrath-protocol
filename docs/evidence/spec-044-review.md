# SPEC-044 final wire-evidence review

This dossier records contract review for canonical SPEC-044. It is independent of
codec round trips and does not claim live packet captures, emulated-server
behavior, native EOF policy, or full-client compatibility.

## Pinned inputs and limits

- Client: unmodified WoW 3.3.5a build 12340; PE SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- Native artifacts: `.upstream/native-12340/client-12340.text.disassembly.txt`,
  `.upstream/native-12340/native-message-handler-map.tsv`,
  `.upstream/native-12340/client-services-send-call-sites.tsv`, opcode literal
  cross-references, and focused per-opcode reports in
  `.upstream/native-12340/spec-044/`. The image was not executed. Cached direct
  handler map contains 597 `SetMessageHandler` callsites (589 static opcode /
  handler pairs, eight requiring callsite review); registration entries are
  routing evidence, not body proof.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages matrizaev fork: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- Local literal files are synthetic independently constructed expectations,
  not native captures. Complete-body trailing-byte rejection is crate API
  policy unless a traced native routine independently establishes it.

## Admitted codec contracts

All multi-byte scalars are little-endian. Native trace establishes direction
and body layout for each admitted direction. Matching AzerothCore packet code,
pinned wowm declarations/generated codecs, and wowdecomp paths are cited as
corroboration or discrepancies; they do not overrule native instructions.

| Opcode | Direction / Rust type | Selected body contract | Native trace |
| --- | --- | --- | --- |
| `0x008C` | C→S `CmsgGuildDemote` | one NUL-terminated player-name CString | `Script_GuildDemote` `0x00522C90` writes opcode then `PutString(target)`; AC `GuildHandler.cpp` / `GuildPackets.h`; wowm `world/guild/cmsg_guild_demote.wowm`. |
| `0x0095` | C→S `CmsgMessageChat` | raw u32 type/language; target CString required for types 7/17, optional for 47, absent for other types; message CString always | `Script_SendChatMessage` `0x0050D170..0x0050D8A0` plus queued `ProcessThrottledChat` `0x005098B0..0x00509A47`; exact branch and source comparison in [SPEC-071 chat review](spec-071-emote-review.md). |
| `0x0096` | S→C `SmsgMessageChat` | u8 type, u32 language, u64 sender, u32 flags; type-selected route; counted NUL strings; tag u8; achievement u32 iff type is `0x30` or `0x31`; channel CString max 128 wire bytes | `OnMessageChat` `0x0050EBA0` delegates to `ChatMessageReceived` `0x0050BE70..0x0050C3BE`; branch, mask, channel helper bound and suffix trace in [SPEC-071 chat review](spec-071-emote-review.md). |
| `0x0097` | C→S `CmsgJoinChannel` | u32 channel ID, two raw u8 fields, channel CString, password CString | `InternalJoinChannel` `0x00507A80` writes all five fields in order; AC `ChannelHandler.cpp` and wowm TBC/Wrath layout corroborate. |
| `0x0098` | C→S `CmsgLeaveChannel` | u32 channel ID, channel CString | `InternalLeaveChannel` `0x005093F0` writes `channel->m_zoneChannelID` and name. Older wowm version omits ID; Wrath declaration includes it and matches native. |
| `0x0102` | C→S `CmsgEmote` | one raw u32 emote ID | `CGAuctionHouse::OnAuctionCommandResult` `0x0059FFB0..0x005A0440` writes opcode `0x0102`, raw value 3 through `Put(u32)` `0x0047B0A0`, then sends at `0x005A01D5`; details in [SPEC-071 emote review](spec-071-emote-review.md). `CGPlayer_C::SendTextEmote` sends distinct `0x0104`. |
| `0x0103` | S→C `SmsgEmote` | raw u32 emote ID, full u64 GUID (12 bytes) | Registered `OnPlayEmote` `0x006CFE70..0x006CFEE3`, registration `0x006E886B`; AC writer and wowm agree; [SPEC-071 emote review](spec-071-emote-review.md). |
| `0x0104` | C→S `CmsgTextEmote` | two raw u32 words, full u64 GUID (16 bytes) | `CGPlayer_C::SendTextEmote` `0x006DD9E0..0x006DDBAF`; AC reader and wowm agree; [SPEC-071 emote review](spec-071-emote-review.md). |
| `0x0105` | S→C `SmsgTextEmote` | full GUID, two u32 words, u32 name byte count, counted name span | Registered `CGChat::OnTextEmote` `0x00504070..0x0050412E`, registration `0x0050F242`; native consumes exactly count but does not establish NUL or EOF semantics. AC emits content-byte count plus terminal NUL; wowm emits NUL-inclusive count. Both forms are represented explicitly; [SPEC-071 emote review](spec-071-emote-review.md). |
| `0x01CB` | S→C `SmsgNotification` | one CString, max 4096 wire bytes including NUL | `Packet_SMSG_NOTIFICATION` `0x00401280`, registration `0x00405724`; `GetString` call at `0x004012A7` receives capacity `0x1000` and performs notification action; AC has sending paths; wowm declaration agrees. |
| `0x0219` | S→C `SmsgChatWrongFaction` | empty body | `OnPlayerEvent` registration `0x006E8A6C`; `Player_C.cpp` case displays faction error and returns without body reads. AC `SendWrongFactionNotice` sends zero bytes. This establishes no fields, not native EOF policy. |
| `0x0225` | C→S `CmsgChatIgnored` | full u64 GUID and raw u8 metadata | Native `CGChat::SendIgnoredResponse` `0x00500180` writes opcode `CMSG_CHAT_REPORT_IGNORED`, GUID, and byte. AC `HandleChatIgnoredOpcode` reads GUID and byte. Catalog name remains `CMSG_CHAT_IGNORED`; native internal name is evidence only. wowm's Wrath version includes the byte; 1.12 version does not. |
| `0x0291` | S→C `SmsgServerMessage` | raw u32 message ID and CString argument, max 1024 wire bytes including NUL | Registered `CGChat::OnServerMessage` `0x0050C980..0x0050CA7D`, registration `0x0050F275`; `GetString` at `0x0050C9A6` receives capacity `0x400`; AC `ChatPackets` writer and wowm agree. wow_messages uses `SMSG_SERVER_MESSAGE` for this numeric slot; this remains a source finding only. |
| `0x0299` | S→C `SmsgChatNotInParty` | one raw u32 error word | Registered `OnPlayerEvent` `0x006E2E90..0x006E418F`, registration `0x006E8AA2`; dispatch branch reads one u32 and performs local error selection. AC has catalog/comment only and wowm has no declaration; native layout controls. [SPEC-071 chat review](spec-071-emote-review.md). |
| `0x02A9` | S→C `SmsgChatPlayerNotFound` | one CString, max 305 wire bytes including NUL | `OnPlayerEvent` registration `0x006E8A7D`; branch at `0x006E3C24` calls `GetString` with capacity `0x131` and displays named error. AC `SendPlayerNotFoundNotice` writes CString; wowm agrees. |
| `0x02FD` | S→C `SmsgChatRestricted` | one raw u8 | `OnPlayerEvent` registration `0x006E8A91`; handler reads byte and acts on 0–3. Other octets are not rejected by native and are preserved; AC enum writer and wowm known-value declaration do not narrow codec validity. |
| `0x0331` | C→S `CmsgChatFiltered` | full u64 target GUID | Guarded type-7 branch in `CGChat::AddChatMessage` `0x00509DD0..0x0050B00B` writes opcode and both GUID halves before send at `0x0050A718`. AC is `Handle_NULL`, wowm absent; native sender controls. [SPEC-071 chat review](spec-071-emote-review.md). |
| `0x0332` | S→C `SmsgExpectedSpamRecords` | raw u32 count; interpret as signed for loop count; positive count selects that many CStrings; each NUL must occur within 512-byte native span | Registered `CGChat::ClientExpectedSpamRecordsHandler` `0x00501C70..0x00501DA5`, registration `0x0050F2E8`; exact reader/helper trace and limits in [SPEC-071 chat review](spec-071-emote-review.md). AzerothCore has no writer; wowm declaration is 1.12-only. |
| `0x033A` | S→C `SmsgDefenseMessage` | u32 area ID, u32 byte count, counted NUL-terminated text span | Registered `CGChat::OnDefenseMessage` `0x0050C850..0x0050C976`, registration `0x0050F262`; reads area, count and exactly the declared span, then uses text as channel message. Native does not validate NUL/count relation. Pinned wowm `SizedCString` writer counts the final NUL; no matching AzerothCore writer was found. |
| `0x033D` | S→C `SmsgMotd` | raw u32 line count; native signed comparison selects zero lines for nonpositive/high-bit values; positive count selects that many CStrings, each max 100 wire bytes including NUL | Registered `CKBSystem::Packet_SMSG_MOTD` `0x00551660..0x00551719`, registration `0x0055238C`; handler reads count then loops only while signed count is positive and passes capacity `0x64` to `GetString` at `0x005516B9`. AC Motd writer and wowm corroborate. |
| `0x03B3` | S→C `SmsgGmMessageChat` | common chat fields as `0x0096`; GM default route adds counted GM sender name; foreign-whisper, battleground, achievement, and monster routes omit that extra name; achievement ID follows tag | Registered `CGChat::OnGMMessageChat` `0x0050EBC0..0x0050EBD3`, registration `0x0050F318`, delegates to `ChatMessageReceived(msg, true)`. AC `Chat.cpp` chooses GM opcode and uses shared packet builder; route tests and common parser trace in [SPEC-071 chat review](spec-071-emote-review.md). |
| `0x03F0` | S→C `SmsgUserlistAdd` | u64 GUID, player-flags u8, channel-flags u8, raw u32 member count, channel CString max 128 wire bytes | Registered `CGChat::OnUserListAdded` `0x00504130..0x005042EE`, registration `0x0050F39E`; `GetString` at `0x00504178` receives capacity `0x80`; AC `Channel::JoinNotify` writes same order; wowm `world/social/smsg_userlist_add.wowm:11–18` matches the 3.3.5 layout. |
| `0x03F1` | S→C `SmsgUserlistRemove` | u64 GUID, channel-flags u8, raw u32 member count, channel CString max 128 wire bytes | Registered `CGChat::OnUserListRemove` `0x005042F0..0x0050448E`, registration `0x0050F3AE`; `GetString` at `0x0050432C` receives capacity `0x80`; AC `Channel::LeaveNotify` writes same order; wowm `world/social/smsg_userlist_remove.wowm:10–17` matches the 3.3.5 layout. |
| `0x03F2` | S→C `SmsgUserlistUpdate` | u64 GUID, player-flags u8, channel-flags u8, raw u32 member count, channel CString max 128 wire bytes | Registered `CGChat::OnUserListUpdate` `0x00500380..0x00500553`, registration `0x0050F3BE`; `GetString` at `0x005003C7` receives capacity `0x80`; AC `Channel::FlagsNotify` writes same order; wowm `world/social/smsg_userlist_update.wowm:11–18` matches the 3.3.5 layout. |

## Row-by-row pinned source comparison

The following comparison is against pinned wowdecomp, AzerothCore, and
wow_messages revisions listed above. wowdecomp references are source paths and
function offsets; native disassembly remains controlling. `No declaration` and
`no writer` mean repository searches were checked, not that other protocol
implementations cannot exist.

| Opcode | wowdecomp comparison | AzerothCore comparison | wow_messages comparison |
| --- | --- | --- | --- |
| `0x008C` | `Ui/GameUI_Scripts.cpp:1408–1427`, `Script_GuildDemote`, writes opcode plus `PutString(target)`; matches native. Its 48-byte Lua check is caller policy, not CString wire bound. `Script_CanGuildDemote` only queries permission. | `Handlers/GuildHandler.cpp` reader and `Server/Packets/GuildPackets.cpp` writer use one name CString; agree on fields. | `wowm/world/guild/cmsg_guild_demote.wowm` declares one CString; agrees. |
| `0x0095` | `Ui/ChatFrame_Scripts.cpp:42–~260`, `Script_SendChatMessage`, writes u32 type/language and target only for 7/17; `Script_SendAddonMessage` (`:857–920`) writes same form for whisper. `CGChat::ProcessThrottledChat`, `Ui/ChatFrame.cpp:~858–910`, always writes target then message for queued records; it is reached for types 7, 17, and 47. `CGPlayer_C::ClearAFK` (`Object/ObjectClient/Player_C.cpp:2761–2777`) and `SetAFK` (`:14311–14332`) send type 23 with message only. Native disassembly confirms these branches. Type 47 therefore has both direct message-only and queued target-plus-message forms. | `Handlers/ChatHandler.cpp:64–70,254–282` reads raw u32 type/language and target only for its whisper/channel branches; it does not corroborate the queued type-47 target form. Application dispatch/validation remains outside codec. | `wowm/world/chat/cmsg_messagechat.wowm:30–46` and generated Wrath codec select target for 7/17 and omit it for 47. This lower-source contract misses the native queued form; native direct and throttled instructions control. Generated type narrowing and size limits are not adopted. |
| `0x0096` | `Ui/ChatFrame.cpp:1482–~1650`, `CGChat::ChatMessageReceived`; field order, route predicates, counted names, and achievement tail match native for normal and GM dispatch. Its name/GUID abstraction does not override native masks. | `Server/Packets/ChatPackets.cpp` / `Chat.cpp:273–350` share fields and ordinary routes; monster and battleground target-name predicates differ from native in edge GUID masks. | `wowm/world/chat/smsg_messagechat.wowm:116–164` and manual `NamedGuid` share common fields but read a NUL name for any nonzero GUID; native route masks/counts control. |
| `0x0097` | `Ui/ChatFrame.cpp:4307–4360`, `InternalJoinChannel`, writes u32 channel ID, two u8 values, channel CString, password CString; matches native. | `Handlers/ChannelHandler.cpp` reads these fields in order; agrees. | `wowm/world/chat/cmsg_join_channel.wowm` and shared TBC/Wrath codec agree on the 3.3.5 layout. |
| `0x0098` | `Ui/ChatFrame.cpp:4889–~4950`, `InternalLeaveChannel`, writes channel ID then name CString; matches native. | `Handlers/ChannelHandler.cpp` reads channel ID/name; agrees. | Wrath `cmsg_leave_channel.wowm` / shared TBC-Wrath codec include ID and agree; Vanilla declaration omits ID and is not applicable. |
| `0x0102` | `Ui/AuctionHouse.cpp:1854–1860` sends opcode plus one raw u32 value 3; matches the native sender. `CGPlayer_C::SendTextEmote` is a distinct `0x0104` path. | `Server/Packets/ChatPackets.cpp:28–32` reads one u32; agrees. | `wowm/world/chat/cmsg_emote.wowm` and generated Wrath codec use one u32; enum narrowing is not adopted. |
| `0x0103` | `Object/ObjectClient/Player_C.cpp:3573–3585`, `Packet_SMSG_EMOTE`, reads u32 then full GUID; agrees. | `Server/Packets/ChatPackets.cpp:20–25` writes emote ID and GUID; agrees. | `wowm/world/chat/smsg_emote.wowm` and generated Wrath codec agree on 12 bytes; enum narrowing is not adopted. |
| `0x0104` | `Object/ObjectClient/Player_C.cpp:13202–~13230`, `SendTextEmote`, writes two u32 words and a full GUID; matches native. | `Handlers/ChatHandler.cpp:714–749` reads two u32 values and GUID; its ready-emote redirect is server behavior, not a wire branch. | `wowm/world/chat/cmsg_text_emote.wowm:3–10` and generated Wrath codec agree on 16 bytes; enum narrowing is not adopted. |
| `0x0105` | `Ui/ChatFrame.cpp:3323–~3345`, `OnTextEmote`, reads GUID, two emote words, count, then exactly that many bytes; matches native and leaves count/NUL relation unchecked. | `Handlers/ChatHandler.cpp:688–710` emits content-byte count followed by name bytes and NUL (with a separate empty-name case). | `wowm/world/chat/smsg_text_emote.wowm` / generated Wrath codec uses NUL-inclusive count. Both forms are accepted because native consumes the count without validating this relation. |
| `0x01CB` | `Client.cpp:373–~410`, `Packet_SMSG_NOTIFICATION`, reads bounded CString into 4096-byte array; agrees. The `SaveTabard` literal at `Object/ObjectClient/Player_C.cpp:11435–11470` is `SCRIPT_EVENT_TABARD_SAVE_PENDING` after sending `MSG_SAVE_GUILD_EMBLEM` (`0x01F1`), not another `0x01CB` packet. | Matching notification writers use one CString; receiver bound comes from native, not application policy. | `wowm/world/chat/smsg_notification.wowm` and generated shared codec declare one CString; agree on field shape. |
| `0x0219` | `Object/ObjectClient/Player_C.cpp:9458–9460`, `Packet_Group_9`, performs the faction-error action and returns without reading body fields; active empty-body action. | `Handlers/ChatHandler.cpp:828–831` `SendWrongFactionNotice` emits no fields; corroborates empty body. | `wowm/world/chat/smsg_chat_wrong_faction.wowm` declares `{}`; agrees. |
| `0x0225` | `Ui/ChatFrame.cpp:779–786`, `SendIgnoredResponse`, writes under internal name `CMSG_CHAT_REPORT_IGNORED`, full GUID, raw u8; agrees. | `Handlers/ChatHandler.cpp` reader consumes GUID and byte; agrees. | Wrath `cmsg_chat_ignored.wowm` / shared codec include metadata byte; Vanilla declaration is GUID-only and inapplicable. |
| `0x0291` | `Ui/ChatFrame.cpp:2319–~2350`, `OnServerMessage`, reads u32 message ID and bounded CString argument; agrees. | `Server/Packets/ChatPackets.cpp` writer emits the same fields; agrees. | `wowm/world/chat/smsg_server_message.wowm` / generated Wrath codec agree on u32 plus CString. |
| `0x0299` | `Object/ObjectClient/Player_C.cpp:9576–9586`, `Packet_Group_9`, reads one u32 and performs error selection; agrees. | `Opcodes.cpp` catalog/comment only; no matching body writer found. | No wowm declaration; native controls. |
| `0x02A9` | `Object/ObjectClient/Player_C.cpp:9589–9593`, `Packet_Group_9`, reads one CString into 305-byte array; agrees. | `Handlers/ChatHandler.cpp` / `ChatPackets` player-not-found notice writes CString; agrees on field. | `wowm/world/chat/smsg_chat_player_not_found.wowm` and generated shared codec agree on CString. |
| `0x02FD` | `Object/ObjectClient/Player_C.cpp:9628–9650`, `Packet_Group_9`, reads raw u8; only values 0–3 select UI actions. | Chat restriction packet writer uses one byte; its enum is not a wire-validity restriction. | `wowm/world/chat/smsg_chat_restricted.wowm` uses u8; generated enum's known values do not narrow native codec validity. |
| `0x032D` | `Object/ObjectClient/Player_C.cpp:9653–9657` contains a body-looking CString case in shared switch, but native has no registration for this opcode. Not active-body proof. | `STATUS_NEVER`; a CString helper exists but has no caller. | `wowm/world/chat/smsg_chat_player_ambiguous.wowm` and generated codec declare CString; disagreement in evidence strength does not establish native routing. |
| `0x0331` | `Ui/ChatFrame.cpp:1287–1293`, `AddChatMessage`, sends opcode plus full target GUID on guarded whisper-filter path; matches native. | `Opcodes.cpp` is `STATUS_NEVER/Handle_NULL`; no reader. | No wowm declaration; native sender controls. |
| `0x0332` | `Ui/ChatFrame.cpp:1983–~2010`, `OnCheckReloadSpamFilter`, reads raw count, signed-selects positive records and reads bounded CStrings; agrees with native. | No matching writer found. | `wowm/world/chat/smsg_expected_spam_records.wowm` explicitly marks 1.12 only / unsupported for Wrath; not adopted as Wrath layout evidence. |
| `0x033A` | `Ui/ChatFrame.cpp:2284–~2310`, `OnDefenseMessage`, reads area u32, count u32, and exactly the declared span; NUL/count relation is not validated. | No matching AzerothCore writer found. | `wowm/world/chat/smsg_defense_message.wowm:8–11` and generated Wrath codec declare area plus `SizedCString`; writer counts final NUL (`smsg_defense_message.rs::write_into_vec`). |
| `0x033D` | `Ui/CKBSystem.cpp:19–45`, `Packet_SMSG_MOTD`, reads raw count, signed-selects lines, each through 100-byte CString buffer; agrees. | `MotdMgr` packet writer emits count and CStrings; agrees on shape. | `wowm/world/chat/smsg_motd.wowm` declares u32 count and CString array; agrees on shape. |
| `0x03B2` | No opcode construction found. Name-overlap candidates `Script_BNSendWhisper` (`0x0053A030`) and `CGLCD::OnWhisper` (`0x0084A530`) were traced; neither constructs `0x03B2`. | Catalog `STATUS_NEVER/Handle_NULL`; no body reader. | No declaration. Retain reviewed catalog-only disposition. |
| `0x03B3` | `Ui/ChatFrame.cpp:1663–1665`, `OnGMMessageChat`, delegates to `ChatMessageReceived(msg, true)`; agrees with native shared parser and GM-only default sender name. | `Chat.cpp` selects GM opcode and uses common packet builder; route differences remain native-defined. | `wowm/world/chat/smsg_gm_messagechat.wowm` / generated Wrath codec share body contract; native route predicates control. |
| `0x03F0` | `Ui/ChatFrame.cpp:5975–~6010`, `OnUserListAdded`, reads GUID, two u8 flags, u32 count, 128-byte CString; agrees. | `Channel::JoinNotify` writes same order. | `wowm/world/social/smsg_userlist_add.wowm:11–18` and generated Wrath codec agree. |
| `0x03F1` | `Ui/ChatFrame.cpp:6023–~6055`, `OnUserListRemove`, reads GUID, flag u8, u32 count, 128-byte CString; agrees. | `Channel::LeaveNotify` writes same order. | `wowm/world/social/smsg_userlist_remove.wowm:10–17` and generated Wrath codec agree. |
| `0x03F2` | `Ui/ChatFrame.cpp:5202–~5230`, `OnUserListUpdate`, reads GUID, two u8 flags, u32 count, 128-byte CString; agrees. | `Channel::FlagsNotify` writes same order. | `wowm/world/social/smsg_userlist_update.wowm:11–18` and generated Wrath codec agree. |

### Native literal/index census and candidate dispositions

Focused and all-instruction reports were generated for all 26 owned opcode
values and all 27 names recognized by the native/project extraction index
(including `CMSG_CHAT_REPORT_IGNORED`) from the pinned complete build-12340
disassembly; the reproducible query set emits 106 reports under
`.upstream/native-12340/spec-044/`. The cache also retains 52 older uppercase
filename reports, byte-identical to lowercase query results (158 report files
total). Reproduce from repository root with
`python3 .upstream/native-12340/cache-spec-044-evidence.py`. Project catalog
source name `SMSG_SERVER_MESSAGE` is not recognized by the native extractor (exact
error: `Unknown opcode name or number: SMSG_SERVER_MESSAGE`); its native opcode
and spelling are covered by numeric query `0x0291` and `SMSG_CHAT_SERVER_MESSAGE`.
All-literal counts below are candidate instruction references, not message
counts. For all rows, candidate sender and
handler relationships were resolved through full instruction/control flow and
`ClientServices::Send` / `SetMessageHandler` sites; the following positive and
misleading leads are recorded explicitly:

- `0x008C`: 74 literals. `Script_GuildDemote` at `0x00522CD9` is the sender.
  `Script_CanGuildDemote` is only a query. Two send calls inside
  `CGPlayer_C::OnLootResponse` do not use `0x008C`; its native source sends
  `CMSG_LOOT_RELEASE` (`Player_C.cpp:8524–~8550`).
- `0x0095`: 32 literals. Five sender functions were traced: `Script_SendChatMessage`,
  `Script_SendAddonMessage`, `CGChat::ProcessThrottledChat`, `CGPlayer_C::ClearAFK`,
  and `CGPlayer_C::SetAFK`. The latter two use type 23 and message-only bodies;
  addon sends include target only for type 7; the conditional direct sender uses
  types 7/17; the queue emits target-plus-message for types 7/17/47. Type 47
  direct sends omit target. This closes the missed queued branch; fixtures
  `S044-0095-CS-MESSAGECHAT-BATTLENET-DIRECT` and
  `S044-0095-CS-MESSAGECHAT-BATTLENET-THROTTLED`, plus test
  `client_message_chat_battlenet_accepts_direct_and_throttled_layouts`, cover
  both forms and the ambiguous target-only prefix.
- `0x0097`: 15 literals; `InternalJoinChannel` is the only body-bearing sender.
  `0x0098`: 71 literals; the unlabelled literal at `0x005095CA` is inside
  `InternalLeaveChannel`, whose send at `0x00509613` writes opcode, ID, CString.
- `0x0096`, `0x0103`, `0x0105`, `0x01CB`, `0x0219`, `0x0291`, `0x0299`,
  `0x02A9`, `0x02FD`, `0x0332`, `0x033A`, `0x033D`, `0x03B3`, `0x03F0`,
  `0x03F1`, `0x03F2`: each direct receive candidate is the cited handler
  registration/init/shutdown or its exact handler dispatch. `0x0219`'s two
  guild-bank literals and arena-team literal, `0x02A9`'s LFG literal, and
  `0x01CB`'s tabard event literal are unrelated local constants; `SaveTabard`
  sends `MSG_SAVE_GUILD_EMBLEM` (`0x01F1`).
- `0x0102`: 61 literals; `CGAuctionHouse::OnAuctionCommandResult` writes the
  four-byte request. `0x0104`: 597 literals, but only
  `CGPlayer_C::SendTextEmote` constructs that client opcode; remaining references
  are non-message immediates (including arithmetic/frame/record-size uses), with
  no direct handler registration. `0x0225`: 14 literals; only
  `CGChat::SendIgnoredResponse` is the matching message constructor. Other voice
  session/channel occurrences are local voice-operation codes.
- `0x0331`: 2 literals; only the guarded `CGChat::AddChatMessage` send branch.
  `0x032D`: zero direct literals and no direct registration; its indirect
  `Packet_Group_9` candidate remains unadmitted. `0x03B2`: 3 literals, all
  non-message immediate uses; its two whisper-name overlaps do not construct
  this opcode.

Exact per-opcode counts and full candidate instructions are in files
`<opcode>-all-literals.txt`; the reviewed `0x032D` routing exception also has
`SMSG_CHAT_PLAYER_AMBIGUOUS-routing-review.txt`. The complete handler map, full
`ClientServices::Send` index, and extraction procedure remain in the pinned
cache identified above. No code-symbol name or isolated literal was treated as
proof.

For the six `0x0095`–`0x0105` chat/emote bodies and the three SPEC-071 chat
bodies, the linked review supplies exact instruction ranges, lower-source paths,
branch predicates, fixture IDs, and trace limits. Native bounded CString limits
are detailed below. The owner fixture list is
[`tests/fixtures/spec_044/README.md`](../../tests/fixtures/spec_044/README.md).

## Native bounded CString limits

The native `CDataStore::GetString` helper is `0x0047B480..0x0047B55D`. Its
caller-supplied `maxChars` counts destination bytes including the NUL; when
capacity is exhausted before NUL, native sets its read cursor beyond the body
end and clears destination string. The same behavior is explicit in pinned
wowdecomp `Engine/Source/Base/CDataStore.cpp:343–398`; native helper instructions
are the controlling evidence. Thus these admitted CStrings accept at most
`capacity - 1` content bytes. The configured limits are not copied from
AzerothCore policy: matching wowm declarations and AC writers corroborate field
order/types but do not override native receiver bounds.

| Body field | Native bounded reader evidence | wowdecomp cross-check | Maximum wire bytes (content bytes) |
| --- | --- | --- | ---: |
| `SMSG_NOTIFICATION` text | `Packet_SMSG_NOTIFICATION` `0x00401280`; push `0x1000` then `GetString` call at `0x004012A7` | `WoW/Source/Client.cpp:373–378` | 4096 (4095) |
| `SMSG_CHAT_SERVER_MESSAGE` text | `CGChat::OnServerMessage` `0x0050C980`; push `0x400` then `GetString` call at `0x0050C9A6` | `WoW/Source/Ui/ChatFrame.cpp:2319–2328` | 1024 (1023) |
| `SMSG_CHAT_PLAYER_NOT_FOUND` name | `OnPlayerEvent` branch `0x006E3C24`; push `0x131` then `GetString` call at `0x006E3C32` | `WoW/Source/Object/ObjectClient/Player_C.cpp:9589–9593` | 305 (304) |
| `SMSG_MOTD` each line | `CKBSystem::Packet_SMSG_MOTD` `0x00551660`; push `0x64` then `GetString` call at `0x005516B9` | `WoW/Source/Ui/CKBSystem.cpp:19–45` | 100 (99) |
| `SMSG_USERLIST_ADD` channel | `CGChat::OnUserListAdded` `0x00504130`; push `0x80` then `GetString` call at `0x00504178` | `WoW/Source/Ui/ChatFrame.cpp:5975–5985` | 128 (127) |
| `SMSG_USERLIST_REMOVE` channel | `CGChat::OnUserListRemove` `0x005042F0`; push `0x80` then `GetString` call at `0x0050432C` | `WoW/Source/Ui/ChatFrame.cpp:6023–6032` | 128 (127) |
| `SMSG_USERLIST_UPDATE` channel | `CGChat::OnUserListUpdate` `0x00500380`; push `0x80` then `GetString` call at `0x005003C7` | `WoW/Source/Ui/ChatFrame.cpp:5202–5212` | 128 (127) |
| `SMSG_MESSAGECHAT` / `SMSG_GM_MESSAGECHAT` channel route | `ChatMessageReceived` `0x0050BE70`; type `0x11` branch pushes `0x80` at `0x0050C024`, then calls `GetString` at `0x0050C032` | `WoW/Source/Ui/ChatFrame.cpp:1485–1596` | 128 (127) |

The latent, unregistered `0x032D` ambiguous-player branch also passes capacity
`0x131` at `0x006E3C86..0x006E3C94`; this is candidate-path evidence only and
adds no codec. `SMSG_EXPECTED_SPAM_RECORDS` capacity 512 is in the linked
SPEC-071 review. Independent boundary tests accept maximum representable
content and reject max-plus-one for each admitted field; encoder length checks
apply the same native limits. These boundaries do not claim server-side
AzerothCore caps, live packet captures, native packet EOF policy, or generic
limits on other CString fields.

## Reviewed catalog-only / nonblocking

### `SMSG_CHAT_PLAYER_AMBIGUOUS` (`0x032D`, catalog direction S→C)

The references contain positive leads, all reviewed and adjudicated:

- wowm declares one CString at
  `wow_message_parser/wowm/world/chat/smsg_chat_player_ambiguous.wowm:1–4`;
  its comment says emulators do not send it. Generated TBC/Wrath codec matches
  that candidate body.
- AzerothCore catalog marks the server opcode `STATUS_NEVER`. A helper
  `WorldSession::SendPlayerAmbiguousNotice` at `Handlers/ChatHandler.cpp:821–826`
  writes a CString, but repository search finds no caller.
- Native `Packet_Group_9` switch arithmetic sends `0x032D` to target
  `0x006E3C86`, where code reads a CString with capacity 305 wire bytes
  (including NUL) and displays the ambiguous-player error. However the cached
  direct handler-registration inventory has no
  `0x032D` row among 597 direct `SetMessageHandler` callsites; adjacent
  `0x0219`, `0x0299`, `0x02A9`, and `0x02FD` registrations do route to this
  handler. The exact static-data/switch trace is reproducible with
  `.upstream/native-12340/spec-044/cache-spec-044-evidence.py` and recorded in
  `SMSG_CHAT_PLAYER_AMBIGUOUS-routing-review.txt`. Focused and exhaustive
  literal reports reveal no separate native sender or registration evidence.
- The native CString branch is a concrete latent candidate, not proof that
  opcode `0x032D` reaches that handler at runtime. With no native registration
  and no called matching server writer, the bounded build-12340 review does not
  admit an active message direction/body contract. Keep catalog metadata, do
  not add a CString codec or empty body, and do not claim universal nonexistence.
  Reopen if concrete native routing or capture evidence appears.

This disposition follows `specs/CONTRACT.md` catalog-only policy: known positive
leads were fully examined and adjudicated, not ignored because of `STATUS_NEVER`
or silence. No packet fixture is appropriate.

### `CMSG_GM_WHISPER` (`0x03B2`, catalog direction C→S)

- wowm has no body declaration; AzerothCore is `STATUS_NEVER/Handle_NULL`.
- Native name-overlap candidates `Script_BNSendWhisper`
  (`0x0053A030..0x0053A14F`) and `CGLCD::OnWhisper`
  (`0x0084A530..0x0084A567`) were traced and do not construct opcode `0x03B2`.
  The full cached `ClientServices::Send` inventory has no matching opcode
  construction. Exact focused/all-literal findings are in
  `.upstream/native-12340/spec-044/CMSG_GM_WHISPER-{focused,all-literals}.txt`.
- Retain catalog-only / nonblocking; no body or empty-body claim. Reopen on
  native sender/body evidence.

## Fixture and test coverage

[`tests/fixtures/spec_044/README.md`](../../tests/fixtures/spec_044/README.md)
indexes 71 valid exact-byte body files plus six malformed witnesses: one GM
sender-name count overlap and five defense-message trailing/count/terminator cases.
They supplement admitted message directions, raw/min/max scalar boundaries,
both server text-emote count conventions, and GM chat route branches (including
independent `0x03B3` fixtures for `0x08`, each `0x24..=0x26` selector, and both
`0x30..=0x31` achievement tails), MOTD signed-count boundaries
including inspectable distinct raw negatives `0x80000000`/`0xFFFFFFFF`
(`S044-033D-SC-MOTD-HIGHBIT-COUNT` and
`S044-033D-SC-MOTD-HIGHBIT-MAX-COUNT`), user-list raw maximum counts, and empty
wrong-faction body. The 39 public tests
check literal decoding, separately constructed encoding, exact lengths, bounded
CString capacities, every strict prefix for representative layouts, forbidden
trailing bytes, malformed strings/counts, all 256 chat restriction octets, and
arbitrary-input behavior across each decoder. Named GM regressions
`gm_message_chat_foreign_whisper_and_battleground_routes_omit_gm_name` and
`gm_message_chat_achievement_routes_omit_gm_name_and_keep_tail` check the six
independent layouts, GM-name absence, and achievement-ID presence. Regression
`gm_message_chat_rejects_sender_name_count_that_overlaps_route_and_message_suffix`
uses `S044-03B3-SC-GM-MESSAGECHAT-GM-NAME-COUNT-SUFFIX-OVERLAP` to prove a count
that fits the remaining input only by consuming required route/message/tag bytes
is rejected before name parsing. `defense_message_rejects_trailing_bytes_and_malformed_sized_nul_counts` checks
complete-body suffix rejection, zero-count rejection, required final NUL, a
truncated declared span, and the `u32::MAX` count's checked boundary failure.
`message_opcode_constants_match_catalog_rows_and_directional_widths` checks each
admitted type's opcode constant against its canonical catalog row,
resolver and direction-specific integer width. No fuzz
infrastructure or native captures are claimed.
