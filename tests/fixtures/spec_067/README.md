# SPEC-067 UMSG and catalog-boundary evidence

This dossier records the reviewed bounded evidence for the four UMSG candidate
slots. No message body, direction, packet fixture, or native runtime-catalog
membership is admitted. Each row is **not an evidenced build-12340 client wire
message within the reviewed endpoint paths**; the source catalog slot is retained
as reviewed catalog-only/nonblocking. Evidence does not establish whether a slot
is internal or reserved, universal non-use, or absence of traffic.

## Pins and scope

- Original client: unmodified WoW 3.3.5a Windows x86 build 12340; cached PE
  SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- Cached `.text` disassembly: LLVM `llvm-objdump` 18.1.3; SHA-256
  `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages matrizaev fork: `c649e09477528a36472f8c05baff60c0fc7db4d6`.

All three reference checkout HEADs matched these pins. The client identity was
verified against `.upstream/native-12340/SHA256SUMS`. No client execution, new
disassembly, initialized-data extraction, packet capture, or wire fixture was
used. Static paths establish only bounded reviewed code behavior, not packet
boundaries or EOF policy.

## Row disposition and reference comparison

| Opcode | Canonical name | Native candidate review | wowdecomp | AzerothCore | wow_messages | Disposition |
| --- | --- | --- | --- | --- | --- | --- |
| `0x0080` | `UMSG_UPDATE_GROUP_MEMBERS` | No target registration or sender was established in reviewed paths; 791 raw numeric hits are mixed arithmetic, constants, and other uses. | `WoW/Source/Net/Types.h:136` is enum metadata; no matching message-specific body reader/writer or handler path found. | `Opcodes.h:158`, `Opcodes.cpp:259`; `STATUS_NEVER`, `PROCESS_INPLACE`, `Handle_NULL`; no game-source body reader/writer found. | No exact UMSG name, opcode assignment, body declaration/codec, or message-specific test. Related group bodies are separately named. | Reviewed catalog-only / nonblocking; no direction/body admitted. |
| `0x0094` | `UMSG_UPDATE_GUILD` | No target registration or sender established. Eight function-name overlaps are UI/cache/callback functions, not target routing; raw hits are non-opcode uses. | `WoW/Source/Net/Types.h:156` is enum metadata; no matching body path found. | `Opcodes.h:178`, `Opcodes.cpp:279`; `STATUS_NEVER`, `PROCESS_INPLACE`, `Handle_NULL`; no game-source body reader/writer found. | No exact UMSG name, opcode assignment, body declaration/codec, or message-specific test. Guild message bodies are separately named. | Reviewed catalog-only / nonblocking; no direction/body admitted. |
| `0x02C0` | `UMSG_DELETE_GUILD_CHARTER` | No target registration or sender established. Four sender candidates and 16 handler correlations were reviewed and route elsewhere; the lone push is a Battle.net callback argument. | `WoW/Source/Net/Types.h:712` is enum metadata; no matching body path found. | `Opcodes.h:734`, `Opcodes.cpp:835`; `STATUS_NEVER`, `PROCESS_INPLACE`, `Handle_NULL`; no game-source body reader/writer found. | No exact UMSG name, opcode assignment, body declaration/codec, or message-specific test. Petition messages are distinct rows. | Reviewed catalog-only / nonblocking; no direction/body admitted. |
| `0x04FE` | `UMSG_UPDATE_GROUP_INFO` | No target registration or sender established. Six name overlaps are LFG/UI/render helpers, not packet routes; no raw literal hit. | `WoW/Source/Net/Types.h:1286` is enum metadata; no matching body path found. | `Opcodes.h:1308`, `Opcodes.cpp:1409`; `STATUS_NEVER`, `PROCESS_INPLACE`, `Handle_NULL`; no game-source body reader/writer found. | No exact UMSG name, opcode assignment, body declaration/codec, or message-specific test. Group bodies are separately named. | Reviewed catalog-only / nonblocking; no direction/body admitted. |

The no-op AzerothCore registrations are not evidence of an empty body or native
validity. UMSG spelling does not establish either direction. The wow_messages
absence is corroboration only; it is not used alone to classify a row.

### wow_messages census

At the pinned revision, whole-checkout exact-name searches found no occurrence
of any of the four UMSG names. The source census covered:

- Opcode metadata: `wow_world_messages/src/world/wrath/opcodes.rs` and
  `wow_world_messages/src/helper/wrath/opcode_to_name.rs`.
- Declarations: `wow_message_parser/wowm/world/**/*.wowm`.
- Wrath generated readers/writers/size helpers:
  `wow_world_messages/src/world/wrath/**/*.rs`.
- Tests: `wow_message_parser/tests/**`, embedded test cases in world `.wowm`
  declarations, and `wow_world_messages/src/util/functions/wrath/tests.rs`.
  There is no `wow_world_messages/tests/` directory.

Per-row candidate paths and disambiguations:

- `0x0080`: group-list and party-member-stat declarations/codecs are separate
  messages. Other `0x0080` values in gameobject/social declarations and
  Wireshark enum fixtures are a vehicle flag, DND flag, or spell-target flag,
  not opcode metadata.
- `0x0094`: guild-info/roster/command/event declarations/codecs are separate
  messages. Numeric `0x94` in `world/common.wowm` is enum values
  `REPUTATION`/`PLAY_TIME`; example payload bytes are not opcode entries.
- `0x02C0`: petition declarations/codecs have their own opcode assignments;
  no body path associates them with this value.
- `0x04FE`: group-list and party-member-stat declarations/codecs are separate
  messages; no body path associates them with this value.

Exact-name search and opcode-assignment searches are reproducible from
`.upstream/wow_messages/`:

```sh
rg -n -F -e UMSG_UPDATE_GROUP_MEMBERS -e UMSG_UPDATE_GUILD \
  -e UMSG_DELETE_GUILD_CHARTER -e UMSG_UPDATE_GROUP_INFO .
rg -n -i '(cmsg|smsg|msg).*0x0*(80|94|2c0|4fe)' \
  wow_message_parser/wowm/world
rg -n -i '0x0*(80|94|2c0|4fe).*=>' \
  wow_world_messages/src/world/wrath/opcodes.rs \
  wow_world_messages/src/helper/wrath/opcode_to_name.rs
```

No-match results are expected. Raw numeric occurrences outside opcode
assignments require contextual classification and are not promoted to message
metadata. No message-specific test case or independent packet bytes were found.

## Bounded native endpoint review

The reviewed native census covers 597 direct calls to
`ClientServices::SetMessageHandler` (`0x006B0B80`): 589 static opcode/handler
pairs and eight initially unresolved operands. Those eight callsites were
traced and resolved to other opcode values (`0x0099`, `0x02CB`, `0x0360`,
`0x0436`, `0x0209`, `0x0120`, `0x024E`, `0x02E6`). None is a target UMSG.
The additional 15 direct calls to `NetClient::SetMessageHandler`
(`0x00631FA0`) include the wrapper call and 14 other calls: 11 in
`RealmConnection` construction (`0x00465160`–`0x004651FF`, values `0x01EC`,
`0x01EE`, `0x02EF`, `0x003B`, `0x003A`, `0x0041`, `0x004D`, `0x004F`,
`0x004C`, `0x003C`, `0x04AB`) and three in `ClntObjMgrInitialize` (calls at
`0x004D7708`, `0x004D7725`, `0x004D7742`, values `0x00A9`, `0x01F6`,
`0x00AA`). Their reviewed values exclude all four targets.

`NetClient::HandleData` (`0x00632460`) routes parsed packets to
`NetClient::ProcessMessage` (`0x00631FE0`), which reads a u16 message ID, checks
it against `NUM_MSG_TYPES` (`0x051F`), and calls only a non-null indexed handler.
If no handler is installed, it resets the datastore and returns; no generic
body parser/fallback receiver appears in this reviewed path. The four candidate
IDs are table-range values but were not registered in either reviewed setter
path. This does not exclude unreviewed indirect/dynamic installation paths.

The 462 direct `ClientServices::Send2` callsites route through the current
connection to `NetClient::Send` (`0x00632B50`). Correlated row-specific sender
leads were traced to their opcode writes and are other named opcodes. The
alternate `ClientServices::SendPacket` path has eight callsites: six in
`Client_Console.cpp`, one in `Ui/BarberShop.cpp`, and one in
`Ui/DanceStudio.cpp`. Their opcode writes are `CMSG_TELEPORT_TO_UNIT`, the two
`TeleportCheat` arms `CMSG_MOVE_CHARM_PORT_CHEAT`/`MSG_MOVE_TELEPORT_CHEAT`,
`CMSG_WORLD_TELEPORT`, `CMSG_MOVE_SET_RAW_POSITION`, `CMSG_SHOWING_HELM`,
`CMSG_SHOWING_CLOAK`, `CMSG_ALTER_APPEARANCE`, and `CMSG_PLAY_DANCE`; none is a
target. The 16 direct `NetClient::Send` callsites were also accounted for;
remaining producers are auth continuation, character enumeration/login,
redirect failure, ping, suspend/resume-held-message handling, character
create/logout/delete, and bug-report submission. They send other named opcodes;
held messages retain previously prepared bytes.
`NetClient::Send` forwards the prepared datastore and does not choose an opcode.

Material literal/name candidates were adjudicated as follows:

- `0x0080`: focused protocol-context index has zero hits; raw cross-reference
  has 791 hits (321 arithmetic, 299 push, 86 compare, 82 move, 3 other). Six
  indexed senders are `SetCurrentActiveDisplayChannel`
  (`CMSG_SET_CHANNEL_WATCH`), `CGChat::AddChatMessage`
  (`CMSG_CHAT_REPORT_FILTERED`), `CGGuildBankInfo::SwapItems`
  (`CMSG_GUILD_BANK_SWAP_ITEMS`), public/officer guild-note scripts
  (`CMSG_GUILD_SET_PUBLIC_NOTE`/`CMSG_GUILD_SET_OFFICER_NOTE`), and
  `FriendList::SendWho` (`CMSG_WHO`). The 12
  literal-bearing handler correlations register `0x009B`, `0x03D5`, `0x03F0`,
  `0x03F1`, `0x03F2`, `0x04BC`, `0x0124`, `0x039E`, `0x03DA`, `0x043D`,
  `0x0215`, and `0x0049`. `CGChat::OnChannelNotify` pushes 128-byte string
  capacities while registered for `0x0099`. `Packet_SMSG_GUILD_ROSTER` hits at
  `0x005CC8B4`, `0x005CC8D2`, `0x005CC8EC`, and `0x005CC909` are string
  capacities in a wowdecomp-named path whose native direct route is not
  established. The native `SMSG_CHAT` (`0x0096`) handler at `0x0050EBA0`
  delegates to `CGChat::ChatMessageReceived` (`0x0050BE70`); wowdecomp
  identifies a `0x80` there as `channelName[128]`/`GetString` capacity. This is
  source context, not evidence for a UMSG route or body. Do not treat
  numeric/string collisions as a UMSG body.
- `0x0094`: 94 raw hits (49 arithmetic, 24 push, 14 move, 4 compare, 3 other),
  zero focused hits, eight name overlaps, and no target handler registration.
  Literal-bearing registered handlers route `0x009B`, `0x03F1`,
  `0x0196`–`0x0199`, `0x046F`, and `0x03DA`, not `0x0094`. The overlaps are `CGChat__UpdateGuildStatus` (`0x00507D30`),
  `CGGuildBankInfo__UpdateTabInfo` (`0x005A4220`),
  `CGGuildBankInfo__SetTextUpdate` (`0x005A4310`),
  `CGGuildInfo__UpdateRoster` (`0x005CA0F0`),
  `DBCache__GuildStats_C__VerifyAndUpdateVersion` (`0x0066FBE0`),
  `GuildRankUpdateHandler` (`0x006D1AE0`), `GuildUpdateHandler`
  (`0x006E1B40`), and `OnUpdateGuildTimeStamp` (`0x006E1C60`). Reviewed uses
  include `CGChat::OnChannelsUpdated` adding `0x94` at `0x00505D61` to address
  `ChatChannel::m_zoneChannelID` at structure offset `0x94`; DBC row-size checks
  at `0x0063A571`/`0x0063A578` (ChatChannels and CharTitles are 148-byte
  on-disk rows; ItemSetRec has 148-byte in-memory stride but 212-byte on-disk
  row); quest paths at `0x005DE9CD`, `0x006CDA01`, `0x006CDB16`,
  `0x006D812F` pass decimal 148 to UI error handling (`ERR_QUEST_FAILED_S`);
  unit callbacks at `0x0072CE61`, `0x0072CF18`, `0x0072D034` pass 148 to
  `Script_SendUnitSignal` (`SCRIPT_EVENT_UNIT_CLASSIFICATION_CHANGED`). Stack
  hits in `OnUserListRemove`, `OnChannelList`, and other callbacks are frame
  sizes, not opcode writes.
- `0x02C0`: 14 raw hits (11 arithmetic, 2 move, 1 push), zero focused/name
  overlap and no target registration. Four sender candidates are `CGPetInfo::SetAction`,
  `CGPlayer_C::ChangeStandState`, `CGPlayer_C` construction, and
  `Spell_C_CancelSpell`; they write other opcodes. The 16 handler correlations
  route `0x0367`, `0x0368`, `0x0369`, `0x0365`, `0x0398`, `0x0361`, `0x0363`,
  `0x02BB`, `0x0364`, `0x036D`, `0x036F`, `0x0372`, `0x01FF`, `0x0200`,
  `0x0293`, and `0x0139`. `CGLookingForGroup::OnLFGMessage` adds `0x2C0` at
  `0x0055C2EC`/`0x0055C5F2` to a boolean result to select UI errors
  `ERR_LFG_JOINED_QUEUE` (`0x02C0`) or `ERR_LFG_JOINED_LIST` (`0x02C1`); its
  registrations use other LFG opcodes. `CGPlayer_C::SetActiveMirrorHandlers`/
  `UnsetActiveMirrorHandlers` load `0x2C0` at `0x006E51C5`/`0x006E599F` as the
  start of an `ID_PLAYER` object-field-offset range (`0x2C0..0x378`, step 8),
  not network message IDs. `0x0053B09B` is a scalar argument in
  `BattlenetUI::OnlinePresenceChangedCB`, not an opcode write.
- `0x04FE`: zero raw/focused hits; six name overlaps are
  `CGLookingForGroup__GetLFGRoleUpdateSlot` (`0x00554690`),
  `CGLookingForGroup__UpdateLFDEntries` (`0x00558350`),
  `CGLookingForGroup__UpdateLFREntries` (`0x00558520`),
  `CGTalentGroup_C__UpdateTabs` (`0x005C9960`),
  `CMapObjDefGroup__UpdateLights` (`0x007B4090`), and
  `CMapObjDefGroup__Update` (`0x007B40F0`). These are LFG, talent UI, and
  rendering helpers, not packet routes. The native LFG handler registrations
  use other opcodes.

The all-literal cross-reference is exhaustive for indexed immediate references,
but hit count or absence is not endpoint proof. The 791 `0x0080` immediates
were not each individually assigned a protocol meaning. The review is bounded
to cached direct-call paths, targeted literal/opcode contexts, handler
registrations, and the cited function/source contexts. It does not rule out
opcodes synthesized from unreviewed data, opaque caller-prepared datastores,
dynamically installed handlers, unusual indirect paths, or traffic. Do not
claim universal non-use, no traffic, or internal-versus-reserved origin.

## Reproducible cached reports

Eight reports were regenerated from the identity-verified cached PE and existing
indexes/disassembly. No new disassembly or client execution occurred. Commands
from repository root:

```sh
mkdir -p .upstream/native-12340/spec-067
for opcode in 0x0080 0x0094 0x02C0 0x04FE; do
  tag=${opcode#0x}
  python3 .upstream/native-12340/extract-message-evidence.py "$opcode" --max-refs 1000 > ".upstream/native-12340/spec-067/${tag}-focused.txt"
  python3 .upstream/native-12340/extract-message-evidence.py "$opcode" --all-literals --max-refs 1000 > ".upstream/native-12340/spec-067/${tag}-all-literals.txt"
done
(cd .upstream/native-12340 && sha256sum spec-067/*.txt > spec-067/SHA256SUMS)
(cd .upstream/native-12340 && sha256sum -c spec-067/SHA256SUMS)
```

| Cached report | Bytes | SHA-256 |
| --- | ---: | --- |
| [`0080-focused.txt`](../../../.upstream/native-12340/spec-067/0080-focused.txt) | 443 | `b245d861cab96a859652659e1903d60a54473a75b86019e29ac78e80cb0022b2` |
| [`0080-all-literals.txt`](../../../.upstream/native-12340/spec-067/0080-all-literals.txt) | 84,275 | `655d5bec13de2489ac82a90f366da511da04562b0530c8e4e3aafecdb14c0013` |
| [`0094-focused.txt`](../../../.upstream/native-12340/spec-067/0094-focused.txt) | 1,116 | `8bdcdcfe6cc3ca48b17ccf02cd5f6cb7e233c995e029e3fd9c8cd4ab2045410e` |
| [`0094-all-literals.txt`](../../../.upstream/native-12340/spec-067/0094-all-literals.txt) | 11,373 | `a539f1ca5686837baab4c47c9379fbe501014872fc1bef51c65db693f316b1b8` |
| [`02C0-focused.txt`](../../../.upstream/native-12340/spec-067/02C0-focused.txt) | 443 | `067507424433afb1e667376a4da4184988aaaa0b2368b5d7bcce2935cbb3b139` |
| [`02C0-all-literals.txt`](../../../.upstream/native-12340/spec-067/02C0-all-literals.txt) | 2,668 | `f50b868f5dc1c5a0b5d6e395913d1300391e53683e3837127dcd0a0c64267b4e` |
| [`04FE-focused.txt`](../../../.upstream/native-12340/spec-067/04FE-focused.txt) | 1,006 | `68a993735b64197ebd89b07eea05e2c27148e4f54f33281b208a3bcdc39f1cd0` |
| [`04FE-all-literals.txt`](../../../.upstream/native-12340/spec-067/04FE-all-literals.txt) | 1,004 | `1778c3f4a46101ef600ea4a9b9a041ad120bccd708a9a39e5ad8a95f5b65af84` |

The approved implementation plan's frozen 64-character digest for
`04FE-all-literals.txt` matches the 1,004-byte report and its verified per-spec
checksum. The ignored `.upstream/native-12340/README.md` and `manifest.json`
describe image identity, tool, output paths, hashes, reproducer, and
static-evidence limits. Per-report and aggregate cache checksums were verified
after updates.
These reports are search aids, not proof by themselves; tracked reviewed
instructions/control flow and the source adjudications above govern the bounded
disposition.

## Runtime/catalog boundary notes

All four source catalog names and numeric slots remain visible in the hand-
maintained candidate catalog with unresolved C→S and S→C claims and
`Unimplemented` codec status. This metadata is not a claim of native runtime
membership and does not create a typed message or dispatch entry. `NULL_OPCODE`,
`NUM_MSG_TYPES`, and AzerothCore `TC9_*` extension labels remain source-only;
`0x051F`/`0x0520` are not added to build-12340 runtime metadata. Preserve the
native-reviewed login `CMD_SURVEY_RESULT` opcode `0x04` and its SPEC-003 evidence;
it is unrelated to world opcode `0x04FE`.

No packet-byte fixture is claimed or added for any SPEC-067 row. `tests/spec_010.rs` checks the four fixture rows are `ReviewedCatalogOnly`;
`tests/spec_067.rs` asserts public metadata and both typed resolver failures,
including raw opcode, canonical name, and direction. These are catalog/resolver
checks only. Structural audit of `src/world/opcode/mod.rs` confirms resolver
APIs are not typed payload dispatch; `src/world/framing/mod.rs` owns raw opcodes
and frame/payload boundaries; `src/world/messages/mod.rs` declares payload
families but no general opcode-to-typed-world-message dispatcher. A source
search found dispatch references only in catalog resolvers and message-specific
nested payload selectors, not a top-level world-message dispatcher. SPEC-067
adds no message variants or dispatch entries. No packet-byte fixture is claimed
or added.

## Verification and inventory reconciliation

The repository contains 1,787 tracked `.hex` files: 1,761 outside SPEC-048 and
26 in SPEC-048, across 62 fixture-bearing specs. There are 67 direct `spec_*`
fixture directories after adding this dossier. The prior inventory arithmetic
under-counted one existing tracked literal; `tests/fixtures/README.md` now
records measured counts. SPEC-067 adds no `.hex` file.

Verified source checkout revisions and native cache checksums match the pins
above. Focused tests passed: `cargo test --test spec_067` (1),
`cargo test --test spec_010` (23), `cargo test --test spec_003` (14), and
`cargo test --test architecture` (14). The full local gates passed:
`cargo +nightly fmt --all --check`,
`cargo clippy --all-targets --all-features -- -D warnings`,
`cargo test --all-features`, and `make check`. No new warnings were reported.
No decoder/compression surface was added, so no new fuzz smoke run applies.
Hosted CI was not run.
