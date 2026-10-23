# SPEC-046 native and source review

Status: reviewed; 28 codec-bearing opcode slots / 31 directional codecs, plus one reviewed catalog-only slot (`0x0081`). This is a bounded build-12340 client contract, not a claim about other clients or custom servers.

## Provenance and review basis

- Native client: unmodified 3.3.5a build 12340; PE SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`. Disassembly and extractor cache are retained under `.upstream/native-12340/`; reproducible 116 focused/exhaustive opcode/name reports are under `.upstream/native-12340/spec-046/` (manifest and checksums included). Recreate with `python3 .upstream/native-12340/cache-spec-046-evidence.py`; verify per-spec outputs with `(cd .upstream/native-12340 && sha256sum -c spec-046/SHA256SUMS)` from repository root. Those reports are navigation aids, not proof by themselves; decisions below come from reviewed instructions/control flow and the named reconstructed paths.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- Numeric fields are read/written little-endian. `CString` limits below refer to content bytes before NUL, based on native destination-buffer capacities or explicit native sender validation; codecs preserve raw selector, GUID, flags, rank, area, and calendar bits.
- Every codec uses the shared `codec::reader::Reader` / `codec::writer::Writer` and owned `WireCString` / raw-value types. Complete-body decoders reject truncation and suffixes. Native handler EOF behavior is not inferred; strict suffix rejection is this crate's complete-body API policy.

## Native direction and layout traces

| Slot(s) | Reviewed build-12340 path and established contract |
| --- | --- |
| `0054` C→S, `0055` S→C | `DBCacheInstances.cpp:46` instantiates `DBCache<GuildStats_C>` with query opcode `CMSG_QUERY_GUILD_INFO`, integer key, and `sendRequester=false`; `DBCache<T>::SendSingleQuery` (`0x00668DA0`) writes opcode plus the 32-bit key only. `ReceiveGuildInfo` (`0x006359E0`) routes to `GuildStats_C::Unpack` (`0x0075B3E0`), which reads guild id, bounded name, ten bounded rank names, five emblem `u32`s, then trailing rank-count `u32`. This establishes both directions and the full response body.
| `0082` C→S, `0083` S→C | `Script_GuildInvite` (`0x00522A20`) checks `SStrLen(target) <= 48`, writes one CString, and sends. Registered `OnGuildInvite` (`0x006CC3B0`) reads inviter/guild strings into native buffers (48/96 bytes): content maxima 47/95.
| `0084` C→S, `0085` C→S, `0086` S→C | `CGPlayer_C::AcceptGuild` (`0x006D4760`) and `DeclineGuild` (`0x006D47D0`) send only their opcode. Registered `OnGuildDecline` (`0x006CC410`) reads one bounded name (48-byte buffer; 47 content bytes). Empty request bodies are corroborated by wowdecomp and AzerothCore; native EOF policy remains unknown.
| `0087` C→S, `0088` S→C | `Script_GuildInfo` (`0x00515C50`) sends opcode only. Registered `CGGuildInfo::Script_GuildInfo` (`0x006CC440`) reads guild CString, packed calendar `u32`, member-count `u32`, account-count `u32`; all numeric words remain raw.
| `0089` C→S, `008A` S→C | `CGGuildInfo::QueryRosterAndRanks` (`0x005CA9B0`) sends the roster request with no body. Registered `CGGuildInfo::ClientGuildRosterHandler` (`0x005CC5D0`) reads member-count `u32`, MOTD CString, guild-info CString, rank-count `u32`, 56-byte rank records, then member records. Native rank storage is ten records. A member is full `u64` GUID, raw status `u8`, name CString, rank `u32`, level/class/gender `u8` each, area `u32`, offline-time `f32` bits iff status is zero, then public/officer-note CStrings. Native member-name and note buffers are 48/128 bytes; roster MOTD/info buffers are 516/2004 bytes. Nonzero statuses all use online layout and are preserved.
| `008B` C→S, `008E` C→S, `0090` C→S | `Script_GuildPromote` (`0x00522BC0`), `Script_GuildUninvite` (`0x00522AF0`), and `Script_GuildSetLeader` (`0x00522D60`) each validate target length `<= 48`, write one CString, and send. All permit 48 content bytes; no name lookup/gameplay validation is encoded.
| `008D` C→S, `008F` C→S | `Script_GuildLeave` (`0x00515B70`) and `Script_GuildDisband` (`0x00515BE0`) send opcode only. Empty payloads are active request actions, corroborated by wowdecomp/AzerothCore readers.
| `0091` C→S | `Script_GuildSetMOTD` (`0x00515A90`) writes one CString after copying into a 516-byte buffer (515 content bytes). Native `ScrubString` limit is 129 for the intermediate source, not the final buffer's wire maximum.
| `0092` S→C | Registered `OnGuildEvent` (`0x006D92D0`) reads raw selector `u8`, description count `u8`, that many CStrings into three 1,024-byte buffers, then full GUID iff selector is 3, 4, 12, or 13. Other/unknown selector values have no GUID tail. Preserve unknown selector and string bytes; native capacities imply count <=3 and 1,023 content bytes per description.
| `0093` S→C | Registered `OnGuildCommandResult` (`0x006CC590`) reads command `u32`, name CString into 96-byte buffer, and result `u32`; selectors stay raw.
| `01F1` C→S, `01F1` S→C | `CGPlayer_C::SaveTabard` (`0x006DB320`) writes full NPC GUID then five `u32` emblem words and sends. The registered `OnGuildEmblemError` (`0x006D9230`) reads one `u32` result. Request and response are distinct codecs. Native UI validation of emblem values is not a codec validity rule.
| `0231` C→S | `Script_GuildControlSaveRank` (`0x005CB170`) writes rank id `u32`, raw rights `u32`, name CString (64-byte destination), money limit `u32`, then six `(rights u32, slots/day u32)` pairs.
| `0232` C→S | `Script_GuildControlAddRank` (`0x005CB330`) writes one CString into the 64-byte rank-name buffer.
| `0233` C→S | `Script_GuildControlDelRank` (`0x005CB3F0`) sends opcode only.
| `0234` / `0235` C→S | `Script_GuildRosterSetPublicNote` (`0x005CAD00`) and `Script_GuildRosterSetOfficerNote` (`0x005CAE20`) write target name CString (48-byte buffer) and note CString (128-byte buffer), in that order.
| `02FC` C→S | `Script_SetGuildInfoText` (`0x005CB820`) writes one CString into the 2,004-byte native info-text buffer; maximum 2,003 content bytes.
| `03FD` C→S, `03FD` S→C | `CGGuildInfo::QueryPermissions` (`0x005CAA40`) sends empty request. Registered `CGGuildInfo::OnGuildPermissions` (`0x005CB9F0`) reads rank `u32`, rights `u32`, money/day `u32`, purchased-tab count `u8`, and six `(rights u32, slots/day u32)` pairs: 61 bytes total.
| `03FF` C→S, `03FF` S→C | `Script_QueryGuildEventLog` (`0x005CC470`) sends empty request. Registered `Packet_MSG_GUILD_EVENT_LOG_QUERY` (`0x005CA6A0`) reads count `u8`, then records. Every record has type `u8`, primary GUID `u64`; types 2/6 omit second GUID, all other raw types include `u64`; types 3/4 include rank `u8`; every record ends with age/time `u32`. Native UI stores/parses at most 100 entries (`GuildInfo.cpp:126–180`) and ignores any additional declared records. The wire codec preserves the u8 count's full representable range (0..=255) and all declared records; 100 is a native presentation/storage clamp, not a codec rejection rule.

All empty client payloads above are active message-specific sends. They are not inferred from an absent reader. Exact EOF/trailing-byte behavior remains unproven by native code.

### Reviewed native instruction spans

The following are build-12340 virtual-address intervals in the cached complete `.text` disassembly. Binana's symbol ranges were used only to navigate; endpoint and field conclusions come from tracing the original instructions and call targets. For the event-log receiver, the direct handler-map operand is `0x005CA6A0`; Binana's range labels overlap its enclosing roster-sort symbol, so the registered entry and its own prologue/control flow were followed directly through return at `0x005CA86C`.

| Direction / body | Reviewed native disassembly interval(s) |
| --- | --- |
| `0x0054` C→S query and `0x0055` S→C query response | `DBCache__GuildStats_C__SendSingleQuery 0x00668DA0–0x00668E4C`; `ReceiveGuildInfo 0x006359E0–0x00635A3C`; `GuildStats_C__Unpack 0x0075B3E0–0x0075B47E` |
| `0x0082` C→S invite and `0x0083` S→C invite | `Script_GuildInvite 0x00522A20–0x00522AE4`; `OnGuildInvite 0x006CC3B0–0x006CC40C` |
| `0x0084` C→S accept, `0x0085` C→S decline, `0x0086` S→C decline | `CGPlayer_C__AcceptGuild 0x006D4760–0x006D47C6`; `CGPlayer_C__DeclineGuild 0x006D47D0–0x006D4836`; `OnGuildDecline 0x006CC410–0x006CC43B` |
| `0x0087` C→S info request and `0x0088` S→C guild info | `Script_GuildInfo 0x00515C50–0x00515CB8`; `CGGuildInfo__Script_GuildInfo 0x006CC440–0x006CC554` |
| `0x0089` C→S roster request and `0x008A` S→C roster | `CGGuildInfo__QueryRosterAndRanks 0x005CA9B0–0x005CAA3A`; `CGGuildInfo__ClientGuildRosterHandler 0x005CC5D0–0x005CC981` |
| `0x008B` promote, `0x008E` remove, `0x0090` leader, all C→S | `Script_GuildPromote 0x00522BC0–0x00522C84`; `Script_GuildUninvite 0x00522AF0–0x00522BB4`; `Script_GuildSetLeader 0x00522D60–0x00522E24` |
| `0x008D` leave, `0x008F` disband, both C→S | `Script_GuildLeave 0x00515B70–0x00515BD8`; `Script_GuildDisband 0x00515BE0–0x00515C48` |
| `0x0091` C→S MOTD | `Script_GuildSetMOTD 0x00515A90–0x00515B6D` |
| `0x0092` S→C event | `OnGuildEvent 0x006D92D0–0x006D990D` |
| `0x0093` S→C command result | `OnGuildCommandResult 0x006CC590–0x006CC86B` |
| `0x01F1` C→S emblem save and S→C result | `CGPlayer_C__SaveTabard 0x006DB320–0x006DB502`; `OnGuildEmblemError 0x006D9230–0x006D92D0` |
| `0x0231` rank edit, `0x0232` add rank, `0x0233` delete rank, all C→S | `Script_GuildControlSaveRank 0x005CB170–0x005CB329`; `Script_GuildControlAddRank 0x005CB330–0x005CB3E3`; `Script_GuildControlDelRank 0x005CB3F0–0x005CB461` |
| `0x0234` public note, `0x0235` officer note, both C→S | `Script_GuildRosterSetPublicNote 0x005CAD00–0x005CAE1D`; `Script_GuildRosterSetOfficerNote 0x005CAE20–0x005CAF40` |
| `0x02FC` C→S guild info text | `Script_SetGuildInfoText 0x005CB820–0x005CB8F6` |
| `0x03FD` C→S permissions request and S→C response | `CGGuildInfo__QueryPermissions 0x005CAA40–0x005CAAF0`; `CGGuildInfo__OnGuildPermissions 0x005CB9F0–0x005CBADC` |
| `0x03FF` C→S event-log request and S→C response | `Script_QueryGuildEventLog 0x005CC470–0x005CC502`; registered receiver entry `0x005CA6A0–0x005CA86C` |

For `0x0081`, all four retained focused/all-literal reports per name/value were checked. The direct handler map and exhaustive report show no matching guild-create receiver or sender; the 31 raw numeric hits are unrelated constants, UI capacities/error selectors, non-protocol data, or linear-decoding false positives. The two name overlaps route to calendar signup UI, not guild-create networking. The separate `0x0081` disposition section records the concrete endpoint search and source-positive candidates.

## Four-source comparison and adjudication

1. **Native is controlling.** All 31 codec directions above were traced through the original client disassembly and reconstructed named paths. Static opcode/name and numeric-literal searches were reviewed as leads, not treated as endpoint proof.
2. **wowdecomp corroboration.** Reconstructed packet senders/readers are in `WoW/Source/DB/DBClient/DBCache.h`, `DBCacheInstances.cpp`, `Object/ObjectClient/GuildStats_C.cpp`, `Player_C.cpp`, `Ui/GameUI_Scripts.cpp`, `Ui/GuildInfo.cpp`, and `Ui/GuildInfo_Scripts.cpp`. Native instructions were checked for every contract used by codecs.
3. **AzerothCore comparison.** Matching packet declarations/readers/writers are in `src/server/game/Server/Packets/GuildPackets.h/.cpp`, `src/server/game/Handlers/GuildHandler.cpp`, and `src/server/game/Guilds/Guild.cpp/.h`. It agrees on the query response's trailing rank count, roster rank/member ordering and widths, guild info words, command-result order, event GUID suffix, 61-byte permission response, and event-log selector branches. Server gameplay gates, guild rank/name limits unrelated to native buffers, and configurable event-log retention are not imported as wire rules.
4. **wow_messages comparison.** Declarations and generated/manual codecs under `wow_message_parser/wowm/world/guild/`, `world/queries/`, `wow_world_base/src/shared/`, and `wow_world_messages/src/world/{shared,wrath}/` were inspected. Four concrete differences are resolved in favor of stronger evidence:
   - `smsg_guild_query_response.wowm` and generated Wrath codec omit the final rank-count `u32`; native `GuildStats_C::Unpack` and AzerothCore writer both read/write it. Codec retains it.
   - the 3.3.5 roster candidate includes an extra `u32 unknown` after member GUID; native parser and AzerothCore writer place status `u8` immediately after full GUID. Codec follows native/AC and does not invent that word.
   - `smsg_guild_event.wowm` and generated codec omit selector-dependent GUID; native receiver and AzerothCore writer append it for 3/4/12/13. Codec retains the GUID only for those four selector values.
   - `msg_guild_event_log_query.wowm:9–24` and generated `world/shared/guild_log_event_tbc_wrath.rs::GuildLogEvent::{read,write_into_vec}` branch by the shared `GuildEvent` enum: rank byte for selectors 0/1 and second GUID for 3/4. That conflicts with both build-12340 `Packet_MSG_GUILD_EVENT_LOG_QUERY` and AzerothCore's `GuildEventLogQueryResults::Write`: native omits second GUID for 2/6 and reads rank byte for 3/4. The direct native handler at `0x005CA6A0` reads selector then primary GUID (`0x005CA753–0x005CA798`); comparisons `0x005CA79F–0x005CA7A7` skip second GUID only for 2/6; comparisons `0x005CA7F5–0x005CA800` select a rank-byte read at `0x005CA80B–0x005CA81A`; age `u32` follows at `0x005CA81D–0x005CA823`. AzerothCore `GuildPackets.cpp::GuildEventLogQueryResults::Write` uses `GUILD_EVENT_LOG_JOIN_GUILD=2`, `LEAVE_GUILD=6`, `PROMOTE_PLAYER=3`, and `DEMOTE_PLAYER=4` (`Guild.h:208–216`). wowdecomp's `Ui/GuildInfo.cpp::Packet_MSG_GUILD_EVENT_LOG_QUERY` corroborates those same branches, but native instructions control. The generated wow_messages codec also rejects unknown enum values above 19; native retains any raw `u8` and applies default second-GUID/no-rank layout, as does this codec. Codec follows native layout; independent mixed-selector bytes are `S046-SC-03FF-EVENT-LOG-BRANCHES`. See also [ORACLE-046](../../specs/KNOWN-ORACLE-BUGS.md#oracle-046-guild-event-log-selector-branches).
   Other layout differences are not promoted from a reference declaration without matching native evidence.

## `0x0081 CMSG_GUILD_CREATE` disposition

Final disposition: **reviewed catalog-only / nonblocking; no codec and no body claim**.

- wow_messages declares one guild-name CString (`cmsg_guild_create.wowm:3–7`) and generates a matching candidate codec. AzerothCore catalog/registration includes a reader, but `WorldSession::HandleGuildCreateOpcode` only logs the request as a possible hacking attempt (`GuildHandler.cpp:37–40`). These are source-positive leads, not proof that build-12340 client emits it.
- wowdecomp has enum value `CMSG_GUILD_CREATE = 0x0081` in `WoW/Source/Net/Types.h`, but no matching message sender or body reader. Calendar function-name overlaps `CGCalendar__CreateGuildSignUpEvent` (`0x005BBF20`, `0x005BC030`) are calendar signup UI routines, not packet endpoints.
- Native focused and exhaustive candidate reports find zero direct handler registrations, zero normalized handler-map rows, zero protocol-context candidates, and zero `ClientServices::Send` calls in a guild-create route. Reviewed raw `0x81` hits are non-opcode uses: Windows status mapping (`0x0040D49A`), a generic helper argument (`0x00565592`), MOTD/string-buffer capacities (`0x00515AFB`, `0x005CA06D`, `0x005CC663`), guild-bank display-error argument (`0x005A5182`), plus non-protocol numeric/data references. The calendar name matches are not sends. No native route or body contract is established.
- Keep the legacy reference catalog row visible as `Unimplemented`; do not create an empty or CString codec. This bounded build-12340 disposition does not claim absence in other clients or custom servers.

## Native limits and codec boundary decisions

- Name and text caps are native destination-buffer content maxima: target/member/inviter names 47 or sender-validated 48 as stated by each native call; guild names 95; rank names 63; command-result name 95; MOTD 515; guild-info text 2,003; roster notes 127; event descriptions 1,023. NUL terminators are wire bytes and are excluded from those content counts.
- Roster rank count is capped at native fixed storage count 10. Member count is `u32`; decoder checks minimum feasible remaining bytes with checked arithmetic before allocation/iteration and bounds every CString to its local buffer. `S046-SC-008A-ROSTER-U32-MAX-MEMBER-COUNT` uses a maximally declared member count and verifies early rejection by exact minimum-region truncation (or checked multiplication overflow on narrower targets).
- Event description count is bounded to native three-string storage. Offline float bits and raw masks/selectors are retained without gameplay validation.
- Event-log count remains `u8`; native's 100-entry UI cap does not rewrite the declared count or make 101..=255 malformed. The codec parses the complete declared sequence, with per-record feasibility checked before iteration.
- Four-source evidence does not establish packet captures or native whole-frame EOF policy. No cross-version or app eligibility claim is made.

## Tests and fixtures

The 24 valid-body fixture files are synthetic independent byte literals, not captures; one additional malformed-count literal exercises `u32::MAX` roster members. Their stable IDs, exact lengths, opcode/direction, fields/branches, source derivations, and public-test coverage are indexed in [`tests/fixtures/spec_046/README.md`](../../tests/fixtures/spec_046/README.md). Twelve public tests are in `tests/spec_046.rs` and cover every codec direction, exact read/write/length, every strict prefix, suffix rejection, online/offline roster branches, the maximum malformed roster count before allocation, all four event GUID selectors, unknown selectors, event-log types 2/3/4/6/unknown, raw permission bits, decoder acceptance at each native CString maximum and rejection at maximum-plus-one, string/count boundaries, malformed counts, max 10 ranks, max 255 wire event-log entries, opcode direction status, and arbitrary-input decode/re-encode properties.

## Remaining assurance limits

No native packet capture/client execution is claimed. Native EOF behavior is untraced. Fuzz infrastructure is not available; arbitrary-input property tests are not fuzz assurance. Hosted CI has not been run. Local format, Clippy, tests, rustdoc, and `make check` results are reported separately in the implementation completion record.
