# SPEC-043 native/source review

Status: full SPEC-043 message-body implementation ready for review. The active
spec owns 24 catalog slots, with an admitted codec for each catalogued
direction. Both stand-state layouts have direct native sender/receiver traces;
no SPEC-071 evidence exception applies.

## Frozen source revisions and artifacts

- Native client: WoW 3.3.5a build 12340, PE SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
  executable `.text` disassembly SHA-256
  `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
  Disassembly uses cached LLVM `llvm-objdump` 18.1.3 output.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.

Focused and exhaustive immediate-reference reports for all 24 opcode values
are retained in ignored `.upstream/native-12340/spec-043/`. These are search leads, not proof. The dedicated SPEC-043 directory contains
reports only, not handler excerpts. The actual traces below were checked
against `.upstream/native-12340/client-12340.text.disassembly.txt`; generic
registered-handler excerpts, where available, live in the cache-wide
`message-handler-excerpts/` and were not treated as wire proof. No new client disassembly or initialized-data extraction was
needed. Recreate reports from the cached image/disassembly with:

```sh
for opcode in CMSG_WHO SMSG_WHO CMSG_WHOIS SMSG_WHOIS CMSG_CONTACT_LIST SMSG_CONTACT_LIST SMSG_FRIEND_STATUS CMSG_ADD_FRIEND CMSG_DEL_FRIEND CMSG_SET_CONTACT_NOTES CMSG_ADD_IGNORE CMSG_DEL_IGNORE CMSG_STANDSTATECHANGE CMSG_PLAYED_TIME SMSG_PLAYED_TIME SMSG_RWHOIS SMSG_STANDSTATE_UPDATE SMSG_INVALIDATE_PLAYER SMSG_TITLE_EARNED CMSG_SET_TITLE SMSG_CROSSED_INEBRIATION_THRESHOLD SMSG_FEATURE_SYSTEM_STATUS CMSG_SET_PLAYER_DECLINED_NAMES SMSG_SET_PLAYER_DECLINED_NAMES_RESULT; do
  name=$(printf '%s' "$opcode" | tr '[:upper:]' '[:lower:]')
  python3 .upstream/native-12340/extract-message-evidence.py "$opcode" > ".upstream/native-12340/spec-043/${name}-focused.txt"
  python3 .upstream/native-12340/extract-message-evidence.py "$opcode" --all-literals > ".upstream/native-12340/spec-043/${name}-all-literals.txt"
done
```

Native trace proves client send or receive direction and parser/writer reads at
listed paths. It does not prove captures, server production, framed packet
boundaries, EOF/trailing-byte policy, or all application call paths. wowdecomp
is a high-trust locator/reconstruction; original instructions control when a
trace is available. AzerothCore is a matching server implementation, not native
client behavior or a source of application eligibility limits. wow_messages
is a candidate declaration/codec source, not independent wire proof. No
message-specific exact-wire fixture tests were found in the pinned social Rust
modules; local fixtures below are independent synthetic literals, not captures.

## Per-row trace and contract

| Opcode / direction | Native build-12340 trace and direct finding | Pinned lower-source comparison and selected body contract |
| --- | --- | --- |
| `0x0062 CMSG_WHO`, C→S | `FriendList::SendWho`, `0x006B5630..0x006B5C94`; native writes opcode `0x62` at `0x006B5AE2`, then two u32 levels, two C strings, two u32 masks, u32-counted u32 zones, and u32-counted C-string terms. Native sender has ten zone slots and four search-word slots. | wowm `cmsg_who.wowm`; AzerothCore `WorldSession::HandleWhoOpcode` reads same order and rejects zone counts >10 and search counts >4. Keep raw u32 levels/masks/IDs; enforce only those established count limits. `Level32` declaration does not narrow native u32 fields. |
| `0x0063 SMSG_WHO`, S→C | Registered `OnWhoList` at `0x006B89D4`, handler `0x006B8720`; receiver reads displayed count, total count, then each row's two C strings, three u32s, one u8, and one u32. `GetString` calls use 0x30-byte name and 0x60-byte guild buffers. | wowm `smsg_who.wowm` and `WhoPlayer`; AzerothCore `MiscHandler.cpp::HandleWhoOpcode` writes displayed count then total count and rows. Generated `WhoPlayer` writes level and area as u32 but class/race as u8; native and AzerothCore use u32 level/class/race/zone and u8 gender. Preserve those native widths. Count is displayed rows, not total matches. Enforce native C-string capacities (47/95 content bytes) including required NUL. |
| `0x0064 CMSG_WHOIS`, C→S | `CCommand_Whois`, `0x006B3FE0`; opcode `0x64` at `0x006B3FE9`, followed by one `PutString`. | wowm `cmsg_whois.wowm`; AzerothCore `MiscHandler.cpp::HandleWhoisOpcode` reads one name string. Body is one raw-byte CString. |
| `0x0065 SMSG_WHOIS`, S→C | Registered `WhoisResponseHandler` at `0x006B89E1`, receiver `0x006B3280`; one `GetString` into a 0x100-byte buffer. | wowm `smsg_whois.wowm` comments maximum CString length 256; generated reader limits body to 1..=256 bytes. AzerothCore response writer emits one text CString. Native capacity includes NUL, so enforce 255 content bytes; preserve raw bytes without UTF-8 validation. |
| `0x0066 CMSG_CONTACT_LIST`, C→S | Native `Script_ShowFriends`, `0x006B44F0`; sends opcode `0x66` and one u32 flags value. | wowm `cmsg_contact_list.wowm`; AzerothCore `Socialhandler.cpp::HandleContactListOpcode` reads u32 flags. Preserve unknown bits. |
| `0x0067 SMSG_CONTACT_LIST`, S→C | Registered `ContactListHandler` at `0x006B89FE`, handler `0x006B8700` calls `FriendList::ReadPacket` at `0x006B7DD0`. Reader consumes list flags/count, then full GUID, relation flags, note CString per entry. Relation bit 0 selects status u8; every nonzero status selects three u32 area/level/class values. After counted entries, any remaining data selects a 16-byte encrypted-module key. | wowm `smsg_contact_list.wowm` plus `social_common_3_3_5.wowm`, and generated `smsg_contact_list.rs`/`relation.rs`, select detail fields only for online status 1; native selects them for every nonzero status. Use native zero/nonzero behavior. Optional 16-byte key is native-only and absent from wowm/AzerothCore writer. Unknown list/relation bits and status values remain raw. Complete decoder accepts exactly no key or one full key; partial/extra remainder errors. |
| `0x0068 SMSG_FRIEND_STATUS`, S→C | Registered `FriendListStatusHandler` at `0x006B8A0B`, wrapper `0x006B86B0`; `FriendList::HandleStatus` at `0x006B73A0` reads status/GUID and branches for statuses 2, 6, 7, 26, and 27. Branch tails are respectively flags+three u32s; note+flags+three u32s; note; flags byte; area u32. Other statuses have no selected tail. | wowm `smsg_friend_status.wowm` and generated `smsg_friend_status.rs` describe a fixed status/GUID pair and omit later native branches. AzerothCore `SocialMgr::SendFriendStatus`/`Socialhandler.cpp` corroborate its emitted conditional branches but do not enumerate every native-only status. Preserve raw statuses and exactly the native branches; reject trailing bytes in complete-body decoding. |
| `0x0069 CMSG_ADD_FRIEND`, C→S | `FriendList::AddFriend`, `0x006B5400`; native writes opcode `0x69`, name CString, note CString. | wowm `cmsg_add_friend.wowm` and `Socialhandler.cpp::HandleAddFriendOpcode` agree on order. Native temporary source buffers may truncate UI input; that is not imposed as a wire maximum. |
| `0x006A CMSG_DEL_FRIEND`, C→S | `FriendList::RemoveFriend`, `0x006B54C0`; opcode `0x6A` plus full u64 GUID. | wowm `cmsg_del_friend.wowm`; `Socialhandler.cpp::HandleDelFriendOpcode` reads a full object GUID. |
| `0x006B CMSG_SET_CONTACT_NOTES`, C→S | `FriendList::SetNotes`, `0x006B5540`; opcode `0x6B`, full u64 GUID, note CString. | wowm `cmsg_set_contact_notes.wowm`; `Socialhandler.cpp::HandleSetContactNotesOpcode` agrees. |
| `0x006C CMSG_ADD_IGNORE`, C→S | `FriendList::AddOrDelIgnore`, `0x006B5DE0`, and `FriendList::AddIgnore`, `0x006B5F70`; add branch writes opcode `0x6C` and name CString. | wowm `cmsg_add_ignore.wowm`; `Socialhandler.cpp::HandleAddIgnoreOpcode` reads a name CString. |
| `0x006D CMSG_DEL_IGNORE`, C→S | `FriendList::AddOrDelIgnore`, `0x006B5DE0`, and `FriendList::DelIgnore`, `0x006B60B0`; delete branch writes opcode `0x6D` and full u64 GUID. | wowm `cmsg_del_ignore.wowm`; `Socialhandler.cpp::HandleDelIgnoreOpcode` reads full GUID. The native name-based UI selection is application behavior, not wire format. |
| `0x0101 CMSG_STANDSTATECHANGE`, C→S | Native `CGPlayer_C::ChangeStandState`, `0x006DCB40..0x006DCCB7`, writes one u32 after opcode. | Native sender establishes the u32 body; AzerothCore `MiscHandler.cpp::HandleStandStateChangeOpcode` reads it. Keep raw u32 and do not adopt gameplay-state rejection. No SPEC-071 exception is involved. |
| `0x01CC CMSG_PLAYED_TIME`, C→S | `Script_RequestTimePlayed`, `0x00515880`, sends trigger byte 1; native `CGPlayer_C` constructor at `0x006E6B40` sends trigger byte 0 for the active player. | wowm/generated codec calls this a bool; AzerothCore request reader handles a byte and tests nonzero. Preserve raw u8 rather than normalize. |
| `0x01CD SMSG_PLAYED_TIME`, S→C | Registered `PlayedTimeHandler` at `0x00405735`, body handler `0x00401390`; reads total u32, level u32, and trigger u8. | wowm/generated codec labels trigger bool; AzerothCore `Character::PlayedTime` packet writer emits two u32 times and one byte. Preserve raw trigger octet. |
| `0x01FE SMSG_RWHOIS`, S→C | Registered `ReverseWhoisResponseHandler` at `0x006B89F1`, body handler `0x006B32C0`. Reads u32 account count: `0xFFFF_FFFF` failure, 0 not-found, positive count selects repeated account CString, character-count u32, current-index u32, and that many character C strings. | No matching wowm/Rust codec or AzerothCore writer at pinned revisions. This is a native-established message, not catalog-only. Layout is reconstructed directly from the original receiver; no account/character eligibility or application caps added. |
| `0x029D SMSG_STANDSTATE_UPDATE`, S→C | Registered `StandStateMessageHandler` at `0x007428F3`, handler `0x0073F540` delegates to the update parser at `0x0073F460`, which reads one u8. | Native receiver establishes the u8 body; wowm/shared codec and AzerothCore `Unit.cpp` writer agree. Preserve unknown raw state. No SPEC-071 exception is involved. |
| `0x031C SMSG_INVALIDATE_PLAYER`, S→C | Registered `InvalidatePlayer` at `0x00635C14`, handler `0x00635400` reads full u64 GUID. | wowm `smsg_invalidate_player.wowm` agrees. Native's later GUID-kind checks are application/cache behavior; codec preserves raw GUID bits. |
| `0x0373 SMSG_TITLE_EARNED`, S→C | Registered `CGChat::OnTitleEarned` at `0x0050F2F8`, receiver `0x0050C520`; reads two u32s. | wowm `smsg_title_earned.wowm` names a title and enum status; AzerothCore `Player::SendTitleEarned` writes title/status as u32. Keep both raw, including unknown status values. |
| `0x0374 CMSG_SET_TITLE`, C→S | `Script_SetCurrentTitle`, `0x00522E30..0x00522F6C`; writes opcode `0x374` and raw u32 title. | wowm `cmsg_set_title.wowm`; AzerothCore `MiscHandler.cpp::HandleSetTitleOpcode` reads u32. Client-side rate limiting is not a codec rule. |
| `0x03C1 SMSG_CROSSED_INEBRIATION_THRESHOLD`, S→C | Registered `OnCrossedInebriationThreshold` at `0x006E8D70`, receiver `0x006D01B0`; reads GUID u64, threshold/state u32, item u32. | wowm/generated codec and AzerothCore `MiscPackets` writer agree on widths/order. Preserve raw values. |
| `0x03C9 SMSG_FEATURE_SYSTEM_STATUS`, S→C | Native common event registration at `0x006E8D92` routes opcode `0x3C9` through `OnPlayerEvent` (`0x006E2E90`); branch reads two u8 values. | wowm/generated codec labels fields enum/bool; AzerothCore `CharacterHandler.cpp` writes two bytes. Keep raw bytes and unknown values. |
| `0x0419 CMSG_SET_PLAYER_DECLINED_NAMES`, C→S | `CGlueMgr::DeclineCharacter`, `0x004D9A40`; opcode `0x419` at `0x004D9B06`, then full u64 GUID, base-name CString, and five declined-name C strings. | wowm/generated codec and AzerothCore `CharacterHandler.cpp` reader agree. UI validation of the five names is not wire validation. |
| `0x041A SMSG_SET_PLAYER_DECLINED_NAMES_RESULT`, S→C | Registered `CGlueMgr::OnCharDeclineResult` at `0x004DA919`, handler `0x004DA190` reads result u32; success reads full u64 GUID, while error returns handled without reading GUID or checking body length. | wowm/generated codec declares/writes result+GUID; AzerothCore `SendSetPlayerDeclinedNamesResult` constructs 4+8 bytes and writes both fields unconditionally for success and error. Canonical server body is 12 bytes. Native error callback leaves GUID bytes unread; it does not establish a 4-byte body length or native length rejection. |

## `SMSG_SET_PLAYER_DECLINED_NAMES_RESULT` error-body adjudication

The native `CGlueMgr::OnCharDeclineResult` handler at `0x004DA190` reads one
u32 result. The success branch (`result == 0`) then reads the full u64 GUID; the
error branch returns handled immediately. It does not inspect remaining bytes,
so this callback proves conditional consumption only. It does not prove that an
error packet is four bytes, nor does it reject an error packet with unread tail
bytes.

Pinned AzerothCore `Handlers/CharacterHandler.cpp::SendSetPlayerDeclinedNamesResult`
(lines 2683–2687) allocates `4 + 8`, writes result, then GUID for every result;
`Server/WorldSession.h:279–282` defines success as 0 and error as 1; error
callers at `CharacterHandler.cpp:1471,1478,1484,1495,1504,1511` and success
caller at `1534` all pass GUID. Pinned
`wow_message_parser/wowm/world/social/smsg_set_player_declined_names_result.wowm`
and `wow_world_messages/src/world/wrath/smsg_set_player_declined_names_result.rs`
also declare/write the same fixed result+GUID body. The canonical server-output
contract is therefore 12 bytes for both result branches, while native's error
branch leaves the GUID unread. Exact native error-body length and EOF policy remain
unproven; no claim that native requires or rejects a four-byte body is made. The
codec also accepts a result-only error body as the exact native-consumed prefix,
without claiming native EOF policy. Independent fixtures cover the 4-byte minimal
error body and 12-byte canonical error/success bodies; partial GUID prefixes fail.

## Native bounded C-string behavior

Native `GetString` at `0x0047B480` receives destination capacity including NUL.
`OnWhoList` (`0x006B8720`) passes `0x30` bytes for name and `0x60` for guild;
`WhoisResponseHandler` (`0x006B3280`) passes `0x100` bytes. Thus successfully
copied content maxima are 47, 95, and 255 bytes. At capacity with no NUL, the
helper's instructions `0x47B526..0x47B554` move the datastore cursor to one past
its end and clear the first destination byte; it neither safely truncates nor
returns a typed error. Codec decoders use bounded C-string reads, and encoders
reject values outside those native capacities, so accepted output remains
readable by build 12340. Tests cover each maximum and its one-byte-over case;
they exercise codec behavior, not native execution.

This is a native receiver buffer constraint, not a gameplay name policy. The
WHOIS `wowm` comment and generated reader independently cap body size at 256
bytes; its native 0x100-byte buffer yields the same 255 content bytes plus NUL.
The WHO row string declarations do not state their limits, so their capacities
come from reviewed native call sites.

## Exact lower-source locators and test review

Pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`. The `wowm` paths below are
relative to `wow_message_parser/wowm/world/social/`; generated codec paths are
relative to `wow_world_messages/src/world/`. AzerothCore paths are relative to
`src/server/game/`.

| Opcode | wow_messages declaration and codec examined | AzerothCore operational path examined |
| --- | --- | --- |
| `0x0062` | `cmsg_who.wowm`; `shared/cmsg_who_vanilla_tbc_wrath.rs` reader/writer/size and shared count/string helpers. | `Handlers/MiscHandler.cpp::HandleWhoOpcode` reader; count checks and strings. |
| `0x0063` | `smsg_who.wowm`; `wrath/smsg_who.rs` reader/writer/size; `wrath/who_player.rs` nested record reader/writer/size. | `Handlers/MiscHandler.cpp::HandleWhoOpcode` writer and count patching. |
| `0x0064` | `cmsg_whois.wowm`; `shared/cmsg_whois_vanilla_tbc_wrath.rs`. | `Handlers/MiscHandler.cpp::HandleWhoisOpcode` request reader. |
| `0x0065` | `smsg_whois.wowm`; `shared/smsg_whois_vanilla_tbc_wrath.rs`, generated body-size check (1..=256). | Pinned WHOIS response writer; native `WhoisResponseHandler` destination is 0x100 bytes. |
| `0x0066` | `cmsg_contact_list.wowm`; `shared/cmsg_contact_list_tbc_wrath.rs`. | `Handlers/Socialhandler.cpp::HandleContactListOpcode`. |
| `0x0067` | `smsg_contact_list.wowm`, `social_common_3_3_5.wowm`; `wrath/smsg_contact_list.rs`, `wrath/relation.rs` nested reader/writer/size and friend-status selector. | `Entities/Player/SocialMgr.cpp::PlayerSocial::SendSocialList`; verified flag/count/record order and online tail. |
| `0x0068` | `smsg_friend_status.wowm`; `wrath/smsg_friend_status.rs` fixed 9-byte codec. | `Entities/Player/SocialMgr.cpp::SocialMgr::SendFriendStatus` and `Handlers/Socialhandler.cpp` call paths; emitted branch shapes compared. |
| `0x0069` | `cmsg_add_friend.wowm`; `shared/cmsg_add_friend_tbc_wrath.rs`. | `Handlers/Socialhandler.cpp::HandleAddFriendOpcode`. |
| `0x006A` | `cmsg_del_friend.wowm`; `shared/cmsg_del_friend_vanilla_tbc_wrath.rs`. | `Handlers/Socialhandler.cpp::HandleDelFriendOpcode`. |
| `0x006B` | `cmsg_set_contact_notes.wowm`; `shared/cmsg_set_contact_notes_tbc_wrath.rs`. | `Handlers/Socialhandler.cpp::HandleSetContactNotesOpcode`. |
| `0x006C` | `cmsg_add_ignore.wowm`; `shared/cmsg_add_ignore_vanilla_tbc_wrath.rs`. | `Handlers/Socialhandler.cpp::HandleAddIgnoreOpcode`. |
| `0x006D` | `cmsg_del_ignore.wowm`; `shared/cmsg_del_ignore_vanilla_tbc_wrath.rs`. | `Handlers/Socialhandler.cpp::HandleDelIgnoreOpcode`. |
| `0x0101` | `cmsg_standstatechange.wowm`; `shared/cmsg_standstatechange_vanilla_tbc_wrath.rs`. | `Handlers/MiscHandler.cpp::HandleStandStateChangeOpcode`; gameplay rejection not adopted as codec validation. |
| `0x01CC` | `cmsg_played_time.wowm`; `wrath/cmsg_played_time.rs` and its raw boolean-like byte reader/writer. | `Handlers/MiscHandler.cpp::HandlePlayedTime` and `Server/Packets/CharacterPackets.h::PlayedTimeClient`. |
| `0x01CD` | `smsg_played_time.wowm`; `wrath/smsg_played_time.rs`. | `Server/Packets/CharacterPackets.h::PlayedTime` writer. |
| `0x01FE` | No matching `wowm` declaration or generated codec. | Catalog metadata only; no matching operational writer/body path found at this pin. Native and wowdecomp receivers establish admitted client parsing. |
| `0x029D` | `smsg_standstate_update.wowm`; `shared/smsg_standstate_update_vanilla_tbc_wrath.rs`. | `Entities/Unit/Unit.cpp` stand-state update writer. |
| `0x031C` | `smsg_invalidate_player.wowm`; `shared/smsg_invalidate_player_vanilla_tbc_wrath.rs`. | Catalog registration only; no operational writer was found in the inspected server paths. |
| `0x0373` | `smsg_title_earned.wowm`; `shared/smsg_title_earned_tbc_wrath.rs`. | `Entities/Player/Player.cpp::Player::SendTitleEarned`. |
| `0x0374` | `cmsg_set_title.wowm`; `shared/cmsg_set_title_tbc_wrath.rs`. | `Handlers/MiscHandler.cpp::HandleSetTitleOpcode`. |
| `0x03C1` | `smsg_crossed_inebriation_threshold.wowm`; `wrath/smsg_crossed_inebriation_threshold.rs`. | `Server/Packets/MiscPackets.h::CrossedInebriationThreshold` writer. |
| `0x03C9` | `smsg_feature_system_status.wowm`; `wrath/smsg_feature_system_status.rs`. | `Handlers/CharacterHandler.cpp` feature-system packet writers (two operational callsites). |
| `0x0419` | `cmsg_set_player_declined_names.wowm`; `wrath/cmsg_set_player_declined_names.rs`. | `Handlers/CharacterHandler.cpp::HandleSetPlayerDeclinedNames`. |
| `0x041A` | `smsg_set_player_declined_names_result.wowm`; `wrath/smsg_set_player_declined_names_result.rs` fixed 12-byte body. | `Handlers/CharacterHandler.cpp::SendSetPlayerDeclinedNamesResult`, lines 2683–2687; writes u32 result and full GUID unconditionally. |

Reviewed the corresponding generated readers, writers and size methods, plus
nested `WhoPlayer`/`Relation` codecs and relevant C-string/GUID/count helpers.
For `0x041A`, the exact sender body was independently checked at the pinned
AzerothCore writer, and success/error fixtures cover both client branches. No
standalone executable protocol-body fixture tests were found in the pinned
wow_messages checkout; generated Rust contains testcase-rendering methods, not
independent fixtures. The sole nearby `wowm` test is the
`CMSG_STANDSTATECHANGE` literal in `cmsg_standstatechange.wowm`; it is tagged
`1.12`, not Wrath, and is not used as build-12340 fixture evidence. No matching
AzerothCore packet-body test was found in its checkout. These test-source misses do not
override native direction/layout evidence or establish absence.

## wowdecomp reconstruction cross-check

Pinned wowdecomp revision is `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
Its reconstructions below were compared as second-priority evidence; they do
not replace original-client traces. `WoW/Source/Net/Types.h` supplies the
corresponding build-12340 opcode constants. Enum presence alone was not treated
as body evidence.

| Opcode / direction | Exact reconstruction path and finding |
| --- | --- |
| `0x0062 CMSG_WHO` C→S | `WoW/Source/WowSvcs/WowSvcsClient/FriendList.cpp::FriendList::SendWho` (`0x006B5630`): two level words, two strings, two masks, counted zone IDs, then counted search strings; fixed sender storage supports 10 zones and 4 terms. |
| `0x0063 SMSG_WHO` S→C | `FriendList.cpp::Packet_SMSG_WHO` (`0x006B8720`): displayed and total counts, then row strings, u32 level/class/race, u8 gender, u32 zone. Its UI storage cap of 50 does not change wire count. |
| `0x0064 CMSG_WHOIS` C→S | `FriendList.cpp::CCommand_Whois` (`0x006B3FE0`): opcode plus one NUL string. |
| `0x0065 SMSG_WHOIS` S→C | `FriendList.cpp::Packet_SMSG_WHOIS` (`0x006B3280`): reads one NUL string into a 0x100-byte destination. |
| `0x0066 CMSG_CONTACT_LIST` C→S | `WoW/Source/WowSvcs/WowSvcsClient/FriendList_Scripts.cpp::Script_ShowFriends` (`0x006B44F0`): opcode plus u32 flags. |
| `0x0067 SMSG_CONTACT_LIST` S→C | `FriendList.cpp::Packet_SMSG_CONTACT_LIST` (`0x006B8700`) delegates to `FriendList::ReadPacket` (`0x006B7DD0`): flags/count, full GUID, relation flags, note, conditional status byte and three u32 fields for any nonzero status; remaining bytes select one 16-byte module key. |
| `0x0068 SMSG_FRIEND_STATUS` S→C | `FriendList.cpp::Packet_SMSG_FRIEND_STATUS` (`0x006B86B0`) reads status/u64 GUID and delegates to `FriendList::HandleStatus` (`0x006B73A0`); reconstructed switch corroborates statuses 2, 6, 7, 26, 27 and their tails. |
| `0x0069 CMSG_ADD_FRIEND` C→S | `FriendList.cpp::FriendList::AddFriend` (`0x006B5400`): name and note strings. UI buffers do not establish a general wire cap. |
| `0x006A CMSG_DEL_FRIEND` C→S | `FriendList.cpp::FriendList::RemoveFriend(WOWGUID)` (`0x006B54C0`): full GUID. |
| `0x006B CMSG_SET_CONTACT_NOTES` C→S | `FriendList.cpp::FriendList::SetNotes` (`0x006B5540`): full GUID then note string. |
| `0x006C CMSG_ADD_IGNORE` C→S | `FriendList.cpp::FriendList::AddOrDelIgnore` (`0x006B5DE0`) and `AddIgnore` (`0x006B5F70`): add branch emits a name string. |
| `0x006D CMSG_DEL_IGNORE` C→S | `FriendList.cpp::FriendList::AddOrDelIgnore` (`0x006B5DE0`) and `DelIgnore(WOWGUID)` (`0x006B60B0`): delete branch emits a full GUID. |
| `0x0101 CMSG_STANDSTATECHANGE` C→S | `WoW/Source/Object/ObjectClient/Player_C.cpp::CGPlayer_C::ChangeStandState` (`0x006DCB40`): opcode plus u32. Gameplay checks are not imported as codec restrictions; native sender and AzerothCore reader establish layout. |
| `0x01CC CMSG_PLAYED_TIME` C→S | `WoW/Source/Ui/GameUI_Scripts.cpp::Script_RequestTimePlayed` (`0x00515880`) emits trigger 1; `Object/ObjectClient/Player_C.cpp::CGPlayer_C` construction emits trigger 0. `Net/Types.h` names opcode `CMSG_REQUEST_PLAYED_TIME`. |
| `0x01CD SMSG_PLAYED_TIME` S→C | `WoW/Source/Client.cpp::Packet_SMSG_PLAYED_TIME` (`0x00401390`): reads two u32 values and one u8 trigger. |
| `0x01FE SMSG_RWHOIS` S→C | `FriendList.cpp::Packet_SMSG_RWHOIS` (`0x006B32C0`): failure `0xFFFF_FFFF`, not-found zero, otherwise account string, character count, current index, then character strings. This positive path corroborates native-only codec admission despite no matching wow_messages/AzerothCore codec. |
| `0x029D SMSG_STANDSTATE_UPDATE` S→C | `WoW/Source/Object/ObjectClient/Unit_C.cpp::Packet_SMSG_STANDSTATE_UPDATE` (`0x0073F540`): reads one u8. Native receiver and matching server writer establish layout. |
| `0x031C SMSG_INVALIDATE_PLAYER` S→C | `WoW/Source/DB/DBClient/DBCacheInstances.cpp::ReceiveInvalidatePlayer` (`0x00635400`): reads full u64 GUID then applies cache-kind behavior. |
| `0x0373 SMSG_TITLE_EARNED` S→C | `WoW/Source/Ui/ChatFrame.cpp::CGChat::OnTitleEarned` (`0x0050C520`): reads title and earned/status as two u32 values. |
| `0x0374 CMSG_SET_TITLE` C→S | `WoW/Source/Ui/GameUI_Scripts.cpp::Script_SetCurrentTitle` (`0x00522E30`): emits one u32 title selector after opcode; rate limiting is UI policy. |
| `0x03C1 SMSG_CROSSED_INEBRIATION_THRESHOLD` S→C | `WoW/Source/Object/ObjectClient/Player_C.cpp::OnCrossedInebriationThreshold` (`0x006D01B0`): reads full GUID and two u32 values. |
| `0x03C9 SMSG_FEATURE_SYSTEM_STATUS` S→C | `Player_C.cpp::OnPlayerEvent` (`0x006E2E90`), `SMSG_FEATURE_SYSTEM_STATUS` branch: reads two u8 values. Shared `Packet_Group_9` routing does not alter body shape. |
| `0x0419 CMSG_SET_PLAYER_DECLINED_NAMES` C→S | `WoW/Source/Glue/CGlueMgr.cpp::CGlueMgr::DeclineCharacter` (`0x004D9A40`): full GUID, base-name string, then five declined-name strings. Pre-send name/identity checks remain application behavior. |
| `0x041A SMSG_SET_PLAYER_DECLINED_NAMES_RESULT` S→C | `CGlueMgr.cpp::CGlueMgr::OnCharDeclineResult` (`0x004DA190`): reads result u32, reads GUID only on success, and returns early on error. This does not prove an exact error-body length; codec accepts the result-only consumed prefix and canonical result+GUID form without claiming EOF. |

## Function-index and send-call candidate adjudication

The cache-wide `opcode-function-name-candidates.tsv`,
`function-symbol-index.tsv`, `client-services-send-call-sites.tsv`, and each
focused report were reviewed as navigation aids. The 24 focused reports contain
61 function-name overlaps total, 12 direct `SetMessageHandler` registration
sites (all server-to-client rows), zero raw unnormalized handler-map rows, seven
protocol-context immediate candidates, and 30 `ClientServices::Send` candidate
calls. Candidate counts are not presence tests: several native senders do not
appear in a focused `Send` candidate list, so the actual sender bodies were
traced in full `.text`.

| Opcode | Function-name overlaps | Direct registrations | Protocol immediates | Send-call candidates |
| --- | ---: | ---: | ---: | ---: |
| `0x0062 CMSG_WHO` | 0 | 0 | 1 | 0 |
| `0x0063 SMSG_WHO` | 0 | 1 | 0 | 0 |
| `0x0064 CMSG_WHOIS` | 0 | 0 | 2 | 0 |
| `0x0065 SMSG_WHOIS` | 0 | 1 | 0 | 0 |
| `0x0066 CMSG_CONTACT_LIST` | 2 | 0 | 1 | 0 |
| `0x0067 SMSG_CONTACT_LIST` | 2 | 1 | 0 | 0 |
| `0x0068 SMSG_FRIEND_STATUS` | 2 | 1 | 2 | 0 |
| `0x0069 CMSG_ADD_FRIEND` | 11 | 0 | 0 | 7 |
| `0x006A CMSG_DEL_FRIEND` | 6 | 0 | 0 | 6 |
| `0x006B CMSG_SET_CONTACT_NOTES` | 0 | 0 | 0 | 0 |
| `0x006C CMSG_ADD_IGNORE` | 6 | 0 | 0 | 6 |
| `0x006D CMSG_DEL_IGNORE` | 7 | 0 | 0 | 6 |
| `0x0101 CMSG_STANDSTATECHANGE` | 2 | 0 | 0 | 1 |
| `0x01CC CMSG_PLAYED_TIME` | 4 | 0 | 0 | 1 |
| `0x01CD SMSG_PLAYED_TIME` | 4 | 1 | 0 | 1 |
| `0x01FE SMSG_RWHOIS` | 0 | 1 | 0 | 0 |
| `0x029D SMSG_STANDSTATE_UPDATE` | 2 | 1 | 0 | 0 |
| `0x031C SMSG_INVALIDATE_PLAYER` | 4 | 1 | 0 | 1 |
| `0x0373 SMSG_TITLE_EARNED` | 1 | 1 | 0 | 0 |
| `0x0374 CMSG_SET_TITLE` | 6 | 0 | 1 | 1 |
| `0x03C1 SMSG_CROSSED_INEBRIATION_THRESHOLD` | 2 | 1 | 0 | 0 |
| `0x03C9 SMSG_FEATURE_SYSTEM_STATUS` | 0 | 1 | 0 | 0 |
| `0x0419 CMSG_SET_PLAYER_DECLINED_NAMES` | 0 | 0 | 0 | 0 |
| `0x041A SMSG_SET_PLAYER_DECLINED_NAMES_RESULT` | 0 | 1 | 0 | 0 |

| Opcode group | Function/send leads and disposition |
| --- | --- |
| `0x0062 CMSG_WHO` | Function name index has no hit; protocol-context `0x62` at `ClientServices__SetCharacterInfo` (`0x006B102C`) is the REP MOVSL count, not an opcode. Direct `FriendList::SendWho` trace supplies send evidence. |
| `0x0063 SMSG_WHO`, `0x0065 SMSG_WHOIS`, `0x0067 SMSG_CONTACT_LIST`, `0x0068 SMSG_FRIEND_STATUS`, `0x01CD SMSG_PLAYED_TIME`, `0x01FE SMSG_RWHOIS`, `0x029D SMSG_STANDSTATE_UPDATE`, `0x031C SMSG_INVALIDATE_PLAYER`, `0x0373 SMSG_TITLE_EARNED`, `0x03C1 SMSG_CROSSED_INEBRIATION_THRESHOLD`, `0x03C9 SMSG_FEATURE_SYSTEM_STATUS`, `0x041A SMSG_SET_PLAYER_DECLINED_NAMES_RESULT` | Each focused report has one direct `SetMessageHandler` registration matching the native row table. For `0x01CD`, its sole send-call lead is the opposite-direction `Script_RequestTimePlayed`; it does not change the registered S→C receiver. For `0x031C`, `CGGuildInfo__InvalidatePlayer` (`0x005CAAF0`) is a false send lead: its CDataStore opcode is `0x0089`, not `0x031C`. |
| `0x0064 CMSG_WHOIS` | `WowConnection__Start` (`0x00469320`) pushes decimal 100 as a connection parameter; `ClientServices__LoadCDKey` (`0x006B0190`) passes 100 as an unrelated function argument. Neither is opcode dataflow. Actual `CCommand_Whois` is proven by its body and send path. |
| `0x0066 CMSG_CONTACT_LIST` | `ContactListHandler` and `FriendList::AddContacts` are name-only direction-conflict leads; `ContactListHandler` is the inbound `0x0067` receiver. `ClientServices__GetErrorToken` (`0x006B0F40`) compares against decimal 102 as an error-token index. None establishes `0x0066` body direction; `Script_ShowFriends` body trace does. |
| `0x0068 SMSG_FRIEND_STATUS` | Two `0x68` candidates in connection startup/status (`WowConnection__StartConnect`, `ClientConnection__PollStatus`) are ordinary connection values. Static handler registration and `HandleStatus` body trace establish this S→C opcode. |
| `0x0069 CMSG_ADD_FRIEND` | Seven send-call leads include actual `FriendList::AddFriend` (`0x006B5400`); add/delete ignore and voice-ignore leads send their own opcodes. Eleven name hits also include Battlenet, complaint, and UI wrappers, rejected unless send-body dataflow matches. |
| `0x006A CMSG_DEL_FRIEND` | Six send-call leads belong to ignore/voice-ignore variants, not friend deletion. `FriendList::RemoveFriend` (`0x006B54C0`) is admitted only from its traced opcode+u64 body. |
| `0x006C CMSG_ADD_IGNORE`, `0x006D CMSG_DEL_IGNORE` | Six send leads per opcode include the expected ignore branch and false voice-ignore paths. The branch's emitted opcode and payload, not `Add`/`Del` names, separate the CString and GUID messages. |
| `0x0101 CMSG_STANDSTATECHANGE`, `0x01CC CMSG_PLAYED_TIME`, `0x0374 CMSG_SET_TITLE` | Send leads resolve to `ChangeStandState`, `Script_RequestTimePlayed`, and `Script_SetCurrentTitle` respectively. For `0x0374`, the extra `ClientServices__Logon` push of `0x374` has no title-body or matching send dataflow; actual sender is `Script_SetCurrentTitle`. |
| `0x006B CMSG_SET_CONTACT_NOTES`, `0x0419 CMSG_SET_PLAYER_DECLINED_NAMES` | Focused name/send indexes have no leads. Direct body traces still establish both senders; index silence is not treated as absence. |

The focused report totals and exact candidate addresses can be reproduced from
the retained `*-focused.txt` files listed in the preceding extraction command.
Every name, immediate, handler-map, and send-call lead was either tied to the
matching opcode/body control flow or explicitly rejected above; no candidate
alone was promoted to wire evidence.

## Exhaustive opcode-literal review

The native extractor was queried by canonical opcode name for every row. Its
focused reports include handler-map registrations, function-name and focused
immediate candidates, and `ClientServices::Send` callsite candidates. Its
`--all-literals` reports enumerate every exact immediate hit from the exhaustive
cross-reference: 1,145 raw hits across 24 opcodes. Material message-related hits
were followed through their functions and helpers and are the associations in
the native row table above. Other hits were rejected as numeric-immediate
collisions: their containing instruction/function uses the value as an
unrelated count, threshold, array size, flag, or ordinary constant and no
opcode-to-send/dispatch dataflow exists. In particular, `0x0064` and `0x0068`
have common-decimal collisions; literal presence alone was not accepted as
message use.

| Opcode | Exhaustive immediate hits | Material native association / disambiguation |
| --- | ---: | --- |
| `0x0062` | 56 | `FriendList::SendWho`; `ClientServices__SetCharacterInfo` hit is unrelated to opcode send. |
| `0x0063` | 59 | `FriendList::Initialize` registration → `OnWhoList`; other hits are numeric collisions. |
| `0x0064` | 375 | `CCommand_Whois` sender; unrelated decimal-100 comparisons/capacities are not opcode use. |
| `0x0065` | 51 | `FriendList::Initialize` registration → `WhoisResponseHandler`; other hits are numeric collisions. |
| `0x0066` | 32 | `Script_ShowFriends` sender; other hits are numeric collisions. |
| `0x0067` | 22 | `FriendList::Initialize` registration → `ContactListHandler`; other hits are numeric collisions. |
| `0x0068` | 105 | `FriendList::Initialize` registration → `FriendListStatusHandler`; other hits are numeric collisions. |
| `0x0069` | 79 | `FriendList::AddFriend` sender; FriendList name overlaps checked against actual send calls. |
| `0x006A` | 27 | `FriendList::RemoveFriend(WOWGUID)` sender; other hits are numeric collisions. |
| `0x006B` | 32 | `FriendList::SetNotes` sender; other hits are numeric collisions. |
| `0x006C` | 190 | `AddOrDelIgnore` / `AddIgnore` add branch; similarly named voice-ignore paths send another opcode. |
| `0x006D` | 34 | `AddOrDelIgnore` / `DelIgnore(WOWGUID)` delete branch; voice-ignore paths send another opcode. |
| `0x0101` | 30 | `CGPlayer_C::ChangeStandState` sender; name overlap alone was not accepted. |
| `0x01CC` | 13 | UI and player-construction request senders; opcode written through CDataStore. |
| `0x01CD` | 9 | Registered `PlayedTimeHandler`; other hits are numeric collisions. |
| `0x01FE` | 9 | `FriendList::Initialize` registration → `ReverseWhoisResponseHandler`; LFG/loot hits are unrelated. |
| `0x029D` | 2 | Registered `StandStateMessageHandler`; other hit is an unrelated numeric use. |
| `0x031C` | 4 | Registered `InvalidatePlayer`; other hits are numeric collisions. |
| `0x0373` | 4 | Registered `CGChat::OnTitleEarned`; other hits are numeric collisions. |
| `0x0374` | 3 | `Script_SetCurrentTitle` sender; other hits are numeric collisions. |
| `0x03C1` | 3 | Registered `OnCrossedInebriationThreshold`; other hits are numeric collisions. |
| `0x03C9` | 3 | `OnPlayerEvent` feature-status branch; other hits are numeric collisions. |
| `0x0419` | 1 | `CGlueMgr::DeclineCharacter` sender. |
| `0x041A` | 2 | Registered `CGlueMgr::OnCharDeclineResult`; other hit is unrelated. |

The full cached `.text` listing was searched for the matching registrations,
senders, and receivers. Direct handler-map entries corroborate the static
registrations enumerated above. Function-name overlaps and send-call indexes
were navigation aids; false name/immediate matches were rejected unless opcode
dataflow reached a CDataStore write or handler registration. No search miss or
source-only finding was used to infer absence. Static traces establish observed
reads/writes and dispatch, not packet boundaries or generic EOF policy.

## Source disagreements and non-wire policy

- Native disassembly controls field width/order where generated `wow_messages`
  differs: WHO result numeric fields, contact relation detail selection,
  friend-status branches, and raw status/boolean preservation are listed above.
- Build-matching wowm and AzerothCore establish WHO filter bounds of 10 zones and
  4 search terms; native sender uses fixed 10-zone/four-word storage. The codec
  enforces these evidenced receiver/sender limits before allocation or loops.
- `SMSG_RWHOIS` is absent from the pinned lower-source codecs/writers but is
  directly registered and parsed by the native client; its presence and layout
  are therefore retained from native evidence. The catalog snapshot keeps
  evidence tag `CatalogOnly` because that tag records absence of a pinned
  wow_messages layout; codec status is separately `Implemented` from native
  receiver evidence.
- `SMSG_CONTACT_LIST`'s optional 16-byte module key is native-only. It is private
  in the public value and redacted from `Debug`; tests verify key presence and
  redaction.
- Declined-name result has a native read asymmetry on error, not proof of an
  exact error-body boundary. The codec preserves the canonical 12-byte
  wowm/AzerothCore server output and also accepts the result-only native-consumed
  error form; neither choice claims native EOF behavior.
- Count feasibility is checked against remaining input before storage reserve or
  iteration. Enforced string bounds are only native WHO receiver buffer
  capacities (47-byte name, 95-byte guild, 255-byte WHOIS response), alongside
  WHO's established 10/4 counts and u32 count widths. No gameplay, identity,
  permission, text-encoding, or authentication policy is implemented.

## Independent fixtures and tests

`tests/fixtures/spec_043/social-codecs.hex` contains 35 synthetic independent
body literals (not captures): two directly traced stand-state witnesses and
33 social/message-metadata bodies, including minimal/canonical error and success
declined-name result forms. `tests/fixtures/spec_043/README.md` indexes all
fixture IDs and lengths. `tests/spec_043.rs` tests exact decode/encode/size,
every fixture prefix (including the accepted result-only error form), forbidden
trailing bytes, conditional friend and contact layouts, optional contact key
(including partial and overlong key), WHO limits/boundaries, RWHOIS
sentinels/nested records, unknown/raw values, and arbitrary-input successful
round trips. Tests use public production codec paths;
exact fixtures are independent of round trips.

No packet captures, server/client execution, external oracle checkout at test
time, or differential test harness was used. The repository currently has no
approved fuzz target infrastructure; property tests cover arbitrary byte
inputs, but no fuzz assurance is claimed. Native receiver early returns do not
establish generic packet EOF policy; strict complete-body decoders reject
trailing bytes as required by the shared codec contract.
