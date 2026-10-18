# SPEC-029 native endpoint and source review

Build-12340 client SHA-256: `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Pinned wow_messages revision: `c649e09477528a36472f8c05baff60c0fc7db4d`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.

This is static instruction/source review, not client execution or packet
capture evidence. Native addresses refer to retained
[`client-12340.text.disassembly.txt`](../../../.upstream/native-12340/client-12340.text.disassembly.txt),
`function-symbol-index.tsv`, `native-message-handler-map.tsv`,
`client-services-send-call-sites.tsv`, `opcode-literal-crossrefs.tsv`, and the
per-opcode query outputs under `spec-029/`. Cache checksums passed with
`sha256sum -c .upstream/native-12340/SHA256SUMS` from repository root. No new
binary extraction or disassembly was performed. Pinned wow_messages has no
independent message-specific wire-byte tests for these rows. No matching
packet-byte tests were found under AzerothCore `src/test/` either. The generated
Wireshark parser snapshot and wow_messages print-testcase methods are assessed
below; neither supplies independent fixed packet bytes.

Source path roots: AzerothCore paths below are relative to
`.upstream/azerothcore-wotlk/`: `MiscHandler.cpp` is
`src/server/game/Handlers/MiscHandler.cpp`; `NPCHandler.cpp` is
`src/server/game/Handlers/NPCHandler.cpp`; `SpellHandler.cpp` is
`src/server/game/Handlers/SpellHandler.cpp`; `Player.cpp` is
`src/server/game/Entities/Player/Player.cpp`; `Spell.cpp` is
`src/server/game/Spells/Spell.cpp`. Its opcode catalog is
`src/server/game/Server/Protocol/Opcodes.h` and `Opcodes.cpp`. Supplemental TrinityCore `92127cd6252edb96fbfa36540db0eba17d0031fa` paths are relative to `.upstream/TrinityCore-3.3.5/`; tracked `SMSG_RESURRECT_FAILED` matches are only `src/server/game/Server/Protocol/Opcodes.h:623` and `Opcodes.cpp:725`, with no packet writer/body reader in `src/server/game/`. wowm basenames below are under
`.upstream/wow_messages/wow_message_parser/wowm/world/resurrect/`. Generated
Rust basenames are under `.upstream/wow_messages/wow_world_messages/src/world/`
(`shared/`, `tbc/`, or `wrath/` as identified by each path).

## Final row dispositions

| Opcode / direction | Native build-12340 evidence | AzerothCore comparison | wow_messages comparison | Final contract |
| --- | --- | --- | --- | --- |
| `0x015B` `SMSG_RESURRECT_REQUEST` S→C | `OnResurrectRequest` `0x006DBD00–0x006DBDEC` reads full GUID, u32-sized name region, then two u8 values (`CDataStore` calls at `0x006DBD11`, `0x006DBD1C`, `0x006DBD2B`, `0x006DBD39`, and `0x006DBD44`). `Script_ResurrectHasSickness` `0x005159C0` tests first stored octet for nonzero; `Script_ResurrectHasTimer` `0x00515A00` tests second. | `Spell::SendResurrectRequest` (`src/server/game/Spells/Spell.cpp:5232–5253`) writes sized name bytes including NUL, two octets, and conditionally u32 zero when `SPELL_ATTR3_NO_RES_TIMER` is set. `ByteBuffer` string operator writes terminal NUL. The conditional u32 is an AC extension not consumed by native reader. | `smsg_resurrect_request.wowm`, generated Rust codec, and generated Wireshark parser encode sized CString plus one strict Bool. The parser snapshot is derived from wowm, not independent wire evidence; all are one byte short relative to native and AC. | Full GUID + u32-sized NUL-terminated raw name + exactly two raw u8 fields in the admitted complete-body contract. Exclude AC-only `NO_RES_TIMER` u32; complete-body decoder rejects it as trailing data. Native does not prove EOF behavior. |
| `0x015C` `CMSG_RESURRECT_RESPONSE` C→S | `CGPlayer_C__AcceptResurrectRequest` `0x006D1D30–0x006D1DD4` sends full GUID + argument u8 (opcode immediate `0x006D1D4A`; field writes/send `0x006D1D71–0x006D1D9A`). Accept/decline callers `0x0051AAC0` / `0x0051AAF0` pass 1 / 0. | `MiscHandler.cpp::HandleResurrectResponseOpcode` reads `ObjectGuid` then raw `uint8 status`; zero declines, nonzero accepts. | `cmsg_resurrect_response.wowm` and `cmsg_resurrect_response_vanilla_tbc_wrath.rs`: full GUID + u8. | Full u64 GUID + raw u8 status; 9 bytes. No boolean restriction. |
| `0x01D2` `CMSG_RECLAIM_CORPSE` C→S | `Script_RetrieveCorpse` `0x0051B800–0x0051B8A3` builds/sends full u64 GUID (opcode immediate `0x0051B830`, GUID write `0x0051B857–0x0051B867`, send `0x0051B873`). | `MiscHandler.cpp::HandleReclaimCorpseOpcode` reads `ObjectGuid`. | `cmsg_reclaim_corpse.wowm` and `cmsg_reclaim_corpse_vanilla_tbc_wrath.rs`: full GUID. | Full u64 GUID; 8 bytes. |
| `0x01E5` `CMSG_GHOST` C→S | No registered native receiver or `ClientServices::Send` path. All six immediate references were inspected; `0x005D3F22` passes it as an unused trailing argument to `ClntObjMgrObjectPtr` (`0x004D4DB0`), whose reviewed body consumes GUID low/high and mask `8`; result stays in local pet/object comparisons. Other hits are error/event selectors. Details below. | `Opcodes.h:515`, `Opcodes.cpp:616`: `STATUS_NEVER` / `Handle_NULL`; no game-source packet reader or writer. | No matching wowm declaration or generated message codec. | **Reviewed catalog-only / nonblocking.** No codec or packet fixture. |
| `0x021C` `CMSG_SPIRIT_HEALER_ACTIVATE` C→S | `CGPlayer_C__TalkToSpiritHealer` `0x006DB010–0x006DB171` sends full u64 GUID (opcode immediate `0x006DB116`). | `NPCHandler.cpp::HandleSpiritHealerActivateOpcode` reads `ObjectGuid`. | `cmsg_spirit_healer_activate.wowm` and `cmsg_spirit_healer_activate_vanilla_tbc_wrath.rs`: full GUID. | Full u64 GUID; 8 bytes. |
| `0x0222` `SMSG_SPIRIT_HEALER_CONFIRM` S→C | `CGPlayer_C__PlayerInitializeMessageHandlers` `0x006E83B0–0x006E8ED5` registers `OnPlayerEvent` at `0x006E8ABF`. Handler `OnPlayerEvent` spans `0x006E2E90–0x006E418E`; dispatch subtracts `0x021B`, indexes byte table `0x006E4378`, and for opcode `0x0222` reads byte `01` at `0x006E437F`; jump-table entry bytes `02 3A 6E 00` at `0x006E4364` target `0x006E3A02`. That branch reads 8 bytes via `CDataStore` helper `0x0047B400` and calls spirit-healer interaction path. | No matching writer found in pinned game sources. Registration is metadata only. | `smsg_spirit_healer_confirm.wowm` and `smsg_spirit_healer_confirm_vanilla_tbc_wrath.rs`: full GUID. | Full u64 GUID; 8 bytes. AC writer gap remains explicit; native reader + declaration support layout. |
| `0x0252` `SMSG_RESURRECT_FAILED` S→C | Registration at `0x006E8BA7` maps opcode `0x0252` to wrapper `0x006CE470–0x006CE47A`. Its only calls are `CGGameUI__UpdateActivePlayer` `0x00520F70–0x00520FD1`, then return; that function does not read a packet body. `OnPlayerEvent` literal at `0x006E3038` is an error/display selector. Neither route establishes exact EOF or a zero-byte wire body. | `Opcodes.h:624`, `Opcodes.cpp:725` contain catalog/registration metadata only. No matching packet writer or body reader exists in pinned game sources. Supplemental TrinityCore 3.3.5 `src/server/game/Server/Protocol/Opcodes.h:623` and `Opcodes.cpp:725` have opcode metadata only; no matching packet writer/body reader exists in its `src/server/game/`. | `smsg_resurrect_failed.wowm` declares u32 `unknown` with explicit comment “arcemu is the only emulator that has this”; generated codec imposes four bytes but supplies no Wrath evidence or tests. | **Reviewed catalog-only / nonblocking.** Keep S→C metadata; no body contract, empty codec, or packet fixture is admitted. Native registered no-read route is positive endpoint evidence, fully traced, but does not establish output bytes/EOF. Reopen if build-specific writer/capture/body-boundary evidence appears. |
| `0x0269` `SMSG_CORPSE_RECLAIM_DELAY` S→C | `CGGameUI__InitializeGame` `0x0052B550–0x0052BADA` registers opcode to shared dispatcher `0x00526530` at `0x0052B57E`. Dispatcher subtracts `0x0216`, reads byte table `0x00526F24`; opcode `0x0269` maps to byte `02` at `0x00526F77`, then jump-table bytes `D8 67 52 00` at `0x00526EF8` target branch `0x005267D8`. Branch reads one u32 and calls `0x00513A80`, which adds raw word to `OsGetAsyncTimeMs` (`0x0086AE20`). | `Player::CalculateCorpseReclaimDelay` (`Player.cpp:13234–13277`) converts to milliseconds with `IN_MILLISECONDS`; `SendCorpseReclaimDelay` writes raw u32. | `smsg_corpse_reclaim_delay.wowm` and `smsg_corpse_reclaim_delay_vanilla_tbc_wrath.rs` interpret the value as `Seconds` / `Duration::from_secs`. | Raw u32 milliseconds; 4 bytes. Corrects the pinned seconds interpretation (ORACLE-029). |
| `0x02B3` `CMSG_SELF_RES` C→S | Native sender `Script_UseSoulstone` `0x0051ADD0–0x0051AE78` sends opcode without body fields (opcode immediate `0x0051AE18`, send call `0x0051AE30`). | `SpellHandler.cpp::HandleSelfResOpcode` reads no fields. | `cmsg_self_res.wowm` and `cmsg_self_res_vanilla_tbc_wrath.rs` are empty. | Empty body; native sender, AC reader and declaration agree. |
| `0x0378` `SMSG_DEATH_RELEASE_LOC` S→C | `OnPlayerEvent` branch `0x006E3DCA–0x006E3E5D` reads u32 and three f32 values (`CDataStore` calls `0x006E3DE2`, `0x006E3DEB`, `0x006E3DF6`, `0x006E3E01`), then passes raw map/position to `0x0051F690`. | `src/server/game/Entities/Player/Player.cpp::Player::ResurrectPlayer` (line 4551) and `Player::RepopAtGraveyard` (line 5037) write map u32 plus three floats; `0xFFFFFFFF` with zero coordinates clears healer marker. | `smsg_death_release_loc.wowm` and `world/wrath/smsg_death_release_loc.rs` use a closed `Map` conversion. | Raw u32 map + three raw f32 words; 16 bytes. Preserve sentinel and all float bits; corrects closed Map candidate (ORACLE-029). |
| `0x037A` `SMSG_FORCED_DEATH_UPDATE` S→C | Native handler registration maps to `OnPlayerEvent` `0x006E2E90–0x006E418E`; opcode subtraction at `0x006E3E80` selects branch `0x006E3F08`, which calls `0x00520F70` and performs forced-death/repop update without body reads. No EOF behavior is established. | No matching writer found in pinned game sources. | `smsg_forced_death_update.wowm` and `smsg_forced_death_update_tbc_wrath.rs` are empty. | Empty defined field layout. Complete-body codec requires zero bytes; native unread-suffix behavior is not claimed. |
| `0x0494` `SMSG_PRE_RESURRECT` S→C | `OnUnitPreResurrect` `0x00716D80–0x00716DAB` obtains GUID using `CDataStore::GetPackedGuid` at `0x0076DC20`. | `Player::BuildPlayerRepop` (`Player.cpp:4500`) writes `GetPackGUID()`. | `smsg_pre_resurrect.wowm` and `world/wrath/smsg_pre_resurrect.rs`: packed GUID. | Packed GUID, one mask byte plus selected low-to-high GUID octets. Accept selected zero octets; encode canonical form. |
| `0x049C` `CMSG_HEARTH_AND_RESURRECT` C→S | Native sender `Script_HearthAndResurrectFromArea` `0x0054C7A0–0x0054C807` emits opcode only (immediate `0x0054C7A9`). | `MiscHandler.cpp::HandleHearthAndResurrect` takes unused `recv_data` and reads no fields. | `cmsg_hearth_and_resurrect.wowm` and `world/wrath/cmsg_hearth_and_resurrect.rs` are empty. | Empty body; native sender, AC reader and declaration agree. |

## Generated parser snapshot comparison

Pinned `.upstream/wow_messages/wow_message_parser/tests/wireshark/parser.txt`
contains generated switch cases for several SPEC-029 names: reclaim corpse
(full u64), resurrection response (u64 + u8), corpse delay (u32), resurrection
request (u64 + sized CString + one byte), and spirit-healer confirm (u64).
The resurrection-request case at `parser.txt:5694–5697` consumes only one
post-name octet, matching wowm and the generated Rust codec, not the native
reader and applicable AzerothCore sender. This file is generated by
`wow_message_parser/src/wireshark_printer/mod.rs::write_to_repo_files`
(`:82–96`); it is a declaration-derived parser snapshot, not an independent
packet vector or compatibility test. It adds no evidence weight beyond the
pinned declaration/codecs already compared above.

## Nested native reader/writer trace notes

The instruction-level paths below were rechecked against the identity-verified
complete `.text` listing. They document only observed behavior; static code does
not prove captures or packet EOF policy.

- `OnResurrectRequest` (`0x006DBD00–0x006DBDED`) calls `0x0047B400` at
  `0x006DBD11` for eight GUID bytes, `0x0047B3C0` at `0x006DBD1C` for the u32
  name count, `0x0047B6B0` at `0x006DBD2B` for exactly that many bytes, and
  `0x0047B340` at `0x006DBD39` / `0x006DBD44` for the two u8 suffixes. These
  fixed-width and counted reads share bounds helper `0x0047B290`; it checks the
  requested region against the datastore's current extent and has a refill
  callback path when the region is outside its current buffer. The counted
  helper returns a pointer into the input and advances by the count; it does
  not scan for or validate a terminal NUL. The native handler then checks the
  first name byte and stores the two raw suffix bytes in separate globals;
  there is no loop or further packet read. The required final NUL follows the
  `SizedCString` declaration and applicable AzerothCore writer, not an explicit
  native terminator check. The handler returns without reading AC's optional
  `NO_RES_TIMER` word.
- `CDataStore` helpers `0x0047B340`, `0x0047B3C0`, `0x0047B400`, and
  `0x0047B440` read one, four, eight, and four bytes respectively after the
  shared bounds check; the last loads/stores one f32 word. Writer helper
  `0x0047B100` writes two consecutive u32 words and advances by eight; the
  adjacent `0x0047AFE0` writes one byte. These are the operations reached by
  the GUID/status senders and the death-location reader, not inferred from
  helper names.
- `OnPlayerEvent`'s `0x0222` table branch (`0x006E3A02`) reads one full GUID via
  the eight-byte helper and continues into the spirit-healer interaction path.
  Its `0x0378` branch (`0x006E3DCA–0x006E3E5D`) reads map u32 followed by three
  f32 words and passes them to `0x0051F690`; its `0x037A` branch (`0x006E3F08`)
  calls the forced-death update routine without a body read. These dispatch
  branches do not establish unread-suffix behavior.
- The registered `0x0269` dispatcher reaches `0x005267D8`, reads one u32 via
  `0x0047B3C0`, then calls `0x00513A80`. That function calls
  `OsGetAsyncTimeMs` (`0x0086AE20`) and adds the raw word to the returned clock.
  No loop or second field is read.
- `OnUnitPreResurrect` (`0x00716D80–0x00716DAC`) calls packed-GUID reader
  `0x0076DC20`. It reads a mask u8, loops over eight bit positions in ascending
  order, and for every selected bit reads one u8 and ORs it into that GUID byte
  position. It does not reject a selected zero octet. AzerothCore's
  `GetPackGUID()` writer and the pinned generated writer emit canonical masks;
  accepting noncanonical selected-zero input follows the native reader.
  Independent regression `S029-0494-SC-PRE-RESURRECT-SELECTED-ZERO-OCTET`
  (`01 00`) decodes to GUID zero and re-encodes as canonical `00`.
- Native client senders were traced through their packet writer and terminal
  send call: `CGPlayer_C__AcceptResurrectRequest` (`0x006D1D30–0x006D1DD7`)
  writes opcode `0x015C`, two u32 GUID words through `0x0047B100`, then the
  argument u8 through `0x0047AFE0`, and sends at `0x006D1D9A`;
  `Script_RetrieveCorpse` (`0x0051B800–0x0051B8A3`) writes `0x01D2`, two GUID
  words and sends at `0x0051B873`; `CGPlayer_C__TalkToSpiritHealer`
  (`0x006DB010–0x006DB171`) writes `0x021C`, two GUID words and sends at
  `0x006DB159`. `Script_UseSoulstone` (`0x0051ADD0–0x0051AE78`) and
  `Script_HearthAndResurrectFromArea` (`0x0054C7A0–0x0054C807`) initialize the
  message with opcodes `0x02B3` and `0x049C`, append no body fields, and send.
  Their gameplay predicates choose whether to reach these send blocks; they do
  not add conditional wire fields.

## `0x01E5` bounded catalog-only review

Pinned source revisions are listed above. Exact opcode/name: `0x01E5`
`CMSG_GHOST`, catalog direction C→S. AzerothCore has only catalog/registration
metadata (`STATUS_NEVER` / `Handle_NULL`); no packet body use was found in
pinned game sources. wow_messages has no declaration, codec or tests. The
native name-overlap query also returns four local ghost/dead-state predicate or
status functions; none registers a message handler or provides a send path.

Native opcode-literal cross-reference contains six immediate hits:

| Address | Function/path | Review result |
| --- | --- | --- |
| `0x00526656` | caller of `0x005216F0` | Value is passed as a table-driven client error/display selector; not a network send. |
| `0x005D3F22` | `CGPetInfo__PetActionsUsable` `0x005D3E80` | Pushes `0x01E5` and pointer `0x00A1A940` after GUID low/high and mask `8` for `ClntObjMgrObjectPtr` `0x004D4DB0`. Callee reads GUID low/high and mask at stack `+0x10`; it never reads trailing `+0x14/+0x18`. Returned object is compared locally with pet/player objects; this is not a packet constructor or send. |
| `0x006D7D0E` | `OnQuestItemLoot` `0x006D7C30` | Diagnostic/error reporting call `0x0081B530` with message arguments; not a send. |
| `0x006D8178` | `OnQuestUpdate` `0x006D8030` | Diagnostic/error reporting call `0x0081B530`; not a send. |
| `0x006D823C` | `OnQuestUpdate` `0x006D8030` | Diagnostic/error reporting call `0x0081B530`; not a send. |
| `0x006D8333` | `OnQuestUpdate` `0x006D8030` | Diagnostic/error reporting call `0x0081B530`; not a send. |

The exact hit set was cross-checked against native handler registration,
`ClientServices::Send` call-site indexes, and focused caller/callee paths. The
candidate at `0x005D3F22` is a local object-manager lookup, not a packet-shaped
value. No native receiver or sender body contract is admitted. This bounded
disposition applies only to matching unmodified build-12340 client behavior;
it does not claim universal nonexistence or exclude custom-server behavior.

## Function-name candidate audit

Focused function-name queries returned these resurrection/death overlaps; each
candidate was checked against its retained function range, call path, handler map,
and send-call index. These names are navigation evidence, not opcode evidence.

| Opcode query | Candidate function(s) and exact symbol range | Review result |
| --- | --- | --- |
| `0x015B`, `0x015C` | `CGGameUI__OpenResurrectRequest` `0x00512500–0x0051251B`; `ResurrectNameQueryCallback` `0x00515900–0x00515948`; `Script_ResurrectGetOfferer` `0x00515950–0x005159B5`; `Script_ResurrectHasSickness` `0x005159C0–0x005159FA`; `Script_ResurrectHasTimer` `0x00515A00–0x00515A43`; `Script_AcceptResurrect` `0x0051AAC0–0x0051AAEB`; `Script_DeclineResurrect` `0x0051AAF0–0x0051AB1B`; `Script_HearthAndResurrectFromArea` `0x0054C7A0–0x0054C808`; `Script_CanHearthAndResurrectFromArea` `0x0054C810–0x0054C870`; `CGPlayer_C__ReceiveResurrectRequest` `0x006CDE20–0x006CDE4C`; `CGPlayer_C__AcceptResurrectRequest` `0x006D1D30–0x006D1DD7`; `ResurrectNameQueryCallback` `0x006DBC60–0x006DBCF4`; `OnResurrectRequest` `0x006DBD00–0x006DBDED`; `OnUnitPreResurrect` `0x00716D80–0x00716DAC`; `CGUnit_C__CheckSelfResurrect` `0x00727860–0x0072799A` | `OnResurrectRequest` is registered `0x015B` reader. `CGPlayer_C__AcceptResurrectRequest` is the `0x015C` serializer; `Script_AcceptResurrect` and `Script_DeclineResurrect` call it with status 1 and 0. Name-query callbacks and offerer getter are local query/UI paths. Sickness/timer functions inspect stored raw octets. Hearth sender emits distinct `0x049C`; its `Can...` sibling is a local predicate. `CGPlayer_C__ReceiveResurrectRequest` calls the local UI wrapper, not a packet reader. `OnUnitPreResurrect` is separate `0x0494` packed-GUID reader. `CGUnit_C__CheckSelfResurrect` examines local unit/spell state; no `0x015B`/`0x015C` endpoint. |
| `0x01D2`, `0x0269` | `CGGameUI__SetCorpseReclaimDelay` `0x00513A80–0x00513AC8` | Client handler for distinct server delay notification `0x0269`; it does not serialize client reclaim request `0x01D2`. |
| `0x01E5` | `Script_UnitIsGhost` `0x0060F580–0x0060F675`; `Script_UnitIsDeadOrGhost` `0x0060F680–0x0060F783`; `CGPlayer_C__IsDeadOrGhost` `0x006DAC10–0x006DAC36`; `CGPlayer_C__UpdateGhostStatus` `0x006DF710–0x006DF795` | Local predicates/status updates only; no handler registration or `ClientServices::Send` path. Six immediate hits are separately classified above. |
| `0x0494` | `OnUnitPreResurrect` `0x00716D80–0x00716DAC` | Exact registered receive path; reads packed GUID via `0x0076DC20`. |
| `0x049C` | `Script_HearthAndResurrectFromArea` `0x0054C7A0–0x0054C808`; `Script_CanHearthAndResurrectFromArea` `0x0054C810–0x0054C870` | First sends opcode `0x049C` only; second checks local eligibility and does not send. Neither is a `0x015B`/`0x015C` path. |
| Other SPEC-029 opcode queries | No function-name overlap for `0x021C`, `0x0222`, `0x0252`, `0x02B3`, `0x0378`, or `0x037A`. | Endpoints traced through literal, handler-registration, dispatch-table, and send-call evidence above. |

## Exhaustive native literal and endpoint review

The retained `opcode-literal-crossrefs.tsv` contains 141 immediate hits across
these 13 opcodes. Every hit is assigned below; addresses grouped under a reason
share the same reviewed instruction/call role. Endpoint columns may also cite
non-immediate handler/branch addresses as route locators; those locators are not
included in the literal-hit counts. Native handler registration,
`ClientServices::Send` call-site candidates, and indirect dispatch tables were
reviewed separately because table-driven endpoints need not contain an opcode
immediate in the body reader.

| Opcode | Endpoint/dispatch hits | All remaining immediate hits and disambiguation |
| --- | --- | --- |
| `0x015B` | Receiver registration `0x006E86B1`; unregister `0x006CE630`. Registered body is `OnResurrectRequest` `0x006DBD00`. | `0x005D3072` FrameScript event selector; `0x00633F40` static-DB key; `0x006CF07C`, `0x006CF1D2` client result/error display selectors; `0x00921D18` diagnostic/assert selector. |
| `0x015C` | Outgoing response serializer `0x006D1D4A` writes opcode and is sent through `0x006B0B50`. | `0x00439725`, `0x004397F5` local structure allocation size; `0x004605E7`, `0x004607A8`, `0x00460B00`, `0x00460BD8` SFile buffer-size arguments; `0x0046FD72`, `0x0093797A` assertion/diagnostic arguments; `0x0054C2E3`, `0x007B15D3`, `0x009A83E3` stack-frame sizes; `0x005CF2D6`, `0x006CF099` UI error selectors; `0x005D3082` FrameScript selector; `0x00633F51` static-DB key; `0x00704979`, `0x0099A069` object/array offsets; `0x008BEB35`, `0x008BEB3B` element-stride multipliers. |
| `0x01D2` | Opcode literal at `0x0051B830` in outgoing reclaim serializer `Script_RetrieveCorpse` `0x0051B800`; it writes opcode and full GUID before `ClientServices::Send`. | `0x0052E0D1`, `0x0052E32E`, `0x00712336`, `0x0080328B`, `0x0090F4A3` error/script-event selectors; `0x00634727` static-DB key; `0x0071DB9A`, `0x0071DDBC`, `0x0071DE26` local value-range comparisons; `0x0071DFC3` non-transport helper argument; `0x0071E2C9` bit mask; `0x00724199`, `0x0073AFB3` local object/animation values. |
| `0x01E5` | None. | All six hits, each reviewed individually, are listed in the bounded catalog-only table above. |
| `0x021C` | Outgoing `CGPlayer_C__TalkToSpiritHealer` `0x006DB116`; serializer writes opcode and GUID before send. | `0x004FE333`, `0x00515A93`, `0x00539D73`, `0x0062E678` stack-frame sizes; `0x005A425E`, `0x005A73F1`, `0x006D9700` script/error event selectors; `0x005E122B`, `0x005E6B8A`, `0x006D7EE1`, `0x006D809F`, `0x0070F60F` loop/array-bound comparisons; `0x00614228`, `0x0061435A` script-event registration IDs; `0x006CCA6B` internal event value; `0x006E0E10` object offset; `0x006E4643`, `0x006E4857`, `0x006E52F5`, `0x006E5AAF` local handler-array initialization/iteration bounds. |
| `0x0222` | Receiver registration `0x006E8ABF`; unregister `0x006CE888`; indirect `OnPlayerEvent` route is recorded in row table above. | `0x00504DF9`, `0x00592A57`, `0x006B984A` FrameScript/error event selectors; `0x006CCDE2` client error/display selector. |
| `0x0252` | Receiver registration `0x006E8BA2`; unregister `0x006CE90D`; registered handler `0x006CE470` performs no body read. | `0x00589212` client error/display selector; `0x005D57DE`, `0x006E3038` FrameScript/error event selectors. |
| `0x0269` | Shared dispatcher registration `0x0052B579`; unregister `0x005293F7`; indirect branch `0x005267D8` route is recorded in row table above. | `0x004362D8` SFile allocator tag; `0x00521A55` error/display selector; `0x00537D9C` compares an internal result and maps it to display code `0x02D5`; `0x005B2416`, `0x005B24AE`, `0x005B250E`, `0x005B3268`, `0x005B32D3`, `0x005B344F` FrameScript diagnostic/event selectors. |
| `0x02B3` | `Script_UseSoulstone` `0x0051AE18` writes opcode only and sends. | `0x004317C6` SFile hash-table allocation tag; `0x005390C8` script/UI event selector. |
| `0x0378` | Receiver registration `0x006E8CEE`; unregister `0x006CE9CE`; direct `OnPlayerEvent` compare at `0x006E393D` selects branch `0x006E3DCA`. | `0x00468616`, `0x00631DC4`, `0x00631F2B`, `0x00632E64`, `0x008C6D44`, `0x008CBB7E` generic allocator arguments; `0x004F8C21`, `0x006BED32`, `0x006C5779`, `0x006FE5EC`, `0x00745003`, `0x00789286`, `0x00789976`, `0x007991C4`, `0x007B2E49`, `0x009AB19C`, `0x009ACA0D` renderer/object-table offsets; `0x005D9C50`, `0x005D9E0A`, `0x006864F5`, `0x00686896`, `0x006A6D61`, `0x006E51F5`, `0x006E59C3`, `0x007E9185`, `0x007E9485`, `0x007E9795` local arrays/loop bounds; `0x006B7DD3` stack-frame size. |
| `0x037A` | Receiver registration `0x006E8D02`; unregister `0x006CE9D8`; direct `OnPlayerEvent` subtraction at `0x006E3E80` selects no-read branch `0x006E3F08`. | `0x00700F9E` local missile/area-effect numeric argument; `0x008F5EBF` diagnostic/assert selector. |
| `0x0494` | Receiver registration `0x00742A17`; unregister `0x007430A2`. Registered body `OnUnitPreResurrect` `0x00716D80` is route evidence, not an immediate-hit address. | `0x004B58D4`, `0x004B5C51`, `0x004B7BDE`, `0x004B8093`, `0x0084AF4E` BLP texture/resource paths; `0x0055F1B3` local stack-frame size. |
| `0x049C` | `Script_HearthAndResurrectFromArea` `0x0054C7A9` writes opcode only and sends through `0x006B0B50`. | `0x00412B10` local frame/offset adjustment; `0x007EA753` non-transport resource/helper argument; `0x00962F36` text-buffer growth path. |

The immediate-hit counts by opcode are `015B:7`, `015C:20`, `01D2:14`, `01E5:6`,
`021C:21`, `0222:6`, `0252:5`, `0269:11`, `02B3:3`, `0378:31`, `037A:5`,
`0494:8`, `049C:4` (141 total). Query outputs and the exact PE-bound index
remain in the ignored native cache; this table records reviewed classifications,
not raw query output. Search misses alone were not used to establish any
endpoint or catalog-only disposition.

## Contract limits and fixture evidence

Native handler reads establish fields/prefixes, not network boundaries or
native EOF policy. Complete-body codecs reject trailing bytes by local
architecture contract. `SMSG_RESURRECT_REQUEST` admits exactly its native
field sequence (15-byte minimum for empty name); the conditional four-byte AC
`NO_RES_TIMER` extension is excluded because native reader does not consume it.
Its source bytes remain under `unresolved/`, and the named regression rejects
that suffix under the canonical complete-body API without claiming native
trailing-byte rejection. `0x037A`'s empty-body codec describes admitted fields;
strict zero-byte decoding is local policy, not native unread-suffix behavior.
`0x0252` has no codec: its registered native no-read route and missing applicable
writer do not establish an empty body or EOF boundary.

Independent local byte fixtures, provenance, exact IDs, named regressions,
and test coverage are indexed in [the fixture README](README.md). No test
consults reference checkouts or external executables. Fuzz infrastructure and
client execution/capture evidence remain unavailable; arbitrary-input property
tests do not claim fuzz assurance.
