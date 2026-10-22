# SPEC-045 wire-evidence review

This dossier closes SPEC-045's reviewed contracts and catalog-only dispositions
for unmodified WoW 3.3.5a build 12340. It does not claim packet captures,
client execution, server production, complete global runtime-catalog census,
native frame boundaries, native EOF/trailing-byte policy, fuzz assurance, or
full-client compatibility. Local strict complete-body suffix rejection is
crate API policy unless explicitly stated otherwise.

## Inputs, reproducibility, and trace limits

- Client: WoW 3.3.5a build 12340; PE SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- Native `.text` disassembly SHA-256:
  `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- Native cache/query generator: `.upstream/native-12340/cache-spec-045-evidence.py`.
  It verifies cached PE and `.text` digests and reuses existing static artifacts;
  it does not execute or re-disassemble the client. Query reports and
  symbol-bounded instruction windows are navigation aids, not wire proof.
- The 59 checked-in literals in `tests/fixtures/spec_045/` are synthetic
  independent expectations. Their names and case groups are indexed in
  [`the fixture dossier`](../../tests/fixtures/spec_045/README.md).

## Admitted body contracts

All multi-byte scalars below are little-endian. Every admitted C→S row has a
native client sender and every S→C row has an active native client handler. The
traced packet-specific helpers establish body field order. Native code generally
does not establish generic message EOF behavior.

| Opcode | Direction / body contract | Native evidence and adjudication |
| --- | --- | --- |
| `0x0099` `SMSG_CHANNEL_NOTIFY` | `selector:u8`, channel CString (max 128 wire bytes), then selector-specific tail below | Active `CGChat::OnChannelNotify` at `0x0050E120`, registered by `CGChat::InitializeGame` (`0x0050EDD0`); native switch reads each field. |
| `0x009A` `CMSG_CHANNEL_LIST` | channel CString | `Script_ListChannelByName` `0x004FE630` → `ChannelCommand` `0x004FE460` writes opcode + CString. AzerothCore `HandleChannelList` reads CString. |
| `0x009B` `SMSG_CHANNEL_LIST` | `display:u8`, channel CString (max 128 wire bytes), `channel_flags:u8`, `count:u32`, then `max(i32(count), 0)` records `guid:u64, member_flags:u8` | Active `CGChat::OnChannelList` `0x00505DC0`; zero display uses regular handler and every nonzero display routes to `OnDisplayChannelList` `0x00503990`. Both handler loops use signed i32 comparisons. AzerothCore `Channel::List` `Channel.cpp::List` writes display byte `1`, name, flags, count, then records. |
| `0x009C` `CMSG_CHANNEL_PASSWORD` | channel CString, password CString | `Script_SetChannelPassword` `0x004FE720` writes both strings. AC reader agrees. |
| `0x009D` `CMSG_CHANNEL_SET_OWNER` | channel CString, new-owner CString | `Script_SetChannelOwner` `0x004FE810` → `ChannelPlayerCommand` `0x004FE330`; AC reader agrees. |
| `0x009E` `CMSG_CHANNEL_OWNER` | channel CString | `Script_DisplayChannelOwner` `0x004FE830` → `ChannelCommand`; AC reader agrees. |
| `0x009F`–`0x00A6` `CMSG_CHANNEL_MODERATOR`, `UNMODERATOR`, `MUTE`, `UNMUTE`, `INVITE`, `KICK`, `BAN`, `UNBAN` | channel CString, player-name CString | Native script wrappers `0x004FE950`, `0x004FE970`, `0x004FE990`, `0x004FE9B0`, `0x004FE9D0`, `0x004FE9F0`, `0x004FEA10`, `0x004FEA30` call `ChannelPlayerCommand` `0x004FE330`. AC readers consume the same two strings. |
| `0x00A7` `CMSG_CHANNEL_ANNOUNCEMENTS` | channel CString | `Script_ChannelToggleAnnouncements` `0x004FEA50` → `ChannelCommand`; AC reader agrees. |
| `0x03AF` `CMSG_VOICE_SESSION_ENABLE` | `voice_enabled:u8`, `microphone_enabled:u8`, both raw octets | Native `EnableMicrophoneHandler` `0x007DC770` and `EnableVoiceChatHandler` `0x007DFEA0` write two bytes. AC skips two u8s. wowm calls them booleans; codec preserves noncanonical values because native server reader does not validate them. |
| `0x03CC`–`0x03CF` channel silence/unsilence voice/all requests | channel CString, player-name CString | Native `Script_ChannelSilenceVoice` `0x00501140`, `ChannelSilenceAll` `0x00501250`, `ChannelUnSilenceVoice` `0x005012F0`, `ChannelUnSilenceAll` `0x00501400` call `ChannelPlayerCommand` on channel paths. Party/session-specific local actions are not wire layouts. |
| `0x03D2` `CMSG_CHANNEL_DISPLAY_LIST` | channel CString | `Script_GetNumChannelMembers` `0x00505190` calls `ChannelDisplayCommand` `0x004FE530`, which writes opcode + selected channel CString. AC shares `HandleChannelList`. |
| `0x03D3` `CMSG_SET_ACTIVE_VOICE_CHANNEL` | `session_type:u32`, channel-name CString | `ComSatClient_SetCurrentSessionI` `0x007DF150` writes the raw word then string; AC reader skips u32 then CString. |
| `0x03D5` `SMSG_CHANNEL_MEMBER_COUNT` | channel CString (max 128 wire bytes), `flags:u8`, `count:u32` | Active `CGChat::OnChannelMemberCount` `0x004FB540` reads these fields. AC `HandleGetChannelMemberCount` response writes this order. |
| `0x03D6` `CMSG_CHANNEL_VOICE_ON`; `0x03D7` `CMSG_CHANNEL_VOICE_OFF` | channel CString | `Script_ChannelVoiceOn` `0x004FEA70` and `Script_ChannelVoiceOff` `0x004FEA90` call `ChannelCommand`. This overrides wowm's empty `0x03D6` declaration; AC's voice-on handler ignores body and is not a conflicting reader. |
| `0x03DA` `SMSG_AVAILABLE_VOICE_CHANNEL` | `session:u64`, `session_type:u8`, channel CString (max 128 wire bytes), player GUID `u64` | Active `Packet_SMSG_AVAILABLE_VOICE_CHANNEL` `0x006CD0E0` reads session/type/name/player in order. |
| `0x03DB` `CMSG_ADD_VOICE_IGNORE` | player-name CString | `FriendList::AddVoiceIgnore` `0x006B62C0` and `AddOrDelVoiceIgnore` `0x006B6130` write a string. Native source opcode spelling is `CMSG_VOICE_ADD_IGNORE`; catalog spelling is retained. |
| `0x03DC` `CMSG_DEL_VOICE_IGNORE` | full player GUID `u64` | `FriendList::DelVoiceIgnore` `0x006B6410` writes full GUID. Native source spelling is `CMSG_VOICE_DEL_IGNORE`; no string is sent. |
| `0x03EF` `CMSG_SET_CHANNEL_WATCH` | channel CString | `Script_SetChannelWatch` `0x004FFC30` → `ChannelCommand`; AC reader agrees. |
| `0x03F3` `CMSG_CLEAR_CHANNEL_WATCH` | empty body | `Script_ClearChannelWatch` `0x004FFC50` writes opcode and immediately sends; it writes no body bytes. Native sender wins over wowm CString and AC's channel-name read. |
| `0x0410` `CMSG_DECLINE_CHANNEL_INVITE` | channel CString | `Script_DeclineInvite` `0x004FFCC0` → `ChannelCommand`; AC reader agrees. |

### `SMSG_CHANNEL_NOTIFY` selector table

Native `OnChannelNotify` reads the selector and bounded channel name before its
switch. `CString` tails below use a 516-byte destination including NUL where
native passes `extra[516]`.

| Selector | Tail |
| --- | --- |
| `0x00`, `0x01` | one full GUID |
| `0x02` | `flags:u8`, `zone_channel_id:u32`, `channel_flags:u32`, optional extra CString when bytes remain |
| `0x03` | `zone_channel_id:u32`, `suspended:u8` |
| `0x04`–`0x06`, `0x0A`, `0x11`, `0x13`, `0x19`–`0x1C`, `0x1F`–`0x21` | no selector-specific tail |
| `0x07`, `0x08`, `0x0D`–`0x10`, `0x17`, `0x18`, `0x23`, `0x24` | one full GUID |
| `0x09`, `0x0B`, `0x16`, `0x1D`, `0x1E` | one bounded CString |
| `0x0C` | full GUID, old flags u8, new flags u8 |
| `0x12`, `0x14`, `0x15` | two full GUIDs in wire order |
| `0x22` | one full GUID |
| `0x25`–`0xFF` | native fallback performs no selector-specific read; codec preserves raw selector and opaque remaining body bytes |

Native selector `0x24` is a message-specific active branch not named in pinned
wowm or AzerothCore's 0–35 table. It reads a GUID, updates the channel voice
flag, optionally rebuilds the display list, and returns. The Rust enum retains
it as `NativeCase36`, not an invented semantic name. For selector `0x02`, native
checks whether bytes remain after its three fixed fields and reads an extra
bounded CString only when present. The lower-priority wowm optional-u32 fields
are not adopted.

### Voice/COMSAT server-to-client contracts

Native active handlers are registered through `CGPlayer_C::PlayerInitializeMessageHandlers`
(`0x006E83B0`) or `CGChat::InitializeGame` (`0x0050EDD0`). Reconstructed
handlers in `Player_C.cpp` and `ChatFrame.cpp` corroborate actions/field order;
the native instructions control.

| Opcode | Handler / exact body |
| --- | --- |
| `0x039E` `SMSG_VOICE_SESSION_ROSTER_UPDATE` | `OnVoiceSessionRosterUpdate` `0x006CCF10`: session GUID u64, network ID u16, type u8, name CString max 128 wire bytes, key `[u8;16]`, IP u32, port u16, total member count u8, local GUID u64, local network ID u8, local flags u8, then `max(count-1,0)` remote records of GUID u64 + priority u8 + talker-priority u8 + flags u8 (11 bytes each). Native fixed array holds 40 remote entries, so codec bounds total count to 41. Native formats the header IP/port into each in-memory `VoiceRosterMember::m_address[32]`; that derived address is not serialized per remote member. |
| `0x039F` `SMSG_VOICE_SESSION_LEAVE` | `OnVoiceSessionLeave` `0x006CD1B0`: talker GUID u64, session GUID u64. |
| `0x03A2` `SMSG_VOICE_SET_TALKER_MUTED` | `OnVoiceSetTalkerMuted` `0x006CD210`: GUID u64, raw muted u8. |
| `0x03B1` `SMSG_VOICE_PARENTAL_CONTROLS` | `OnVoiceSessionParentalControls` `0x006CFEF0`: raw voice-chat u8, raw microphone u8. |
| `0x03E3` `SMSG_VOICE_CHAT_STATUS` | `CGChat::OnVoiceStatusChanged` `0x00500240`: raw status u8. |

`SMSG_AVAILABLE_VOICE_CHANNEL` is detailed in the admitted-contract table.
Noncanonical voice/status octets are retained; native UI interpretation is not a
codec validity restriction. For roster count zero native computes signed
`count - 1` and executes no remote loop; the codec preserves raw zero with no
remote records. High counts that would overflow the native fixed array are
rejected before allocation.

## Pinned-source comparison and resolved discrepancies

Source comparison follows native disassembly > wowdecomp > matching AzerothCore
> wow_messages. Exact source roots are the pinned revisions above. The following
matrix accounts for all 45 slots and their sole catalogued direction; wowm and
its generated Rust codec are one source lineage, not independent oracles.

| Slots | wowdecomp comparison | AzerothCore comparison | wow_messages comparison / native resolution |
| --- | --- | --- | --- |
| `0x0099` | `Ui/ChatFrame.cpp::CGChat::OnChannelNotify` reconstructs selector dispatch and field reads. | `Chat/Channels/Channel.cpp::MakeNotifyPacket` and `ChannelMgr.cpp::MakeNotOnPacket` corroborate selector/name prefixes; notification callers supply tails. | `chat/smsg_channel_notify.wowm` and `world/shared/smsg_channel_notify_tbc_wrath.rs` cover source cases through `0x23`; native adds case `0x24`, preserves raw unknown selectors, and controls selector `0x02`'s optional CString tail. |
| `0x009A`–`0x00A7` | `Ui/ChatFrame_Scripts.cpp` channel script wrappers call `ChannelCommand` or `ChannelPlayerCommand`; exact per-opcode symbols/addresses are in admitted-contracts. | `Handlers/ChannelHandler.cpp` readers consume matching one- or two-CString bodies; channel validation remains application policy. | Matching `chat/cmsg_channel_*.wowm` declarations and `world/shared/cmsg_channel_*_vanilla_tbc_wrath.rs` codecs corroborate CString layouts. Native sender paths control. |
| `0x00A8` | No native packet sender/receiver path; channel data accessors do not establish wire use. | `HandleChannelModerateOpcode` reads one CString. | `chat/cmsg_channel_moderate.wowm` and shared Rust codec declare one CString, but positive source candidates do not establish native wire use; reviewed catalog-only/nonblocking. |
| `0x039E`, `0x039F`, `0x03A2`, `0x03B1`, `0x03DA`, `0x03E0`–`0x03E3`, `0x03FC` | Reconstructed chat/player handlers corroborate the active actions and field reads; exact native handler names and offsets are tabulated above. | No matching voice/COMSAT response writer or typed reader establishes these bodies. | No matching Wrath wowm/Rust body declarations for these response messages. Native active-handler traces control; the four no-field handlers are valid empty-body messages, not catalog-only. |
| `0x03A0`, `0x03A1`, `0x03B0` | No message-specific native endpoint. | No matching active typed endpoint; the `0x03A1` map entry is a null handler. | No matching body declaration; reviewed catalog-only/nonblocking, with no empty-body claim. |
| `0x03AF` | `Game/GameClient/ComSatClient_CVar.cpp` sender callbacks write the two boolean-derived octets. | `Handlers/VoiceChatHandler.cpp::HandleVoiceSessionEnableOpcode` skips two u8s without validating values. | `chat/cmsg_voice_session_enable.wowm` describes two booleans; Rust/source boolean typing does not narrow the codec's preserved raw-octet domain. |
| `0x03CC`–`0x03CF` | `Ui/ChatFrame_Scripts.cpp` silence/unsilence wrappers send channel/player arguments through `ChannelPlayerCommand`. | `Opcodes.cpp` maps all four to `Handle_NULL`; no body reader is available. | No matching Wrath wowm/Rust body declarations. Native client senders establish two CStrings. |
| `0x03D2` | `Ui/ChatFrame_Scripts.cpp::Script_GetNumChannelMembers` sends `0x03D2` through `ChannelDisplayCommand`. | `HandleChannelDisplayListQuery` delegates to the CString-reading `HandleChannelList`. | `chat/cmsg_channel_display_list.wowm` and Wrath Rust codec declare one CString. |
| `0x03D3` | `Game/GameClient/ComSatClient.cpp::ComSatClient_SetCurrentSessionI` writes raw u32 then CString. | `Handlers/VoiceChatHandler.cpp::HandleSetActiveVoiceChannel` skips u32 then CString. | `chat/cmsg_set_active_voice_channel.wowm` and Wrath Rust codec corroborate widths/order. |
| `0x03D4` | The member-count UI path sends `0x03D2`, not `0x03D4`. | `HandleGetChannelMemberCount` reads CString and writes the response, but does not prove this native client sends the request. | `chat/cmsg_get_channel_member_count.wowm` has a CString candidate; reviewed catalog-only/nonblocking because native sends the distinct `0x03D2` opcode. |
| `0x03D5` | `Ui/ChatFrame.cpp::CGChat::OnChannelMemberCount` reconstructs the response reader. | `HandleGetChannelMemberCount` writes CString, flags u8, count u32. | `chat/smsg_channel_member_count.wowm` and Wrath Rust codec corroborate field order; native reader controls. |
| `0x03D6`, `0x03D7` | `Ui/ChatFrame_Scripts.cpp::Script_ChannelVoiceOn/Off` call `ChannelCommand` with a channel name. | Voice-on handler ignores the body; voice-off is `Handle_NULL`. | Wrath `chat/cmsg_channel_voice_on.wowm` / Rust codec declare voice-on empty. Native sender establishes CString for both opcodes. |
| `0x03DB`, `0x03DC` | `WowSvcs/WowSvcsClient/FriendList.cpp::AddVoiceIgnore/DelVoiceIgnore` sends CString for add and full GUID for delete. | Both opcode entries map to `Handle_NULL`; no reader is available. | No matching Wrath body declarations. Native sender paths control; catalog names are retained despite native `CMSG_VOICE_*_IGNORE` spellings. |
| `0x03EF` | `Ui/ChatFrame_Scripts.cpp::Script_SetChannelWatch` sends through `ChannelCommand`. | `HandleSetChannelWatch` reads CString. | `chat/cmsg_set_channel_watch.wowm` and Wrath Rust codec corroborate CString. |
| `0x03F3` | `Ui/ChatFrame_Scripts.cpp::Script_ClearChannelWatch` sends opcode without body bytes. | `HandleClearChannelWatch` reads CString. | `chat/cmsg_clear_channel_watch.wowm` and Wrath Rust codec declare CString; native empty sender overrides both lower-priority candidates. |
| `0x0410` | `Ui/ChatFrame_Scripts.cpp::Script_DeclineInvite` sends the channel-name argument through `ChannelCommand`. | `ChatHandler.cpp::HandleChannelDeclineInvite` reads a CString. | No matching Wrath body declaration; native sender and AC reader agree on the CString shape. |

- `wow_messages` channel request declarations/codecs and AzerothCore
  `ChannelHandler.cpp` readers corroborate ordinary CString and two-CString
  channel administration layouts. `Channel.cpp::List` corroborates roster
  records. AzerothCore's channel/player validation, permission checks, and
  string-length policy are application/server behavior, not codec rules.
- Native `SMSG_CHANNEL_LIST` begins with `display:u8`; AzerothCore writes that
  byte as `1`. wowm `smsg_channel_list.wowm` omits it. Native dispatch at
  `0x00505DC0..0x00505DF5` reads that octet and sends zero to `OnChannelList`'s
  regular branch, every nonzero selector to `OnDisplayChannelList`. The regular
  handler reads count through `CDataStore::Get(uint32_t*)` at `0x00505E48`, then
  signed `jle` at `0x00505E5D` skips its loop for nonpositive values and signed
  `jl` at `0x00505F28` controls its record loop. The display handler reads count
  through the same helper at `0x005039F8`, then signed `jle` at `0x00503A8F`
  skips its loop for nonpositive values and signed `jl` at `0x00503C0A` controls
  its record loop. High-bit counts therefore skip records in both modes.
  Pinned wowdecomp `WoW/Source/Ui/ChatFrame.cpp::CGChat::OnChannelList` casts
  the regular count to `int32_t`, but `OnDisplayChannelList` reconstructs an
  unsigned `uint32_t` loop; original display-handler instructions supersede
  that reconstruction. AzerothCore
  `src/server/game/Chat/Channels/Channel.cpp::Channel::List` writes records
  while incrementing a count from zero, then patches that count; this path does
  not produce high-bit counts. wow_messages
  `wow_message_parser/wowm/world/chat/smsg_channel_list.wowm` declares u32
  `amount_of_members` but omits the display byte. Its generated
  `wow_world_messages/src/world/shared/smsg_channel_list_vanilla_tbc_wrath.rs`
  `read_inner` allocates for `amount_of_members` and iterates the u32 range;
  `write_into_vec` and `size` derive the count from `members.len()`. These
  lower-priority source shapes do not represent native signed-loop handling.
  The codec retains raw u32 count and applies signed loop semantics in both
  branches. Other fields match their traced source readers/writers.
- Native `CMSG_CHANNEL_VOICE_ON` and `_OFF` client script paths write a channel
  CString. wowm's Wrath `CMSG_CHANNEL_VOICE_ON` declaration is empty and
  AzerothCore's voice-on handler reads no body; neither overrules the concrete
  native sender. `CMSG_CLEAR_CHANNEL_WATCH` is the opposite discrepancy:
  native sender emits no body, while wowm declares CString and AzerothCore reads
  one. The crate encodes/decodes the native empty body.
- `CMSG_VOICE_SESSION_ENABLE` is described as two booleans by wowm and AC. Native
  writers emit two boolean-derived octets and AC skips two u8s without checking
  values; the Rust wire type retains raw octets.
- `CMSG_DEL_VOICE_IGNORE` is a full GUID in the native writer, not a name;
  `CMSG_ADD_VOICE_IGNORE` is a CString. The native CMSG source names have
  `VOICE_` between the direction prefix and verb; catalog names remain unchanged.
- `CMSG_GET_CHANNEL_MEMBER_COUNT` has a CString declaration and an AC reader,
  but native `Script_GetNumChannelMembers` `0x00505190` sends `CMSG_CHANNEL_DISPLAY_LIST`
  (`0x03D2`) through `ChannelDisplayCommand` `0x004FE530`, not `0x03D4`.
  No native `0x03D4` sender or receiver establishes the source candidate.
- `CMSG_CHANNEL_MODERATE` has wowm and AC CString body candidates, but no native
  sender or message-specific receiver establishes native direction/body use.
- Native handlers establish the COMSAT reconnect/disconnect/connect-fail and
  voice-session-full bodies as empty: `OnComsatReconnectAttempt` `0x004FB620`,
  `OnComsatDisconnect` `0x004FB640`, `OnComsatConnectFail` `0x004FB660`, and
  `OnVoicesessionFull` `0x004FB680` each perform their named UI action and
  return without reading body fields. wowdecomp reconstructs the same actions;
  no matching AzerothCore sender or wowm body is available. This establishes no
  fields, not EOF behavior.
- Voice native handlers are absent from pinned wowm and AzerothCore operational
  source except the two-byte voice-enable request. This absence does not
  authorize guessed layouts; native handlers establish the admitted layouts.

## Reviewed catalog-only / nonblocking dispositions

These five rows remain catalog metadata without codecs. Each disposition is
bounded to unmodified build 12340; it does not claim no traffic on other builds,
custom servers, or untraced runtime paths, and does not infer an empty body.

| Opcode | Reference positive lead | Native review and disambiguation |
| --- | --- | --- |
| `0x00A8` `CMSG_CHANNEL_MODERATE` C→S | wowm declares channel CString; AzerothCore `HandleChannelModerateOpcode` reads one CString and toggles channel moderation. | No direct native sender, handler registration, or protocol-context body use. The exhaustive opcode-immediate index has 110 exact hits: 79 arithmetic, 19 pushes, 9 comparisons, 3 moves. Channel-related arithmetic hits use the `0xA8`-byte chat-channel record stride; `ObjectUpdateHandler` `0x004D73A0` compares a byte offset after 12-byte increments against table size `0xA8`; remaining hits are unrelated stack sizes, object strides, resource/constants, or UI/data values. Native `ClientServices::Send` candidates do not associate a packet send with `0x00A8`. No native body is established, so no codec. |
| `0x03A0` `SMSG_VOICE_SESSION_ADJUST_PRIORITY` S→C | catalog metadata only; no pinned wowm body or AC sender. | No active handler registration or body reader. Its two exact literal hits (`0x008F4019`, `0x008F4020`) clamp a non-protocol value to `0x3A0` in unrelated code. No body contract. |
| `0x03A1` `CMSG_VOICE_SET_TALKER_MUTED_REQUEST` C→S | catalog metadata only; no pinned wowm body or AC reader. | Zero exact opcode-literal hits; no native sender, registration, or body writer. The separate server-to-client `0x03A2` active handler does not establish this request. |
| `0x03B0` `SMSG_VOICE_SESSION_ENABLE` S→C | catalog metadata only; no pinned wowm body or AC sender. | No active native handler registration or reader. Five exact hits are three stack-size arithmetic operands and two unrelated immediate constants; no transport call or body read. The reverse-direction `0x03AF` writer does not establish a reply layout. |
| `0x03D4` `CMSG_GET_CHANNEL_MEMBER_COUNT` C→S | wowm declares one CString; AzerothCore registers a CString reader and response writer. | Native member-count UI path sends `0x03D2`, not this opcode. No native `0x03D4` sender/receiver; its sole exact immediate hit (`0x0072F5D3`) is a stack-frame size. No native body contract. |

## Exact opcode-literal review

The identity-checked full `.text` immediate-reference index contains 1,528 exact
hits across all 45 owned opcode values. Counts below include incidental numeric
constants; a matching integer is a search lead, not packet evidence. For
admitted rows, only references whose instruction/control-flow context reaches
the packet-specific sender, active reader, or handler registration traced above
are treated as protocol use. Other immediate hits are classified as unrelated
numeric operands: size/stride arithmetic, API arguments, clamps, enum/UI values,
or unrelated selector comparisons. The exhaustive index preserves each hit's
address, function annotation, instruction class, and operand for audit; Binana
names alone do not establish semantics.

| Opcode | Exact hits | Opcode | Exact hits | Opcode | Exact hits |
| --- | ---: | --- | ---: | --- | ---: |
| `0x0099` | 24 | `0x009A` | 18 | `0x009B` | 23 |
| `0x009C` | 56 | `0x009D` | 23 | `0x009E` | 13 |
| `0x009F` | 26 | `0x00A0` | 954 | `0x00A1` | 21 |
| `0x00A2` | 14 | `0x00A3` | 21 | `0x00A4` | 82 |
| `0x00A5` | 11 | `0x00A6` | 9 | `0x00A7` | 5 |
| `0x00A8` | 110 | `0x039E` | 3 | `0x039F` | 4 |
| `0x03A0` | 2 | `0x03A1` | 0 | `0x03A2` | 4 |
| `0x03AF` | 4 | `0x03B0` | 5 | `0x03B1` | 2 |
| `0x03CC` | 2 | `0x03CD` | 2 | `0x03CE` | 1 |
| `0x03CF` | 1 | `0x03D2` | 4 | `0x03D3` | 1 |
| `0x03D4` | 1 | `0x03D5` | 2 | `0x03D6` | 2 |
| `0x03D7` | 4 | `0x03DA` | 2 | `0x03DB` | 2 |
| `0x03DC` | 6 | `0x03E0` | 3 | `0x03E1` | 3 |
| `0x03E2` | 2 | `0x03E3` | 5 | `0x03EF` | 6 |
| `0x03F3` | 3 | `0x03FC` | 6 | `0x0410` | 36 |

`0x00A0` is the high-count outlier: 954 hits comprise 855 push immediates,
80 arithmetic immediates, 15 comparisons, and four moves. The only traced
packet-context use is `Script_ChannelUnmoderator` at `0x004FE97B`; the other
hits are unrelated numeric operands in the indexed functions/instructions, not
opcode arguments to that sender. `0x00A8`'s 110 hits are itemized by instruction
class and context in its catalog-only disposition. The other four catalog-only
rows have respectively 2, 0, 5, and 1 hits, each disambiguated individually in
the disposition table. These catalog-only rows account for 118 exact references.

All 118 catalog-only-row references are retained in
`.upstream/native-12340/spec-045/catalog-literal-crossrefs.tsv`; the full
45-opcode index is `.upstream/native-12340/opcode-literal-crossrefs.tsv`.
Focused and all-literal report outputs for all 45 rows and 49 selected
instruction windows are indexed in
`.upstream/native-12340/spec-045/manifest.json`. Reproduce from repository root
with `python3 .upstream/native-12340/cache-spec-045-evidence.py`; verify output
checksums with `(cd .upstream/native-12340 && sha256sum -c spec-045/SHA256SUMS)`.
Static index silence or an unassociated literal does not prove universal
nonexistence.

## Tests and remaining assurance limits

`tests/spec_045.rs` has 21 public tests. It checks independent exact bytes for
40 admitted directions, client `OPCODE: u32` and server `OPCODE: u16` widths,
every native notification selector, strict truncation prefixes for fixed scalar,
GUID, and GUID-plus-octet bodies, trailing-byte errors, public independent flat-
record fields, explicit opcode/name mappings and uniqueness, native string
capacities, count feasibility, regular and display-list
high-bit counts, voice roster zero/one-remote/maximum/maximum-plus-one, raw values, catalog
dispositions, and arbitrary bytes for all admitted decoders; every successful
arbitrary decode must re-encode byte-for-byte and decode again. Independent fixture
IDs `S045-039E-SC-MAX-READ`, `-WRITE`, `-LENGTH`, `-PREFIX`, and `-TRAIL` cover
all 40 remote records and verify maximum-count decode, write, length, every
strict prefix, and suffix rejection. The roster `Debug` regression verifies
session-key redaction while the explicit accessor remains available. Focused suite
passes. Full local checks pass: `cargo +nightly fmt --all --check`,
`cargo clippy --all-targets --all-features -- -D warnings`,
`cargo test --all-features`,
`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`, and `make check`.
`cargo test --no-default-features` also passes; Cargo.toml defines no feature
sets, so no feature-matrix combinations remain. The fixture dossier maps all 59
synthetic hex files exactly once with stable IDs, lengths, branches, expected
fields, source locators, and derivations. No fuzz target or fuzz smoke infrastructure exists;
arbitrary-input properties are not fuzz assurance. No packet capture, live
client, hosted CI, native EOF, or global runtime opcode-count claim is made.
