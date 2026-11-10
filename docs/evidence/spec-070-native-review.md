# SPEC-070 native build-12340 review

## Status and scope

This dossier records native evidence for SPEC-070's 75 new message codecs. It is
not a packet capture or claim of full build-12340 compatibility, packet-boundary
behavior, or strict trailing-byte policy. The identity-checked cache survey covers all 75 rows;
manual instruction-level layout review below covers eight SPEC-050 reputation
messages, `CMSG_BUY_ITEM_IN_SLOT`, `CMSG_CANCEL_CAST`, `CMSG_LOOT`,
`CMSG_LOOT_RELEASE`, `CMSG_SPLIT_ITEM`, `CMSG_DESTROYITEM`,
`CMSG_AUTOSTORE_LOOT_ITEM`, `CMSG_AUTOEQUIP_ITEM`,
`CMSG_AUTOSTORE_BAG_ITEM`, `CMSG_SWAP_ITEM`, `CMSG_SWAP_INV_ITEM`,
`CMSG_REQUEST_ACCOUNT_DATA`, `CMSG_UPDATE_ACCOUNT_DATA`,
`SMSG_UPDATE_ACCOUNT_DATA`, `CMSG_AUTOEQUIP_ITEM_SLOT`,
`SMSG_LOOT_REMOVED`, `SMSG_LOOT_RELEASE_RESPONSE`, `SMSG_LOOT_RESPONSE`,
`CMSG_SET_SELECTION`, `CMSG_GOSSIP_HELLO`,
`CMSG_QUESTGIVER_STATUS_QUERY`, `CMSG_QUESTGIVER_HELLO`,
`CMSG_QUESTGIVER_QUERY_QUEST`, `CMSG_QUESTGIVER_ACCEPT_QUEST`,
`CMSG_QUESTGIVER_CHOOSE_REWARD`, `CMSG_QUESTGIVER_COMPLETE_QUEST`,
`CMSG_QUESTGIVER_REQUEST_REWARD`, `CMSG_QUEST_QUERY`,
`SMSG_QUESTUPDATE_COMPLETE`, `SMSG_QUESTUPDATE_ADD_KILL`, `SMSG_GOSSIP_COMPLETE`,
`SMSG_QUESTGIVER_STATUS`, `SMSG_QUESTGIVER_QUEST_LIST`,
`SMSG_QUESTGIVER_QUEST_DETAILS`, `SMSG_QUESTGIVER_OFFER_REWARD`,
`SMSG_QUESTGIVER_QUEST_COMPLETE`, `SMSG_CLEAR_TARGET`, `CMSG_LIST_INVENTORY`,
`SMSG_LIST_INVENTORY`,
`SMSG_ITEM_PUSH_RESULT`, `SMSG_INVENTORY_CHANGE_FAILURE`, `CMSG_BUYBACK_ITEM`,
`CMSG_BUY_ITEM`, `SMSG_BUY_ITEM`, `SMSG_BUY_FAILED`, `CMSG_SELL_ITEM`,
`SMSG_SELL_ITEM`,
`CMSG_REPAIR_ITEM`,
`SMSG_LOG_XPGAIN`,
`CMSG_READY_FOR_ACCOUNT_DATA_TIMES`, `SMSG_SPELL_FAILURE`,
`SMSG_SPELL_FAILED_OTHER`, `SMSG_CAST_FAILED`, `SMSG_SPELL_COOLDOWN`,
`SMSG_INITIAL_SPELLS`, `SMSG_LEVELUP_INFO`, `SMSG_SPELLNONMELEEDAMAGELOG`,
`SMSG_AURA_UPDATE_ALL`, `SMSG_QUEST_QUERY_RESPONSE`, `CMSG_CAST_SPELL`,
`SMSG_SPELL_START`, `SMSG_SPELL_GO`, `MSG_CHANNEL_START`, `MSG_CHANNEL_UPDATE`, and
SPEC-056 tutorial/account handlers. Instruction-level review also classifies all
99 retained endpoint paths, including alternate send branches and false-positive
opcode candidates, in sections below. Existing codec reuse remains outside this review.

Target: WoW 3.3.5a Windows x86 build 12340, PE SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Binana profile revision: `722143ab4d4d007e05ca7e40b5403ceabd7f2cbf`.
Source pins used for comparisons: AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32` and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

## Reproduction and retained artifacts

Run from repository root:

```sh
python3 .upstream/native-12340/cache-spec-070-evidence.py
python3 .upstream/native-12340/extract-spec-070-native-paths.py
sha256sum -c .upstream/native-12340/SHA256SUMS
```

The reproducer verifies cached client digest, reuses the complete cached LLVM
18.1.3 `.text` disassembly, registration map, Binana function symbols, focused
and exhaustive literal indexes, and send-callsite index. It does not execute the
client or redump the image. Outputs live in ignored
`.upstream/native-12340/spec-070/`:

- `native-endpoint-candidates.tsv`: one row for each of 75 new codec messages,
  with registered receiver, function-name candidates, focused/exhaustive opcode
  references and send-call candidates. Heuristic entries locate functions;
  they do not prove a body layout.
- `native-path-review-index.tsv` and `native-paths/`: 99 retained registered-
  handler/opcode-and-send candidate paths (36 symbol-bounded receivers, 57
  sender candidates, one separately retained unlabeled sender, four manually
  retained unlabeled receivers, and one manually resolved dynamic registration),
  helper-call traces, and full function windows. All 40 statically registered
  receiver rows are now retained; `SMSG_ACCOUNT_DATA_TIMES` is an additional
  dynamically registered path.
  These are path locators and operation inventories, not standalone wire proof.
  Tracked findings below classify generic dispatchers, false-positive opcode
  literals, and branch-specific layouts.
- `functions/`: full cached function windows for the manually reviewed faction
  paths, `CMSG_BUY_ITEM_IN_SLOT`, `CMSG_CANCEL_CAST`, `CMSG_LOOT`,
  `CMSG_LOOT_RELEASE`, `CMSG_SPLIT_ITEM`, `CMSG_DESTROYITEM`,
  `CMSG_AUTOSTORE_LOOT_ITEM`, `CMSG_AUTOEQUIP_ITEM`,
  `CMSG_AUTOSTORE_BAG_ITEM`, `CMSG_SWAP_ITEM`, `CMSG_SWAP_INV_ITEM`,
  `CMSG_REQUEST_ACCOUNT_DATA`, `CMSG_UPDATE_ACCOUNT_DATA`,
  `SMSG_UPDATE_ACCOUNT_DATA`, `CMSG_AUTOEQUIP_ITEM_SLOT`,
  `SMSG_LOOT_REMOVED`, `SMSG_LOOT_RELEASE_RESPONSE`, `SMSG_LOOT_RESPONSE`,
  `CMSG_SET_SELECTION`, `CMSG_GOSSIP_HELLO`,
  `CMSG_QUESTGIVER_STATUS_QUERY`, `CMSG_QUESTGIVER_HELLO`,
  `CMSG_QUESTGIVER_QUERY_QUEST`, `CMSG_QUESTGIVER_ACCEPT_QUEST`,
  `CMSG_QUESTGIVER_CHOOSE_REWARD`, `CMSG_QUESTGIVER_COMPLETE_QUEST`,
  `CMSG_QUESTGIVER_REQUEST_REWARD`, `CMSG_QUEST_QUERY`,
  `SMSG_QUESTUPDATE_COMPLETE`, `SMSG_QUESTUPDATE_ADD_KILL`, `SMSG_GOSSIP_COMPLETE`,
  `SMSG_QUESTGIVER_STATUS`, `SMSG_QUESTGIVER_QUEST_LIST`,
  `SMSG_QUESTGIVER_QUEST_DETAILS`, `SMSG_QUESTGIVER_OFFER_REWARD`,
  `SMSG_QUESTGIVER_QUEST_COMPLETE`, `SMSG_CLEAR_TARGET`, `CMSG_LIST_INVENTORY`,
  `SMSG_LIST_INVENTORY`,
  `SMSG_ITEM_PUSH_RESULT`, `SMSG_INVENTORY_CHANGE_FAILURE`, `CMSG_BUYBACK_ITEM`,
  `CMSG_BUY_ITEM`, `SMSG_BUY_ITEM`, `SMSG_BUY_FAILED`, `CMSG_SELL_ITEM`,
  `SMSG_SELL_ITEM`,
  `CMSG_REPAIR_ITEM`,
  `SMSG_LOG_XPGAIN`,
  `CMSG_READY_FOR_ACCOUNT_DATA_TIMES`, `SMSG_SPELL_FAILED_OTHER`,
  `SMSG_TUTORIAL_FLAGS`,
  `SMSG_ACCOUNT_DATA_TIMES`, `SMSG_UPDATE_ACCOUNT_DATA_COMPLETE`, and
  `SMSG_SPELL_FAILURE`, `SMSG_CAST_FAILED`, `SMSG_SPELL_COOLDOWN`,
  `SMSG_INITIAL_SPELLS`, `SMSG_LEVELUP_INFO`, `SMSG_SPELLNONMELEEDAMAGELOG`,
  `SMSG_AURA_UPDATE_ALL`, `SMSG_QUEST_QUERY_RESPONSE`, `CMSG_CAST_SPELL`,
  `SMSG_SPELL_START`, `SMSG_SPELL_GO`, `MSG_CHANNEL_START`, `MSG_CHANNEL_UPDATE`. The 0x01A3
  sender window is retained as unlabeled code at `0x006D2EA0..0x006D2F61`; the
  four handlers without symbol-index entries are retained at their exact
  registration targets. Do not promote guessed symbols.
- Additional retained spell/quest/aura helpers: `AuraData__Unpack`
  (`0x00716510`), `CGUnit_C__AddAuraSlot` (`0x0072F360`),
  `CGUnit_C__OnAuraUpdate` (`0x0072F5D0`), `QuestCache__Unpack`
  (`0x007F70E0`), `unlabeled_SMSG_SPELL_START_body` (`0x00806700`),
  `SendCast` (`0x0080AC90`), `OnSpellGo` (`0x0080E1B0`),
  `SpellPutCastTargets`/`SpellGetCastTargets`
  (`0x009AB8B0`/`0x009AB9C0`), and
  `CGUnit_C__BuildMovementUpdate` (`0x0071EF80`) and
  `CGUnit_C__MaybeEmbedMovementUpdate` (`0x0071F060`).
- `manifest.json`: target identity, source indexes, row count and limitations.

The endpoint survey found a registered receiver for 40/75 target values and
send-call candidates for 55/75. The path extractor retained 36 registered
receiver functions with symbol ranges and 57 filtered sender candidates plus
one separately retained unlabeled sender. The remaining rows are not declared absent:
static direct-handler indexing, symbols and literal dataflow have known
coverage limits. CMSG `0x01A3` was found in raw literals and instruction-reviewed
at `0x006D2EA0` despite lacking a symbol-index entry. Manual body-layout review
covers all 75 messages, and all 99 retained concrete receiver/sender endpoint
paths have now been instruction-reviewed or classified as non-message candidates.
Alternate valid send branches are recorded below. Initial review found no
unresolved material native conflict; implementation review later surfaced an
unresolved target-string width conflict affecting three SPEC-030 rows, recorded
below. That conflict pauses those rows only. Static evidence still does not
establish native packet boundaries, EOF or trailing-byte policy, packet-capture
behavior, or complete build-12340 compatibility.

## Reviewed spell and cancellation paths

The `CMSG_CANCEL_CAST` (`0x012F`) sender `Spell_C_CancelSpell`
(`0x00806200..0x0080638A`) writes the opcode selector, then a u8 at
`0x008062E6`, then a u32 at `0x008062F2`, and sends at `0x008062FB`.
`Spell_C_SpellFailed` (`0x00808200..0x00808B8E`) has a second matching send
path: u8 at `0x008082B1`, u32 at `0x008082C0`, send at `0x008082C9`. AzerothCore
`WorldSession::HandleCancelCastOpcode`, `SpellHandler.cpp:552–560`, consumes a
u8 counter then u32 spell ID. The pinned wow_messages declaration
`world/spell/cmsg_cancel_cast.wowm:1–5` omits the counter. Use raw u8 counter
plus u32 spell ID provisionally; no native EOF policy or independent Wrath
fixture is established. Track as ORACLE-030-CANCEL-CAST.

The registered `SMSG_SPELL_FAILED_OTHER` (`0x02A6`) handler is
`0x00806AD0..0x00806C28` (registration at `0x0081012E`; see the retained
native map). At `0x00806AE2` it calls `0x0076DC20`, which reads a packed-GUID
mask byte and then one byte for each set mask bit into a 64-bit GUID. The handler
then reads `u8` at `0x00806AF0`, `u32` at `0x00806AFB`, and `u8` at
`0x00806B06`. Thus its observed body order is packed caster GUID, cast-count
byte, spell ID word, result byte.

The `SMSG_CAST_FAILED` (`0x0130`) handler is
`0x00809AF0..0x00809C6B` (registration at `0x0081010E`). It reads u8 at
`0x00809B0E`, u32 at `0x00809B19`, and u8 at `0x00809B24`; when bytes remain,
it reads up to two further u32 values at `0x00809B40` and `0x00809B53`. No
second base u8 is read. AzerothCore `Spell::WriteCastResultInfo`,
`Spell.cpp:4551–4668`, writes cast count, spell ID, and result, followed only by
result-specific payload; its caller sizes the base packet as `1 + 4 + 1` at
`Spell.cpp:4671–4679`. Thus the 3.3.5 wow_messages `Bool multiple_casts` byte is not present. Native
handler reads up to two u32 tail words based on remaining bytes, not result code;
AzerothCore's result writer can omit zero-valued totem words. Preserve zero, one,
or two raw tail words independently of result. Strict 6/10/14-byte completion
and trailing-byte rejection are codec policy, not native EOF evidence. Track as
ORACLE-030-CAST-FAILED.

### Native fixed-width spell target string

`SpellPutCastTargets` (`0x009AB8B0..0x009AB9BF`) tests target-mask bit `0x2000`
and calls the writer at `0x009AB9A6..0x009AB9B4` with length `0x80` and source
address `target + 0x90`; callee `0x0047B1C0` writes the requested byte count and
does not scan for NUL. `SpellGetCastTargets`
(`0x009AB9C0..0x009ABABE`) tests the same bit and calls `0x0047B560` at
`0x009ABA9B..0x009ABAB2` with length `0x80`; that helper copies up to the
requested/available byte count and does not stop at NUL.

The native `SMSG_SPELL_START` receiver calls `SpellGetCastTargets` before its
optional power/rune/ammo words; `OnSpellGo` likewise reads targets before its
optional tails. Thus native wire contract uses 128 raw target bytes, with later
fields following that field. Complete codecs require all 128 bytes when the
STRING bit is present. The native code does not establish string contents,
NUL-termination, UTF-8, or zero padding, so retain bytes losslessly and infer
none of those constraints.

Pinned wow_messages and AzerothCore model this field as variable
NUL-terminated text (`Spell.cpp:126–223`); this lower-priority candidate is
rejected for build 12340. ORACLE-030-SPELL-TARGET-STRING-WIDTH is resolved for
implementation by the binding native-first hierarchy. This does not prove
runtime packet captures or full compatibility. Machine-code windows are retained
at `.upstream/native-12340/spec-070/functions/009AB8B0_SpellPutCastTargets_shared-target-writer.asm`
and `009AB9C0_SpellGetCastTargets_shared-target-reader.asm`; the generic helper
window is in the identity-verified cached disassembly.

The registered `SMSG_SPELL_COOLDOWN` (`0x0134`) handler is
`SpellCooldownHandler`, `0x00806DD0..0x00807057`. It reads a full u64 GUID
with `Get(u64)` at `0x00806DEB`, then raw u8 flags at `0x00806DF6`; it tests
flag bits `0x01` and `0x02` without consuming additional flag bytes. Its record
loop reads u32 spell ID and u32 cooldown at `0x00806E6A` and `0x00806E75` per
entry. This matches wow_messages `smsg_spell_cooldown.wowm:15–21` and
AzerothCore `Unit::BuildCooldownPacket`, `Unit.cpp:17035–17053`, which writes
full GUID, u8 flags, then repeated `(u32 spell ID, u32 cooldown)` pairs. Preserve
all flag bits; do not infer a native list cap from the handler's application
structures. Independent local fixtures `S031-0134-SC-EMPTY-READ` and
`S031-0134-SC-MULTI-READ` plus public test
`cooldown_empty_and_multiple_entries_match_independent_literals` are in
`tests/spec_031.rs`; they do not claim native capture behavior.

The distinct `SMSG_SPELL_FAILURE` (`0x0133`) handler is
`0x00809C70..0x00809E2B` (registration at `0x0081011E`). It calls the same
packed-GUID reader at `0x00809C82`, then reads u8 at `0x00809C90`, u32 at
`0x00809C9B`, and u8 at `0x00809CA6`. This agrees with wow_messages'
`world/spell/smsg_spell_failure.wowm:9–16` and the first packet emitted by
AzerothCore `Spell::SendInterrupted`; it remains a separate message/opcode from
`0x02A6`.

This directly conflicts with pinned wow_messages
`world/spell/smsg_spell_failed_other.wowm:1–6` (`Guid caster; Spell id;`). The
pinned AzerothCore `Spell::SendInterrupted`, `Spell.cpp:5176–5190`, writes
packed caster GUID, `u8(m_cast_count)`, `u32(m_spellInfo->Id)`, and `u8(result)`
for both `SMSG_SPELL_FAILURE` and `SMSG_SPELL_FAILED_OTHER`; its second packet
therefore agrees with the registered native receiver. Use the four-field native
shape for provisional `0x02A6`, and track the wow_messages declaration as
ORACLE-030. This does not establish native EOF/trailing-byte behavior. Add an
independent exact-byte regression when implementing the codec; no fixture or
local codec test is claimed here.

## Manually dismissed opcode-literal candidates

The retained index includes integer literals that do not select outbound packets.
The following candidate sites were traced to their immediate callees and branch
ends; they are not evidence for the named CMSG rows:

| Candidate row | Native site | Disposition |
| --- | --- | --- |
| `0x010A` `CMSG_AUTOEQUIP_ITEM` | `CGPlayer_C__AutoEquipCursorItem` send candidate `0x006DFC9E` | This separate send uses opcode `0x0268`; selected `0x010A` branch at `0x006DFE89` writes two u8 fields and sends at `0x006DFEB5`. |
| `0x010B` `CMSG_AUTOSTORE_BAG_ITEM` | `OnGuildEvent` `0x006D943F` | Literal is passed to `0x0081B530`; path does not construct a matching data store or call `ClientServices__Send`. Separate `CGPlayer_C__AutoStoreItemInBag` sender at `0x006DBB59..0x006DBB91` does send this opcode. |
| `0x010F` `CMSG_AUTOEQUIP_ITEM_SLOT` | `Script_PurchaseSlot` `0x0057BC2C`; `CGPlayer_C__SwapItems` `0x006DFB34`; `CGPlayer_C__AutoEquipItemToSlot` `0x006E010C` | `Script_PurchaseSlot` literal reaches `CGGameUI__DisplayError` (`0x005216F0`); its actual send uses opcode `0x01B9`. SwapItems literal reaches `FrameScript_SignalEvent` (`0x0081B530`); its sends use `0x010D` or `0x010C`. AutoEquipItemToSlot's `0x010F` at `0x006E010C` is also passed to `FrameScript_SignalEvent`, not packet construction; actual packet branch at `0x006E013E..0x006E016E` sends `0x010F` with u64 GUID and u8 slot. |
| `0x0125` `CMSG_SET_FACTION_ATWAR` | `CGQuestLog__Update` `0x005E6952`, `0x005E6CB4` | Both constants go to `0x00615020`, not the store/send path. The separately reviewed reputation sender is authoritative. |
| `0x0186` `CMSG_QUESTGIVER_QUERY_QUEST` | `CGGameUI__UpdateCorpseLocation` `0x00524A6D` | Literal reaches `0x0081B530`; this path's later store/send uses `0x0216`. Direct `CGPlayer_C__QueryQuest` sender at `0x006D4C19` is the matching opcode path. |
| `0x0189` `CMSG_QUESTGIVER_ACCEPT_QUEST` | `CGPartyInfo__AddMember` `0x0052D515` | Literal is an argument to `ClntObjMgrObjectPtr` (`0x004D4DB0`), not a packet send. Direct `CGPlayer_C__AcceptQuest` sender at `0x006D4CA9` sends the opcode. |
| `0x018C`, `0x018E`, `0x01A2` quest/vendor candidates | `CGAuctionHouse__OnAuctionCommandResult` `0x005A03C2`, `0x005A0321/0x005A0390`, `0x005A0190/0x005A02E2` | `0x018C` and `0x018E` literals reach `CGGameUI__DisplayError`; `0x01A2` reaches `0x0081B530`. The function's actual packet operations use other opcodes. Matching direct quest/vendor senders are separately retained. |
| `0x018E` `CMSG_QUESTGIVER_CHOOSE_REWARD` | `Script_PlaceAuctionBid` `0x0059DBB1` | Literal is passed to `CGGameUI__DisplayError`; the actual auction packet in this function is opcode `0x025A`. `CGPlayer_C__GetQuestReward` at `0x006D4E69` is the matching sender. |
| `0x013D` `CMSG_SET_SELECTION` | `CGGameUI__EnterWorld` additional send `0x0052848E` | This is a separate packet using opcode `0x03AF` (selected at `0x00528444`), not a second selection send; `CMSG_SET_SELECTION` is sent at `0x00528306`. |

These dispositions resolve retained false-positive opcode/send associations.
Together with message-specific findings below, they complete review of retained
endpoint candidates; they do not replace independent fixtures or prove packet
framing and complete-body EOF behavior.

## Reviewed loot request senders

`CMSG_LOOT` (`0x015D`) is sent from both `CGPlayer_C__LootCorpse`
(`0x006DAC40..0x006DAD8D`) and `CGPlayer_C__LootUnit`
(`0x006DAD90..0x006DAF5E`). Each stores the opcode selector, writes the target
GUID through `Put(u64)` (`0x006DAD30` and `0x006DAF01`), then calls
`ClientServices__Send` (`0x006DAD39` and `0x006DAF0D`). `CMSG_LOOT_RELEASE`
(`0x015F`) is sent by `CGGameUI__CloseLoot` (`0x00523640..0x005237D2`):
`Put(u64)` at `0x00523744`, send at `0x00523754`. `CGPlayer_C__OnLootResponse`
(`0x006D53B0..0x006D5827`) has two conditional release sends, selected at
`0x006D5432` and `0x006D562F`; each writes only the full GUID (`0x006D5460` or
`0x006D5659`) and sends (`0x006D546C` or `0x006D5665`). The inbound loot
response status byte is not part of either release body.

Both layouts match wow_messages `cmsg_loot.wowm:3–7` and
`cmsg_loot_release.wowm:3–7`, and AzerothCore `WorldSession::HandleLootOpcode`
and `HandleLootReleaseOpcode`, `LootHandler.cpp:287–323`, which each read a
full `ObjectGuid`. Body is one full u64 GUID in both directions; gameplay checks
in server handlers and client senders do not alter codec validity.

## Reviewed loot response handlers

`OnLootEvent` (`0x006D84F0..0x006D8645`) dispatches `SMSG_LOOT_RELEASE_RESPONSE`
(`0x0161`) at `0x006D8559` to `CGPlayer_C__OnLootReleaseResponse`
(`0x006D59E0..0x006D5A59`), which reads full u64 GUID at `0x006D59F3` and
u8 at `0x006D59FE`. AzerothCore `Player::SendLootRelease`,
`Player.cpp:7968–7972`, writes GUID then u8 value 1; wow_messages declares
`Guid + u8 unknown1`. Retain raw u8; client branches on zero/nonzero.

The same dispatcher routes `SMSG_LOOT_REMOVED` (`0x0162`) at `0x006D8567` to
`CGPlayer_C__OnLootRemoved` (`0x006D5860..0x006D58CE`), which reads one u8
slot via `Get(u8)` at `0x006D586D`. This matches wow_messages
`smsg_loot_removed.wowm:4–7` and AzerothCore `Player::SendNotifyLootItemRemoved`,
`Player.cpp:8394–8398`.

## Reviewed `SMSG_LOOT_RESPONSE`

`OnLootEvent` dispatches `SMSG_LOOT_RESPONSE` (`0x0160`) to
`CGPlayer_C__OnLootResponse` (`0x006D53B0..0x006D5827`). The receiver reads a
full u64 GUID at `0x006D53C4` and u8 loot method at `0x006D53CF`. For method
`ERROR` (zero), it reads one u8 error at `0x006D54AC` and enters error handling;
that path returns without reading gold, item count, or entries. For non-error
methods it reads u32 gold at `0x006D55D7`, u8 item count at `0x006D55E2`, then
for each item reads u8 slot, five u32 values (item ID, count, display ID,
random suffix, random property), and u8 slot type. Native clamps displayed item
count to 18 for its UI; this is not wire count validity.

Pinned AzerothCore `Player::SendLoot`, `Player.cpp:8362–8367`, writes GUID,
method, then `LootView`; `LootItem` writes five u32 values
(`LootMgr.cpp:963–971`), while `LootView` writes gold/count and entries
(`LootMgr.cpp:974–990, 1051–1228`). `Player::SendLootError`, `Player.cpp:8379–8385`,
writes exactly GUID + method + error (10 body bytes), no gold/count tail.
Pinned wow_messages `smsg_loot_response.wowm:131–142` declares gold/count/items
after its conditional error byte, even for `ERROR`. Native error handling does
not read those fields, and AC emits none. Track as ORACLE-036-LOOT-ERROR; use
branch layout `ERROR => error byte only`, otherwise gold/count/items. No packet
capture is claimed; retain an independent exact 10-byte error fixture when
implementing.

## Reviewed GUID query/selection senders

`CMSG_SET_SELECTION` (`0x013D`) has three observed send paths: `CGGameUI__SendTarget`
(`0x00518DC0..0x00518E36`) writes full u64 target GUID and sends at
`0x00518E07`; `CGGameUI__ClearTarget` (`0x005241B0..0x0052434D`) writes full
u64 at `0x00524305` and sends at `0x00524311`; `CGGameUI__EnterWorld`
(`0x00528010..0x005284D0`) writes full u64 at `0x005282FA` and sends at `0x00528306`.
Its separate send at `0x0052848E` uses opcode `0x03AF`, not a second
`CMSG_SET_SELECTION`. AzerothCore `HandleSetSelectionOpcode`,
`MiscHandler.cpp:534–537`, reads one `ObjectGuid`. This matches wow_messages
`cmsg_set_selection.wowm:2–6`.

`CMSG_GOSSIP_HELLO` (`0x017B`) sender `CGPlayer_C__TalkToGossip`
(`0x006D1E20..0x006D1E9A`) writes full u64 GUID at `0x006D1E5D` and sends at
`0x006D1E69`; AzerothCore `HandleGossipHelloOpcode`, `NPCHandler.cpp:139–142`,
reads one `ObjectGuid`. Pinned wow_messages declaration and
`cmsg_gossip_hello_vanilla_tbc_wrath.rs` codec both require an eight-byte
little-endian GUID. Independent literal `S041-017B-CS-GOSSIP-HELLO-FULL-GUID`
is covered by read/write/length/prefix/trailing tests in `tests/spec_041.rs`.

`CMSG_QUESTGIVER_STATUS_QUERY` (`0x0182`) sender
`CGPlayer_C__UpdateQuestStatus` (`0x006D5000..0x006D507A`) writes full u64 GUID
at `0x006D503D` and sends at `0x006D5049`; AzerothCore
`HandleQuestgiverStatusQueryOpcode`, `QuestHandler.cpp:36–39`, reads one
`ObjectGuid`. Matches wow_messages `cmsg_questgive_status_query.wowm:3–7`.

`CMSG_QUESTGIVER_HELLO` (`0x0184`) sender `CGPlayer_C__TalkToQuestUnit`
(`0x006D1EA0..0x006D1F1A`) writes full u64 GUID at `0x006D1EDD` and sends at
`0x006D1EE9`. A second conditional sender path is `CGQuestInfo__DeclineQuest`
(`0x0058CE00..0x0058CF32`): branch at `0x0058CECE` selects the opcode, writes
one full GUID at `0x0058CF06`, and sends at `0x0058CF12`. Both paths emit the
same one-u64 body. AzerothCore `HandleQuestgiverHelloOpcode`,
`QuestHandler.cpp:79–82`, reads one `ObjectGuid`. Matches wow_messages
`cmsg_questgiver_hello.wowm:3–7`.

`SMSG_GOSSIP_COMPLETE` (`0x017E`) receiver
`CGGossipInfo__OnGossipComplete` (`0x0058A840..0x0058A863`) performs no packet
body reads. AzerothCore `GossipMenu::SendCloseGossip`, `GossipDef.cpp:243–244`,
sends an empty body; wow_messages `smsg_gossip_complete.wowm:3–5` and
`smsg_gossip_complete_vanilla_tbc_wrath.rs` also require zero body bytes. Native
handler updates client state without reading payload. Independent empty literal
`S041-017E-SC-GOSSIP-COMPLETE-EMPTY` is covered by exact empty-body and trailing
rejection tests in `tests/spec_041.rs`.

`OnQuestGiverEvent` (`0x006D7F10..0x006D7FED`) routes `SMSG_QUESTGIVER_STATUS`
(`0x0183`) at `0x006D7FC3` to `CGPlayer_C__OnQuestGiverStatus`
(`0x006D11C0..0x006D1227`). The handler reads full u64 GUID via `Get(u64)` at
`0x006D11D0`, then u8 status via `Get(u8)` at `0x006D11DB`. AzerothCore
`PlayerMenu::SendQuestGiverStatus`, `GossipDef.cpp:378–385`, writes GUID and
`uint8(questStatus)`. Pinned wow_messages `smsg_questgiver_status.wowm:3–6`
declares a u32 status; native and AzerothCore agree on one u8. Correct body is
9 bytes; track source correction as ORACLE-040-QUESTGIVER-STATUS.

## Reviewed quest-request senders

`CMSG_QUESTGIVER_QUERY_QUEST` (`0x0186`) sender `CGPlayer_C__QueryQuest`
(`0x006D4C10..0x006D4CA0`) writes full u64 GUID at `0x006D4C4D`, u32 quest ID
at `0x006D4C59`, and u8 value 1 at `0x006D4C63`, then sends at
`0x006D4C6F`. AzerothCore `HandleQuestgiverQueryQuestOpcode`,
`QuestHandler.cpp:203–209`, reads GUID, u32, u8. This matches the 3.3.5
wow_messages declaration; preserve the final byte raw.

`CMSG_QUESTGIVER_ACCEPT_QUEST` (`0x0189`) sender `CGPlayer_C__AcceptQuest`
(`0x006D4CA0..0x006D4D32`) writes full u64 GUID, u32 quest ID, and u32 unknown
field at `0x006D4CDD`, `0x006D4CE9`, and `0x006D4CF5`, then sends at
`0x006D4D01`. AzerothCore `HandleQuestgiverAcceptQuestOpcode`,
`QuestHandler.cpp:113–118`, reads these same widths/order; matches wow_messages
3.3.5 declaration. Keep unknown field raw.

`CMSG_QUESTGIVER_CHOOSE_REWARD` (`0x018E`) sender `CGPlayer_C__GetQuestReward`
(`0x006D4E60..0x006D4EF2`) writes full u64 GUID, u32 quest ID, and u32 reward
at `0x006D4E9D`, `0x006D4EA9`, and `0x006D4EB5`, then sends at `0x006D4EC1`.
AzerothCore `HandleQuestgiverChooseRewardOpcode`, `QuestHandler.cpp:250–254`,
reads same fields. Matches pinned wow_messages; reward range remains application
policy, not codec validation.

`CMSG_QUESTGIVER_COMPLETE_QUEST` (`0x018A`) sender
`CGPlayer_C__CompleteQuest` (`0x006D4D40..0x006D4DC6`) writes full u64 GUID
at `0x006D4D7D` and u32 quest ID at `0x006D4D89`, then sends at
`0x006D4D95`. AzerothCore `HandleQuestgiverCompleteQuest`,
`QuestHandler.cpp:478–484`, reads GUID then u32. Matches pinned wow_messages.

`CMSG_QUESTGIVER_REQUEST_REWARD` (`0x018C`) sender
`CGPlayer_C__GiveQuestItems` (`0x006D4DD0..0x006D4E56`) writes full u64 GUID
at `0x006D4E0D`, u32 quest ID at `0x006D4E19`, then sends at `0x006D4E25`.
AzerothCore `HandleQuestgiverRequestRewardOpcode`, `QuestHandler.cpp:355–360`,
reads GUID then u32. Matches pinned wow_messages.

## Reviewed quest-giver responses

`OnQuestGiverEvent` (`0x006D7F10..0x006D7FED`) dispatches opcode values by
lookup table at `0x006D8018` and subhandler table at `0x006D7FF0`. Opcode
`0x0185` selects `0x006D7F72` → `CGPlayer_C__OnQuestGiverListQuests`
(`0x006D0240..0x006D045C`); reads full u64 NPC GUID, NUL-terminated title,
u32 player-emote delay, u32 NPC emote, u8 entry count, then per entry four u32s
(quest ID, icon, level, flags), u8 repeatable, and NUL-terminated quest title.
Per-entry title helper receives 0x200-byte capacity; initial title helper
receives 0x800. Native has 32-entry backing arrays but no explicit count<=32
branch before count-driven loop. wow_messages `smsg_questgiver_quest_list.wowm`
declares same fields/count width and range 0–32. AzerothCore
`PlayerMenu::SendQuestGiverQuestList`, `GossipDef.cpp:317–375`, writes the same
full GUID, NUL string, two u32 emotes, u8 count and ordered records (four u32s,
u8 repeatable, NUL title). Its quest-level source scalar is signed int32 but has
the same four-byte representation; native consumes raw u32. Do not elevate the
source's 0–32 range, native 32-slot display array or per-string UI buffers into
wire validity limits. Synthetic max-count regression
`S040-0185-SC-QUEST-LIST-255-EMPTY-ENTRIES` verifies acceptance of 255 feasible
entries; it is not normal application output or a capture. This closes the
earlier AzerothCore source-gap note.

Opcode `0x0188` selects `0x006D7F88` → `CGPlayer_C__OnQuestGiverSendQuest`
(`0x006D0460..0x006D08E5`). Reads two full u64 GUIDs, quest ID u32, three
NUL-terminated strings, u8 auto-finish, u32 flags, u32 suggested players, u8
finished, then u32 choice count and three-u32 rewards, u32 item count and
three-u32 rewards; then money, experience, honor u32s, honor multiplier f32,
spell/casted-spell/title/talent/arena/unknown u32s, three fixed five-u32 arrays,
u32 emote count, and two-u32 emote records. Matches
`smsg_questgiver_quest_details.wowm` Wrath declaration. AzerothCore
`PlayerMenu::SendQuestGiverQuestDetails`, `GossipDef.cpp:404–503`, writes the
same ordered body: two GUIDs, quest ID, three NUL strings, Bool<u8>, flags,
suggested players, finished octet, u32-counted 12-byte reward records, fixed
reward tail and u32-counted 8-byte emotes. Its hidden-reward branch writes zero
counts/values in existing fields without changing layout. Its fixed emote count
and game-data loops are server construction behavior, not a codec cap. This
closes the earlier AzerothCore source-gap note.

Opcode `0x018D` selects `0x006D7F9E` → `CGPlayer_C__OnQuestGiverChooseReward`
(`0x006D0AB0..0x006D0E0A`). Reads full u64 NPC GUID, quest ID u32, two
NUL-terminated strings, u8 auto-finish, flags and suggested-player u32s, u32
emote count with two-u32 records, u32 choice count and three-u32 rewards, u32
item count and three-u32 rewards; then money, experience, honor u32s, honor
multiplier f32, unknown/spell/cast-spell/title/talent/arena/reputation-mask
u32s, and three fixed five-u32 arrays. Matches
`smsg_questgiver_offer_reward.wowm` Wrath declaration. AzerothCore
`PlayerMenu::SendQuestGiverOfferReward`, `GossipDef.cpp:659–748`, writes the same
ordered fields, u32-counted 8-byte delay/emote records, 12-byte requirement
records and fixed raw tail. AzerothCore derives emote count from its four-slot
quest data and terminates on nonpositive emote; native reads the transmitted
u32 count and does not enforce wow_messages' 0–4 range. Codec preserves all
wire-feasible counts. This closes the earlier AzerothCore source-gap note.

`CGPlayer_C__OnQuestGiverQuestComplete` (`0x006D1110..0x006D11BB`) reads six
u32 fields: quest ID, experience, money, honor, talent, and arena points.
AzerothCore `QuestGiverQuestComplete::Write`, `QuestPackets.cpp:27–34`, writes
the same 24-byte body and wow_messages declares the same fields. This establishes
the named completion body's shape; SPEC-071's later raw dispatcher audit records
an unresolved numeric opcode-to-handler mismatch for `0x0191`.

## Reviewed quest-query response

`SMSG_QUEST_QUERY_RESPONSE` (`0x005D`) reaches native `ReceiveQuest`
(`0x00635230..0x0063529B`), which initializes a quest-cache record and calls
`QuestCache__Unpack` (`0x007F70E0..0x007F73FF`). The unpacker reads the full
fixed sequence: 26 leading 32-bit words including the f32 honor multiplier;
4 reward pairs, 6 choice-reward pairs; three u32 arrays of five reputation
entries; map ID, two f32 coordinates and point option; five NUL-terminated
strings; 4 four-u32 objectives; 6 pairs of u32 item ID/count words; and four
NUL-terminated objective strings. In the cached disassembly, the six-item loop
at `0x007F73A7..0x007F73CE` calls the u32 reader twice per record; the four
objective strings follow at `0x007F73D0..0x007F73F6`.

AzerothCore `PlayerMenu::SendQuestQueryResponse`,
`GossipDef.cpp:634–641`, independently writes `RequiredItemId` and
`RequiredItemCount` for each of six slots, then writes the four objective-text
C strings. This establishes a 48-byte required-item array and immediate text
alignment. Native and AzerothCore agree on this layout. Pinned wow_messages
`smsg_quest_query_response.wowm:147` reuses `QuestItemRequirement`, whose shared
record at `smsg_questgiver_request_item.wowm:1–5` and generated helper contains
three u32 words (item ID, count, display ID); its generated response reader and
size calculation therefore consume 72 bytes here and conflict with both higher-
priority sources. Do not propagate that shared type into this message. The
three-word records remain correct for questgiver request-items and offer-reward
messages; `QuestGiverReward` in quest details also remains 12 bytes.

Other fixed arrays/cardinalities and no-count-prefix fields match the selected
sources. AzerothCore hidden-reward handling writes zero values in fixed slots;
it does not change layout. String terminators delimit text fields. Cached
static disassembly is not a capture and does not establish packet EOF behavior.

## Reviewed client cast sender and spell-start/go receivers

`CMSG_CAST_SPELL` (`0x012E`) is emitted by native `SendCast`
(`0x0080AC90..0x0080B5C5`): sender writes opcode at `0x0080B2F5`, cast-count
u8 and spell u32, then flags u8 at `0x0080B3DE` and shared targets via
`SpellPutCastTargets` (`0x009AB8B0`). Sender tests flag bit `0x02` at
`0x0080B3E7`; when set, it writes elevation/speed f32s and calls
`CGUnit_C__MaybeEmbedMovementUpdate` (`0x0071F060..0x0071F0B8`) to emit a
presence byte and optional movement update. AzerothCore
`HandleCastSpellOpcode`/`HandleClientCastFlags`, `SpellHandler.cpp:376–443` and
`35–55`, reads the same sequence and bit-test. Pinned wow_messages equality
selector is corrected by `ORACLE-030-CAST-SPELL-EXTRA-MASK`.

Shared `SpellCastTargets` native reader/writer (`0x009AB9C0`/`0x009AB8B0`)
and AzerothCore `SpellCastTargets::Read`/`Write`, `Spell.cpp:126–185`, use a
u32 raw target mask; packed object GUID for mask `0x18A02`, packed item GUID for
`0x1010`; source/destination flags `0x20`/`0x40` each add packed transport GUID
then three f32 coordinates. Native STRING bit `0x2000` transfers a fixed 128-byte
buffer, unlike AzerothCore's variable CString; wow_messages also models CString
and omits transport GUIDs before each coordinate triplet. Native evidence
controls both source disagreements.

For both `SMSG_SPELL_START` (`0x0131`) and `SMSG_SPELL_GO` (`0x0132`), native
`SpellStartHandler` (`0x0080FEE0..0x00810050`) reads packed cast-item and caster
GUIDs, u8 cast count, u32 spell, and u32 flags, then dispatches by opcode.
Start subhandler `0x00806700..0x00806ACF` reads u32 timer, shared targets,
then optional fields: u32 power for bit `0x800`; for `RUNE_LIST` bit `0x200000`,
two u8 masks plus one u8 per rune bit set-before/clear-after; two u32 ammo
words for bit `0x20`; two u32 words for bit `0x400000`. AzerothCore
`Spell::SendSpellStart`, `Spell.cpp:4721–4799`, matches fields it emits; native
reader supports rune list absent from pinned wow_messages start declaration.

Go subhandler `OnSpellGo` (`0x0080E1B0..0x0080FED1`) reads u32 timestamp, u8 hit
count and full u64 GUID per hit; u8 miss count and full u64 GUID + u8 miss type
per miss, with one extra u8 when miss type is `0x0B` (reflect). Then it reads
shared targets and optional groups in order: u32 power for `0x800`; two rune
mask bytes and one cooldown u8 for each before-set/after-clear rune when
`0x200000`; f32 elevation + u32 trajectory delay for `0x20000`; two u32 ammo
words for `0x20`; two u32 visual-chain words for `0x80000`; finally one u8 iff
target-mask `0x40` is set. AzerothCore `Spell::SendSpellGo`,
`Spell.cpp:4802–4944`, and `WriteSpellGoTargets`, `5014–5070`, match. Pinned
wow_messages incorrectly declares six fixed rune cooldowns and selects final
u8 via cast flags; corrections are `ORACLE-030-SPELL-GO-RUNE-COOLDOWNS` and
`ORACLE-030-SPELLCAST-TARGET-LAYOUT`.

## Reviewed full aura-update packet

`SMSG_AURA_UPDATE_ALL` (`0x0495`) routes through `OnAuraUpdate`
(`0x007300A0..0x007300FE`) to `CGUnit_C__OnAuraUpdate`
(`0x0072F5D0..0x0072FDFF`), passing an all-updates mode. It reads packed unit
GUID, then consumes aura records until input is exhausted. Each record starts
with u8 visual slot and u32 spell ID. Spell ID zero is a removal record and
ends there. Nonzero records then read u8 flags, u8 level, u8 stack count; read
packed caster GUID iff flag `0x08` is clear; read u32 duration and u32 time left
iff flag `0x20` is set. `AuraData__Unpack` (`0x00716510..0x007165CC`) confirms
both bit tests and widths. AzerothCore `AuraApplication::BuildUpdatePacket`,
`SpellAuras.cpp:187–222`, writes same layout, including zero-spell removal.
Pinned wow_messages `smsg_aura_update_all.wowm:17–36` reads caster GUID when
bit `0x08` is set and does not describe zero-spell removal; both corrections
are tracked as `ORACLE-031-AURA-UPDATE`. The source `NOT_CASTER` selector's
meaning is inverted relative to native/AC branch. Preserve raw flag bits.
Independent literal `S031-0495-SC-MIXED-READ` and public tests
for mixed records/constructor invariants are in `tests/spec_031.rs`.

## Reviewed non-melee spell-damage log

`SMSG_SPELLNONMELEEDAMAGELOG` (`0x0250`) receiver
`OnSpellNonMeleeDamageLog` (`0x006D3C10..0x006D3C22`) passes its data-store
pointer and mode `0` to shared parser
`unlabeled_SMSG_SPELLNONMELEEDAMAGELOG_body`
(`0x006D3840..0x006D3C0F`; retained at
`.upstream/native-12340/spec-070/functions/006D3840_unlabeled_SMSG_SPELLNONMELEEDAMAGELOG_body_registered-receiver-subhandler.asm`).
Native reads packed target and attacker GUIDs, then `u32 spell`, `u32 damage`,
`u32 overkill`, `u8 school`, `u32 absorbed`, `u32 resisted`, `u8 periodic_log`,
`u8 unused`, `u32 blocked`, `u32 hit_info`, and `u8 extend_flag`. Calls at
`0x006D3853` and `0x006D385D` reach packed-GUID reader `0x0076DC20`; scalar
reader calls begin at `0x006D386D` and continue through `0x006D3906`.
With `extend_flag == 0`, parser skips all debug floats even if hit-info bits
are set. Any nonzero extension flag enables independent groups: two f32 words
for hit-info bit `0x01`, two for `0x04`, and six for `0x20`; reads are at
`0x006D3B4E..0x006D3BE8`. Native instructions establish these reads, not EOF
or trailing-byte policy.

AzerothCore `Unit::SendSpellNonMeleeDamageLog`, `Unit.cpp:6740–6785`, writes
same base order and derives extension flag from the three debug hit-info bits,
but leaves all conditional float writes commented out. Pinned wowm
`world/spell/smsg_spellnonmeleedamagelog.wowm:21–40` declares same base and
extension flag, no float tail. Native wins; discrepancy is tracked as
`ORACLE-032-NONMELEE-LOG-EXTENSION`. Body base is 32 bytes plus two packed
GUIDs (34–50 bytes); conditional tail adds 8, 8, and/or 24 bytes when extension
is nonzero and corresponding bits are set. Provisional codec:
`src/world/messages/combat_log/non_melee_damage.rs`. Ten independent literals
cover extension-zero suppression, unknown HitInfo bits, and all known selector
combinations (`S032-0250-SC-NONMELEE-*`; see
`tests/fixtures/spec_032/README.md`). Test
`all_extension_selector_combinations_match_independent_literal_bodies` checks
exact bytes, all prefixes/trailing bytes, and constructor coupling;
`arbitrary_non_melee_damage_bodies_remain_bounded` adds arbitrary-input
coverage. Complete-body trailing rejection is codec policy, not native EOF
proof. No capture or fuzz assurance claimed.

## Reviewed initial spells, level-up, and clear-target messages

`SMSG_INITIAL_SPELLS` (`0x012A`) receiver `OnInitialSpells`
(`0x006DF050..0x006DF19D`; retained at
`.upstream/native-12340/spec-070/native-paths/0x006DF050_OnInitialSpells.asm`)
reads raw u8 header at `0x006DF060`, u16 spell count at `0x006DF06D`, then
count entries of u32 spell ID and u16 unknown (`0x006DF0E5`, `0x006DF0F7`).
It reads u16 cooldown count at `0x006DF109`, then each u32 spell ID, u16 item
ID, u16 category, u32 cooldown, and u32 category cooldown at
`0x006DF11E..0x006DF14A`. The handler tests category-cooldown high bit and
masks it for internal use at `0x006DF14F..0x006DF172`; codec retains raw u32.
Pinned AzerothCore `Player::SendInitialSpells` (`Player.cpp:2789–2882`) and
wowm `world/spell/smsg_initial_spells.wowm:54–63` agree on all body widths and
order. AzerothCore initializes cooldown count from map size then filters
entries while writing; preserve native count-driven body parsing, not that
operational mismatch. Body length is `5 + 6 * spell_count + 16 * cooldown_count`,
maximum 1,441,775 bytes. The provisional codec is
`src/world/messages/spellbook/initial_spells.rs`; four independent literals and
public tests are indexed in `tests/fixtures/spec_033/README.md` and
`tests/spec_033.rs`. The tests cover exact fields, all prefixes/trailing bytes,
infeasible counts, maximum u16 counts, and arbitrary input. No capture or
native EOF claim.

`SMSG_LEVELUP_INFO` (`0x01D4`) routes through `OnPlayerEvent` opcode lookup
tables (`0x006E4190..0x006E42EF`): index `0x01D4 - 0x0112 = 0xC2` selects case
`0x006E3571`. Native reads 14 u32s: level, health, seven power deltas, five
stat deltas. AzerothCore `LevelUpInfo::Write`, `MiscPackets.cpp:34–47`, writes
same 56-byte layout; matches wow_messages.

`SMSG_CLEAR_TARGET` (`0x03BF`) reaches special branch in
`OnUnitCombatEvent` (`0x00756800..0x00756BA3`), which reads full u64 target GUID
at `0x00756B02`. AzerothCore `SpellEffects.cpp:4786–4788` writes the full GUID;
matches wow_messages; body length 8 bytes. Independent literal
`S031-03BF-SC-FULL-GUID-READ` and public test
`clear_target_uses_exact_full_guid_body` are in `tests/spec_031.rs`.

## Reviewed inventory error and item-push responses

`SMSG_INVENTORY_CHANGE_FAILURE` (`0x0112`) routes through `OnPlayerEvent`
(`0x006E2E90..0x006E418F`), whose opcode lookup maps `0x0112` to case
`0x006E30AE`. Native reads u8 result, then for nonzero result full u64 item1,
full u64 item2, and u8 bag subclass. Result 1 (`CANT_EQUIP_LEVEL_I`) and 87
(`PURCHASE_LEVEL_TOO_LOW`) each read u32 required level. Result 81
(`EVENT_AUTOEQUIP_BIND_CONFIRM`) reads full u64, u32, full u64; results 84, 85,
and 89 read one u32 category. Other results have no additional fields.
AzerothCore `Player::SendEquipError`, `PlayerStorage.cpp:4098–4129`, emits same
branches. Pinned wow_messages `smsg_inventory_change_failure.wowm:17–31` omits
all but result 1's u32 and does not describe the result-81/category payloads;
tracked as `ORACLE-034-INVENTORY-CHANGE-FAILURE`. Body sizes: 1 for OK, 18 for
other base results, 22 for result 1/87 or 84/85/89, and 38 for result 81.
Provisional codec `src/world/messages/inventory/inventory_failure.rs` and
branch fixtures/tests are indexed in `tests/fixtures/spec_034/README.md` and
`tests/spec_034.rs`.

`SMSG_ITEM_PUSH_RESULT` (`0x0166`) dispatches through `OnPlayerEvent` table
`0x006E4190..0x006E42EF` to case `0x006E3350`. Native reads full u64 player GUID,
three u32 source/creation/chat fields, u8 bag slot, then six u32 item/count
fields. AzerothCore `Player::SendNewItem`, `PlayerStorage.cpp:4828–4839`, writes
same order; matches wow_messages `smsg_item_push_result.wowm:69–86`. Body length
45 bytes. Provisional raw-field codec:
`src/world/messages/inventory/item_push_result.rs`; literal
`S034-0166-SC-ITEM-PUSH-RAW-ENUMS` in `tests/fixtures/spec_034/README.md`.

## Reviewed vendor inventory response

`SMSG_LIST_INVENTORY` (`0x019F`) routes via `OnVendorEvent`
(`0x006DEFA0..0x006DF034`), table index 0 at `0x006DF034` to `0x006DEFEb`,
which calls `CGPlayer_C__OnVendorInventory` (`0x006D9960..0x006D9B35`). Handler
reads full u64 vendor GUID and u8 count. Count zero is followed by one u8
result/error byte; nonzero count loops over eight u32 fields per item. Matches
wow_messages `smsg_list_inventory.wowm:39–46` and AzerothCore
`WorldSession::SendListInventory`, `ItemHandler.cpp:886–952`, which writes GUID,
count, then each item as slot, item, display ID, stock, price, max durability,
buy count, extended cost. Empty/error inventory paths append one zero byte.
The provisional review initially treated the receiver's 150-entry setup as
storage-only; canonical SPEC-035 review supersedes that conclusion. After reading
the u8 count, native compares it unsigned with `0x96` at `0x006D999C–0x006D99A1`
and branches to invalid-count handling for values above 150, before first record
read at `0x006D9A60`. Thus admitted counts are zero or 1..=150. AzerothCore's
`MAX_VENDOR_ITEMS 150` comment and writer cap corroborate this. Pinned generated
wow_messages code does not enforce 150 and accepts excess u8 counts; native
controls. Body length is 10 bytes for zero count or `9 + 32 * count` for
nonzero count, maximum 4,809 bytes. See SPEC-035's
[`ORACLE-035-VENDOR-LIST-MAX-COUNT`](../../specs/KNOWN-ORACLE-BUGS.md#oracle-035-vendor-list-max-count-generated-codec-accepts-counts-native-rejects).

## Reviewed channel-control messages

`MSG_CHANNEL_START` (`0x0139`) receiver `SpellChannelStart`
(`0x00801C90..0x00801DAB`) reads `PackedGuid` at `0x00801CA2`, then u32 spell ID
and u32 duration at `0x00801CB0` and `0x00801CBB`. AzerothCore
`Spell::SendChannelStart`, `Spell.cpp:5215–5223`, writes packed caster GUID,
spell ID, and duration; matches wow_messages `msg_channel_start.wowm:8–14`. Body
length is 9–17 bytes (packed GUID 1–9 bytes plus two u32s). Native handler reads
zero duration before taking a nonpositive-duration branch; codec must not copy
that client behavior as wire validation.

`MSG_CHANNEL_UPDATE` (`0x013A`) receiver `SpellChannelUpdate`
(`0x00801DB0..0x00801F02`) reads `PackedGuid` at `0x00801DC3` then u32 time at
`0x00801DD1`. AzerothCore `Spell::SendChannelUpdate`, `Spell.cpp:5201–5204`,
writes packed caster GUID and time; matches wow_messages
`msg_channel_update.wowm:7–12`. Body length is 5–13 bytes.

## Reviewed quest-update responses

`OnQuestUpdate` (`0x006D8030..0x006D8353`) reads common quest ID u32 at
`0x006D803F`, then dispatches opcode range `0x0196..0x0199` via table
`0x006D8354`. For `SMSG_QUESTUPDATE_COMPLETE` (`0x0198`), index 2 selects
`0x006D8148`; branch reads no additional bytes. AzerothCore
`QuestUpdateComplete::Write`, `QuestPackets.cpp:20–25`, writes only quest ID.
Matches wow_messages; body length 4 bytes.

For `SMSG_QUESTUPDATE_ADD_KILL` (`0x0199`), index 3 selects `0x006D81A8`; after
common quest ID, native reads three u32 fields and full u64 objective GUID at
`0x006D81B1`, `0x006D81BC`, `0x006D81C7`, `0x006D81D2`. AzerothCore
`QuestUpdateAddKill::Write`, `QuestPackets.cpp:78–86`, writes quest ID, creature
entry, current count, required count, objective GUID. Matches wow_messages;
body length 24 bytes.

## Reviewed quest-cache query sender

`CMSG_QUEST_QUERY` (`0x005C`) is emitted by
`DBCache__QuestCache__SendSingleQuery` (`0x00668E50..0x00668EFC`). The
`DBCache__QuestCache` constructor (`0x006764D0..0x00676564`) stores opcode
`0x005C` at object offset `0x3C`; retained initializer excerpt
`0x009CB7D0..0x009CB829` shows this instance's constructor flag for optional
context GUID is zero (stored at offset `0x44`). Sender writes quest ID u32 from
record offset `0x28FC`; conditional u64 context write at `0x00668EB6` is skipped,
then sends at `0x00668EC5`. Body is one u32, four bytes. AzerothCore
`WorldSession::HandleQuestQueryOpcode`, `QuestHandler.cpp:237–247`, reads one
u32; matches wow_messages `cmsg_quest_query.wowm:3–7`.

Dismissed name-only cues: `CGPlayer_C__QueryQuest` (`0x006D4C10`) emits opcode
`0x0186` (`CMSG_QUESTGIVER_QUERY_QUEST`), while `Script_QueryQuestsCompleted`
(`0x005B1BB0`) emits opcode `0x0500`; neither is `CMSG_QUEST_QUERY`. The wrapper
`CGQuestInfo__QueryQuest` calls those questgiver query paths, not opcode `0x005C`.

## Reviewed XP-gain log receiver

`SMSG_LOG_XPGAIN` (`0x01D0`) receiver `CGChat__OnLogXPGain`
(`0x0050C720..0x0050C803`) reads full u64 target GUID at `0x0050C73A`, u32 total
experience at `0x0050C748`, and u8 award type at `0x0050C753`. Type zero enters
conditional reads of u32 experience-without-rested and f32 group bonus
(`0x0050C76E`, `0x0050C779`); nonzero skips both. Both layouts then read final
u8 recruit-a-friend flag at `0x0050C787`. AzerothCore
`Player::SendLogXPGain`, `Player.cpp:2385–2397`, writes same conditional layout:
22-byte KILL body, 14-byte NON_KILL body. Matches pinned wow_messages
`smsg_log_xpgain.wowm:21–33`.

## Reviewed vendor query/buyback senders

`CMSG_LIST_INVENTORY` (`0x019E`) sender `CGPlayer_C__ShopFromMerchant`
(`0x006DAF60..0x006DB00F`) constructs opcode at `0x006DAFC0`, writes full u64
vendor GUID at `0x006DAFD2`, and sends at `0x006DAFDE`. AzerothCore
`WorldPackets::Item::ListInventory::Read`, `ItemPackets.cpp:103–106`, reads one
`ObjectGuid`. Matches wow_messages `cmsg_list_inventory.wowm:3–7`.

`CMSG_BUYBACK_ITEM` (`0x0290`) sender `Script_BuybackItem`
(`0x005855C0..0x005856C1`) sets opcode at `0x00585685`, writes full u64 vendor
GUID at `0x0058568F`, u32 slot at `0x00585698`, then sends at `0x005856A8`.
AzerothCore `WorldPackets::Item::BuybackItem::Read`, `ItemPackets.cpp:78–82`,
reads GUID then u32. Matches wow_messages; slot catalog remains raw numeric
wire value, not application validation.

`CMSG_BUY_ITEM` (`0x01A2`) sender `CGPlayer_C__XBuyItem`
(`0x006D2DE0..0x006D2E92`) sets opcode at `0x006D2DF5`, writes full u64 vendor
GUID at `0x006D2E27`, two u32 item/slot words at `0x006D2E33` and
`0x006D2E3E`, u32 amount at `0x006D2E4A`, and final byte at `0x006D2E56`, then
sends at `0x006D2E62`. AzerothCore `WorldPackets::Item::BuyItem::Read`,
`ItemPackets.cpp:94–101`, reads vendor GUID, item, slot, count, and u8 `Unk`.
Matches wow_messages `cmsg_buy_item.wowm:11–19`; body length 21 bytes. Native
writes item/slot from adjacent struct words; field names/order follow packet
reader declarations.

`SMSG_BUY_ITEM` (`0x01A4`) is registered to `OnVendorEvent`; dispatcher maps
`0x01A4 - 0x019F = 5` through jump-table slot 5 at `0x006DF048` to
`0x006DF001`, which calls `CGPlayer_C__OnBuySucceeded`
(`0x006CDD10..0x006CDD7A`). Handler reads full u64 vendor GUID, then three u32
fields: vendor slot, amount for sale, amount bought (`0x006CDD20`, `0x006CDD2B`,
`0x006CDD36`, `0x006CDD41`). AzerothCore `Player::BuyItemFromVendorSlot`,
`Player.cpp:10856–10860`, writes same order. Matches wow_messages
`smsg_buy_item.wowm:3–12`; body length 20 bytes.

`SMSG_BUY_FAILED` (`0x01A5`) is registered to `OnVendorEvent`
(`0x006DEFA0..0x006DF034`). Dispatcher subtracts base `0x019F`, then jump-table
slot 6 at `0x006DF04C` selects `0x006DEFF6`, which calls
`CGPlayer_C__OnBuyFailed` (`0x006CDBA0..0x006CDCDC`). Handler reads full u64 GUID
(`0x006CDBB0`), u32 item (`0x006CDBBB`), and u8 result (`0x006CDBC6`); no optional
u32 read. AzerothCore `Player::SendBuyError`, `PlayerStorage.cpp:4141–4150`,
writes same 13-byte base when `param == 0`; its helper has an additional u32
branch for `param > 0`, but reviewed call sites pass zero. wow_messages
`smsg_buy_failed.wowm:16–21` declares GUID, item, result and comments on emulator
extension. Treat optional param as non-build-12340 extension, not body field.
Provisional codec: `src/world/messages/inventory/buy_failure.rs`; literal
`S034-01A5-SC-BUY-FAILED-RAW-RESULT` in `tests/fixtures/spec_034/README.md`.

`SMSG_SELL_ITEM` (`0x01A1`) is registered to `OnVendorEvent`; dispatcher maps
`0x01A1 - 0x019F = 2` through jump-table slot 2 at `0x006DF03C` to
`0x006DF00C`, which calls `CGPlayer_C__OnSellResponse`
(`0x006D1540..0x006D1622`). Handler reads full u64 vendor GUID, full u64 item
GUID, then u8 result (`0x006D154E`, `0x006D155B`, `0x006D1566`); body is 17 bytes.
AzerothCore `Player::SendSellError`, `PlayerStorage.cpp:4153–4164`, writes same
base layout when `param == 0`; all pinned-source call sites pass zero. Its
conditional u32 for `param > 0` is not read by native handler and is not part of
build-12340 layout. Matches wow_messages `smsg_sell_item.wowm:48–54`.

`CMSG_SELL_ITEM` (`0x01A0`) sender `CGPlayer_C__SellItem`
(`0x006D2D40..0x006D2DD2`) sets opcode at `0x006D2D49`, writes two full u64
values at `0x006D2D7B` and `0x006D2D8B`, writes u32 amount at `0x006D2D97`, and
sends at `0x006D2DA3`. AzerothCore `WorldPackets::Item::SellItem::Read`,
`ItemPackets.cpp:71–76`, reads vendor GUID, item GUID, then count. Matches pinned
wow_messages `cmsg_sell_item.wowm:9–15`.

`CMSG_REPAIR_ITEM` (`0x02A8`) sender `Script_RepairAllItems`
(`0x00585C90..0x00585F57`) selects the opcode at `0x00585EBF`, writes NPC GUID
as u64 at `0x00585EDC`, zero item GUID at `0x00585EE8`, one-byte
`from_guild_bank` at `0x00585EF8` (`setne` produces 0/1), then sends at
`0x00585F08`. Four separately reviewed one-item paths use the same field order;
the second GUID comes from the selected item object rather than a zero literal,
and the trailing byte is zero: `Script_PickupContainerItem`
(`0x005D7FF0..0x005D84E4`, opcode `0x005D8184`, writes at `0x005D81A1`,
`0x005D81AE`, `0x005D81B8`, sends `0x005D81C8`);
`Script_UseContainerItem` (`0x005D8650..0x005D8B06`, opcode `0x005D87C0`,
writes at `0x005D87DD`, `0x005D87E7`, `0x005D87F1`, sends `0x005D8801`);
`CGCharacterInfo__PickupItem` (`0x005E85D0..0x005E8A55`, opcode `0x005E88CC`,
writes at `0x005E88D4`, `0x005E88E9`, `0x005E88F3`, `0x005E88FD`, sends
`0x005E890D`); and `CGCharacterInfo__UseItem`
(`0x005E8A60..0x005E8BBC`, opcode `0x005E8B4A`, writes at `0x005E8B52`,
`0x005E8B67`, `0x005E8B79`, `0x005E8B83`, sends `0x005E8B93`). Thus native
paths establish the repair-all zero-GUID form and a repair-one variable item-GUID
form; no packet capture or claim about a particular runtime GUID value is made.
AzerothCore `WorldSession::HandleRepairItemOpcode`, `NPCHandler.cpp:759–771`,
reads NPC GUID, item GUID, then `uint8 guildBank`; wow_messages declares the same
field sequence with `Bool<u8>`. Preserve the trailing octet without narrowing it
to application boolean policy.

## Reviewed inventory sender

`CMSG_SPLIT_ITEM` (`0x010E`) sender `CGPlayer_C__SplitItem`
(`0x006DB9D0..0x006DBADF`) writes four u8 fields at `0x006DBA52`,
`0x006DBA5E`, `0x006DBA6A`, and `0x006DBA76`, then u32 amount at
`0x006DBA7F`, and sends at `0x006DBA88`. This agrees with wow_messages
`cmsg_split_item.wowm:13–23` and AzerothCore
`WorldPackets::Item::SplitItem::Read`, `ItemPackets.cpp:20–27`. The client
sender's positive/≤255 count checks are application behavior; wire amount is
u32 and codec must not narrow to that local range. Provisional codec:
`src/world/messages/inventory/split_item.rs`; literal
`S034-010E-CS-SPLIT-U32` is indexed in `tests/fixtures/spec_034/README.md`.

## Reviewed destroy-item sender

`CMSG_DESTROYITEM` (`0x0111`) sender `Script_DeleteCursorItem`
(`0x00522320..0x0052247F`) writes two u8 fields at `0x005223F9` and
`0x00522405`, then a u32 little-endian word at `0x00522414`, and sends at
`0x00522420`. Wire body is six bytes. This agrees byte-for-byte in width with
wow_messages `cmsg_destroyitem.wowm:3–12` and AzerothCore
`WorldPackets::Item::DestroyItem::Read`, `ItemPackets.cpp:55–63`, which expose
six u8 fields. Native grouping of final four bytes into one Put(u32) does not
establish one semantic u32 field; retain source/server byte meanings as raw
bytes and do not add gameplay restrictions. Provisional codec:
`src/world/messages/inventory/destroy_item.rs`; literal
`S034-0111-CS-DESTROY-SIX-OCTETS` is indexed in `tests/fixtures/spec_034/README.md`.

## Reviewed simple item senders

`CMSG_AUTOSTORE_LOOT_ITEM` (`0x0108`) sender `CGPlayer_C__AutoStoreLootItem`
(`0x006D2C20..0x006D2C94`) writes one u8 at `0x006D2C57` and sends at
`0x006D2C63`. This matches wow_messages `cmsg_autostore_loot_item.wowm:3–5`
and AzerothCore `WorldSession::HandleAutostoreLootItemOpcode`,
`LootHandler.cpp:33–42`, which reads one u8 loot-slot value.

`CMSG_AUTOEQUIP_ITEM` (`0x010A`) sender `CGPlayer_C__AutoEquipCursorItem`
(`0x006DFC40..0x006DFED6`) writes two u8 fields at `0x006DFE9D` and
`0x006DFEA9`, then sends at `0x006DFEB5`. The same function's earlier send at
`0x006DFC9E` belongs to a distinct `0x0268` packet, not this opcode. This matches
wow_messages `cmsg_autoequip_item.wowm:1–5` and AzerothCore
`WorldPackets::Item::AutoEquipItem::Read`, `ItemPackets.cpp:49–53`.

`CMSG_AUTOEQUIP_ITEM_SLOT` (`0x010F`) sender
`CGPlayer_C__AutoEquipItemToSlot` (`0x006DFF90..0x006E01A0`) has a direct
packet branch: opcode selector u32 at `0x006E0146`, full u64 item GUID at
`0x006E0156`, u8 destination slot at `0x006E0162`, send at `0x006E016E`.
This matches wow_messages `cmsg_autoequip_item_slot.wowm:1–5` and AzerothCore
`WorldPackets::Item::AutoEquipItemSlot::Read`, `ItemPackets.cpp:35–39`.
Another `0x010F` literal at `0x006E010C` is passed to
`FrameScript_SignalEvent`, not this packet builder.

`CMSG_AUTOSTORE_BAG_ITEM` (`0x010B`) sender `CGPlayer_C__AutoStoreItemInBag`
(`0x006DBAE0..0x006DBBD6`) writes three u8 fields at `0x006DBB6D`,
`0x006DBB79`, and `0x006DBB85`, then sends at `0x006DBB91`. This matches
wow_messages `cmsg_autostore_bag_item.wowm:3–9` and AzerothCore
`WorldPackets::Item::AutoStoreBagItem::Read`, `ItemPackets.cpp:108–113`.
The separate `OnGuildEvent` literal candidate is not this sender; its false
positive disposition remains above. Provisional implementations for
`CMSG_AUTOEQUIP_ITEM`, `CMSG_AUTOEQUIP_ITEM_SLOT`, and
`CMSG_AUTOSTORE_BAG_ITEM` are in `src/world/messages/inventory/`; their literal
IDs are `S034-010A-CS-AUTOEQUIP-RAW`, `S034-010F-CS-AUTOEQUIP-FULL-GUID`, and
`S034-010B-CS-AUTOSTORE-BAG-RAW`.

## Reviewed swap-item send paths

`CGPlayer_C__SwapItems` (`0x006DF890..0x006DFC38`) has separate send branches.
The `CMSG_SWAP_INV_ITEM` (`0x010D`) branch sets opcode at `0x006DFB74`, writes
the first byte at `0x006DFB88`, loads the second argument at `0x006DFB8D`,
then emits it at shared write call `0x006DFBF4` and sends at `0x006DFC04`. The
`CMSG_SWAP_ITEM` (`0x010C`) branch sets opcode at `0x006DFBBC`, writes four
byte values at `0x006DFBD0`, `0x006DFBDC`, `0x006DFBE8`, and `0x006DFBF4`,
then sends at `0x006DFC04`. These body widths match pinned wow_messages and
AzerothCore `WorldPackets::Item::SwapInventoryItem::Read` and
`SwapItem::Read`, `ItemPackets.cpp:29–46`; readers specify respectively
`destination_slot, source_slot` and `destination_bag, destination_slot,
source_bag, source_slot`. The native function confirms distinct 2-byte and
4-byte opcode branches; register/stack values alone do not establish semantic
field names. The source readers provide those names/order provisionally. Provisional codecs
are `src/world/messages/inventory/swap_inventory_item.rs` and `swap_item.rs`;
literals `S034-010D-CS-SWAP-INVENTORY-RAW` and `S034-010C-CS-SWAP-RAW` are in
`tests/fixtures/spec_034/README.md`.

## Reviewed account-data request/update paths

`CMSG_READY_FOR_ACCOUNT_DATA_TIMES` (`0x04FF`) sender
`Script_ReadyForAccountDataTimes` (`0x004DE390..0x004DE42F`) sets opcode
selector at `0x004DE3C8` and sends at `0x004DE3DC` without body-field writes.
AzerothCore `WorldSession::HandleReadyForAccountDataTimes`,
`MiscHandler.cpp:1624–1629`, ignores packet body; pinned wow_messages
`cmsg_ready_for_account_data_times.wowm:4–5` declares empty body.

`CMSG_REQUEST_ACCOUNT_DATA` (`0x020A`) sender `DownloadAccountData`
(`0x006B92C0..0x006B933D`) writes one u32 account-data type at
`0x006B92F7` and sends at `0x006B9303`. AzerothCore
`WorldSession::HandleRequestAccountData`, `MiscHandler.cpp:863–866`, reads one
u32; pinned wow_messages `cmsg_request_account_data.wowm:2–7` matches.

`CMSG_UPDATE_ACCOUNT_DATA` (`0x020B`) sender `UploadAccountData`
(`0x006B9100..0x006B92B8`) writes three u32 values after opcode: type at
`0x006B9182`, a raw second value at `0x006B918E`, and the source byte count at
`0x006B9197`; it compresses and appends data via `PutData` at `0x006B9228`,
then sends at `0x006B926B`. Its second u32 comes from global `0x00C7BFF0`,
which native `ServerAccountDataTimes` loads from the first body u32; upload
increments and sends that stored value. Preserve it as a raw timestamp word;
do not treat it as an application clock. AzerothCore
`WorldSession::HandleUpdateAccountData`, `MiscHandler.cpp:810–815`, reads type,
timestamp and decompressed size before consuming the compressed remainder.
Pinned wow_messages declares type, `unix_time`, and compressed data; its
compressed field encoding carries the u32 decompressed-size prefix. All sources
agree on three u32 body words plus compressed remainder.

A native upload with decompressed size zero skips compression and emits no
compressed tail. Native server receive also skips inflation when declared size
is zero; the tail is not a timestamp or length-delimited zlib field in that
branch.

`SMSG_UPDATE_ACCOUNT_DATA` (`0x020C`) receiver `UpdateAccountData`
(`0x006B9730..0x006B98F6`) reads a full u64 GUID at `0x006B9742`, u32 type at
`0x006B974D`, another u32 at `0x006B97B9`, u32 decompressed size at
`0x006B980D`, then remaining compressed bytes through `GetDataInSitu` at
`0x006B9829`. This matches wow_messages
`smsg_update_account_data.wowm:2–11` and AzerothCore `MiscHandler.cpp:890–895`,
which writes GUID, type, Unix time, decompressed size, compressed data.

## Reviewed account/tutorial handlers

| Opcode | Native registration and body reads | Comparison and decision |
| --- | --- | --- |
| `0x00FD` `SMSG_TUTORIAL_FLAGS` | `WowClientInit` registration at `0x0040418D..0x00404192` selects handler `0x00530920..0x005309B5`. It uses `CDataStore::GetDataInSitu` (`0x0047B6B0`) at `0x00530934` to take all remaining body bytes, computes bit count as byte-length × 8, allocates `ceil(bits / 32)` u32 words, and copies bytes into both tutorial bitfields. No fixed body-width or word-alignment check appears. | AzerothCore `WorldSession::SendTutorialsData`, `Server/WorldSession.cpp`, writes `MAX_ACCOUNT_TUTORIAL_VALUES` u32 words (32 bytes in pinned build); wow_messages `smsg_tutorial_flags.wowm:6–10` declares `u32[8]`. The native reader establishes variable bitmap remainder semantics; the 32-byte form is conventional source output, not a native input bound. Canonical codec stores and re-encodes the complete byte remainder. |
| `0x0209` `SMSG_ACCOUNT_DATA_TIMES` | Dynamic registration at `0x006B9927` pushes opcode `0x0209` and handler `0x006B94C0`, then calls registration routine `0x006B0B80` at `0x006B9931`. `ServerAccountDataTimes` `0x006B94C0..0x006B9663` reads u32 at `0x006B94D6`, u8 at `0x006B94EA`, and u32 mask at `0x006B94F5`; it counts only bits 0–7, requires remaining bytes to equal `popcount(mask & 0xFF) × 4`, then loops the eight known entries. | AzerothCore `WorldSession::SendAccountDataTimes`, `Server/WorldSession.cpp:1024–1033`, also emits times for its eight `NUM_ACCOUNT_DATA_TYPES`; wow_messages Wrath `CacheMask::read` incorrectly consumes all 32 set bits. Preserve all raw mask bits, but only low eight bits select timestamp words (`ORACLE-056-ACCOUNT-DATA-MASK`). Registration was not represented as a static opcode+handler row in automated map; instruction-level callsite resolves it. |
| `0x0463` `SMSG_UPDATE_ACCOUNT_DATA_COMPLETE` | Registration at `0x006B994E` selects handler `0x006B8FC0..0x006B8FE9`; reads u32 at `0x006B8FD0` and u32 at `0x006B8FDB`. | Matches wow_messages `smsg_update_account_data_complete.wowm:1–7` and AzerothCore `Handlers/MiscHandler.cpp:824–857`, which write data type u32 and zero u32. |

The tutorial and update-complete handler functions have no symbol-index entries;
registration and full instruction windows are retained. Account-data-times is a
separate dynamically registered path omitted from the static receiver census.

## Reviewed faction paths

The client registers these exact S→C handlers in
`ClientServices__SetMessageHandler`; `native-message-handler-map.tsv` and the
cached handler excerpts retain registration callsites and addresses. `CDataStore`
helper widths below are named by the pinned Binana profile
`binana-profile/symbol/datastore/func.sym`: `Get(u32)` at `0x0047B3C0`,
`Get(u8)` at `0x0047B340`, `Get(f32)` at `0x0047B440`, `Put(u32)` at
`0x0047B0A0`, `Put(u8)` at `0x0047AFE0`, and `Put(u64)` at `0x0047B100`.

| Opcode | Native function and reviewed operations | Wire contract established by native path |
| --- | --- | --- |
| `0x0122` `SMSG_INITIALIZE_FACTIONS` | `CGReputationInfo__OnInitializeFactions`, `0x005D2E30..0x005D2EA3`; reads u32 count at `0x5D2E3E`, then loop reads u8 and u32 at `0x5D2E56/0x5D2E64`. | u32 count; repeated `(u8 flags, u32 standing_bits)`. Native handler loop/app array behavior is not a protocol count cap. |
| `0x0123` `SMSG_SET_FACTION_VISIBLE` | `CGReputationInfo__OnSetFactionVisible`, `0x005D2050..0x005D209D`; reads u32 at `0x5D205B`. | One u32 reputation-list index. |
| `0x0124` `SMSG_SET_FACTION_STANDING` | `CGReputationInfo__OnSetFactionStanding`, `0x005D20A0..0x005D2355`; reads f32, u8, u32 count at `0x5D20A6/0x5D20CD/0x5D20D8`; loop reads two u32 values at `0x5D20F7/0x5D2105`. | f32 bonus bits; raw u8 rank-increased; u32 count; repeated `(u32 reputation-list index, u32 standing bits)`. The handler's index/rank/game-state checks are not codec validity rules. |
| `0x0125` `CMSG_SET_FACTION_ATWAR` | `CGReputationInfo__SetAtWar`, `0x005D0A10..0x005D0B96`; internal CDataStore writes opcode word `0x0125` via Put(u32) at `0x5D0B31`, then Put(u32) list index at `0x5D0B3A` and Put(u8) boolean at `0x5D0B48`; passes store to `ClientServices__Send` at `0x5D0B58`. | Body: u32 reputation-list index, then client-generated canonical u8 boolean. The store's leading opcode selector is not body. Native gameplay/rank checks are not wire validation. |
| `0x02A5` `SMSG_SET_FORCED_REACTIONS` | `CGReputationInfo__OnSetForcedReactions`, `0x005D15D0..0x005D16A2`; reads u32 count at `0x5D15DC`; reads two u32 values per iteration at `0x5D164C/0x5D165E`. | u32 count; repeated `(u32 base-faction ID, u32 rank)`. Base-faction ID is not reputation-list index. |
| `0x0313` `SMSG_SET_FACTION_ATWAR` | `CGReputationInfo__OnSetFactionAtWar`, `0x005D0850..0x005D08CE`; reads u32 at `0x5D085D`, then u8 at `0x5D0868`; tests bit `0x02` at `0x5D0876`, setting/clearing that bit in local state. | u32 reputation-list index followed by raw u8 state bits. Preserve full octet; do not collapse it to request boolean. No AzerothCore operational writer or wow_messages body definition exists at pinned revisions. |

The client implementation tests reputation-list IDs against local structures,
performs rank/permission checks and may clamp or transform standings. Those are
application/game-state behaviors; they do not narrow wire representations.

## Reviewed faction senders

| Opcode | Native function and reviewed writes | Wire contract established by native path |
| --- | --- | --- |
| `0x0317` `CMSG_SET_FACTION_INACTIVE` | `CGReputationInfo__SetFactionInactive`, `0x005D1C10..0x005D1D1D`; internal CDataStore writes opcode word `0x0317` at `0x5D1CC4`, then Put(u32) list index at `0x5D1CCD`, Put(u8) boolean at `0x5D1CDA`, and calls `ClientServices__Send` at `0x5D1CE7`. | Body: u32 reputation-list index followed by a client-generated canonical u8 boolean. Leading store opcode selector is not body. |
| `0x0318` `CMSG_SET_WATCHED_FACTION` | `CGReputationInfo__SetWatchedFaction`, `0x005D0BA0..0x005D0C6A`; internal CDataStore writes opcode word `0x0318` at `0x5D0C25`, then Put(u32) index at `0x5D0C2E`, and calls `ClientServices__Send` at `0x5D0C3A`. | Body: one u32 reputation-list index; native sentinel behavior is `0xFFFFFFFF` for no watched faction. Leading store opcode selector is not body. |

`CMSG_SET_FACTION_ATWAR` sender evidence is in the preceding table. Callers'
searches, database resolution and player eligibility checks are not serialized
fields and do not authorize application restrictions in the codec.

## Additional native review: `CMSG_BUY_ITEM_IN_SLOT`

Raw opcode references include an unlabeled client code window
`0x006D2EA0..0x006D2F61`, retained as
`functions/006D2EA0_unlabeled_CMSG_BUY_ITEM_IN_SLOT_sender-candidate.asm`.
At `0x6D2EB5` it initializes `CDataStore`, writes internal opcode word `0x01A3`
via Put(u32) at `0x6D2ED7`, then body `u64` (`0x6D2EDC..0x6D2EE7`), two `u32`
values (`0x6D2EEC..0x6D2EFE`), another `u64` (`0x6D2F03..0x6D2F0E`), `u8`
(`0x6D2F13..0x6D2F1A`), and `u32` (`0x6D2F1F..0x6D2F26`), before sending at
`0x6D2F32`. Helper widths resolve through the cached Binana data-store profile.
This corroborates the declared body field order `vendor Guid<u64>, item u32,
vendor_slot u32, bag Guid<u64>, bag_slot u8, amount u32`; the leading store
opcode is not a body field. No identity for the unlabeled caller is claimed.

## SPEC-035 canonical owner review

The native sender/receiver reviews above cover nine vendor codecs initially
delivered provisionally under SPEC-070:
`CMSG_LIST_INVENTORY`, `SMSG_LIST_INVENTORY`, `CMSG_SELL_ITEM`,
`SMSG_SELL_ITEM`, `CMSG_BUY_ITEM`, `CMSG_BUY_ITEM_IN_SLOT`, `SMSG_BUY_ITEM`,
`CMSG_BUYBACK_ITEM`, and `CMSG_REPAIR_ITEM`. AzerothCore operational
comparisons use the pinned `ItemPackets.cpp` readers, `ItemHandler.cpp` list
writer, `PlayerStorage.cpp` sell response, and `Player.cpp` buy notification.
The owner dossier additionally reviews trainer, bank, transfer, and auction
rows against native code and matching AzerothCore packet paths. wow_messages
definitions/generated codecs are pinned at the dossier revision; differences
are tracked as `ORACLE-035-VENDOR-LIST-EMPTY-TAIL`,
`ORACLE-035-AUCTION-COUNTED-RECORDS`, and native-only exclusion of sell's
unread optional `param` extension. `CMSG_REPAIR_ITEM` is a validated Bool<u8>:
native senders emit 0/1 and AzerothCore reads one octet.

Independent literal IDs, lengths, fields, and test paths are recorded in
[`tests/fixtures/spec_035/README.md`](../../tests/fixtures/spec_035/README.md),
[`tests/fixtures/spec_035/source-review.md`](../../tests/fixtures/spec_035/source-review.md),
and `tests/spec_035.rs`. The completed owner implements all 21 directions across 21 slots. `SMSG_TRAINER_BUY_SUCCEEDED` is implemented from matching operational AzerothCore and wow_messages contracts; native receiver is absent, and no native client-consumption claim is made. Tests cover exact bytes, strict prefixes, trailing bytes, both inventory-list branches, count boundaries, raw values, and arbitrary input. SPEC-035 canonical review supersedes the provisional status recorded at SPEC-070 delivery; this historical section is not a substitute for the row dossier.

## SPEC-036 provisional loot slice

Six selected rows now have provisional codecs under
`src/world/messages/loot/`: `CMSG_AUTOSTORE_LOOT_ITEM`, `CMSG_LOOT`,
`CMSG_LOOT_RELEASE`, `SMSG_LOOT_RESPONSE`, `SMSG_LOOT_RELEASE_RESPONSE`, and
`SMSG_LOOT_REMOVED`. Native sender/receiver findings are in the reviewed loot
sections above; AzerothCore readers/writers are `LootHandler.cpp:33–42,
287–323`, `Player.cpp:7968–7972, 8362–8385, 8394–8398`, and `LootMgr.cpp:963–
971, 974–1230`. Pinned wow_messages codecs and nested `LootItem` were compared.
`ORACLE-036-LOOT-ERROR` fixes the native zero-method error-only body against the
unconditional source tail.

Independent literal IDs, exact lengths and public tests are listed in
[`tests/fixtures/spec_036/README.md`](../../tests/fixtures/spec_036/README.md)
and `tests/spec_036.rs`. Tests include error-only/empty-success/multiple-item
responses, raw unknown fields, every representative strict prefix, trailing
bytes, u8 count maximum/max+1, infeasible count before allocation, and arbitrary
input. Native's 18-item presentation clamp is not a codec restriction. These
six rows were provisional at SPEC-070 delivery; full owner coverage and capture-level
evidence remained open at that point. Canonical follow-up completed under
[SPEC-036](../../specs/implemented/SPEC-036-loot-and-rolls.md): all 23 rows were
reviewed, 22 opcode slots have 23 directional codecs, and `0x0469` has a
bounded reviewed catalog-only disposition. See the
[canonical fixture dossier](../../tests/fixtures/spec_036/README.md) and
[native/source review](../../tests/fixtures/spec_036/native-review.md). This
historical section does not claim captures, client execution, or fuzz assurance.

## SPEC-050 canonical owner follow-up

SPEC-070 originally delivered a selected subset; SPEC-071 later supplied the
exploration-XP codec. Canonical SPEC-050 is now archived: twelve admitted
directional codecs cover twelve slots, while `0x03F7` and `0x04EC` have bounded
reviewed catalog-only dispositions. All 14 owner rows, exact four-source
findings, discrepancies, literal IDs, and limits are in the
[canonical evidence dossier](spec-050-review.md) and
[fixture index](../../tests/fixtures/spec_050/README.md). Public tests are
`tests/spec_050.rs`: 35 hand-authored independent bodies across 11 focused
tests.

Native receiver/sender findings in the faction tables above govern when
sources disagree. Secondary pinned AzerothCore comparisons:
`ReputationMgr.cpp::{SendInitialReputations,SendVisible,SendState,SendForceReactions}`
write native u32 counts/indices and record widths; `CharacterHandler.cpp`
`HandleSetFactionAtWar`, `HandleSetFactionInactiveOpcode`, and
`HandleSetWatchedFactionOpcode` read u32 indices and u8 toggles;
`Player.cpp::SendLogXPGain` branches on selector zero and emits canonical
recruit-a-friend 0/1; `MiscPackets.cpp::LevelUpInfo::Write` emits fourteen u32
words. AzerothCore output conventions and gameplay/table limits do not become
wire restrictions. It has no operational `0x0313` writer and no `0x04ED`
sender; those do not negate the native receivers.

Pinned wow_messages faction types incorrectly narrow reputation-list IDs to
u16, and standing/forced-reaction entries differ from native u32/u32 records.
Its XP selector/level declarations narrow raw words; strict Bool for the
recruit-a-friend field is overridden by native u8/nonzero behavior. Its empty
`SMSG_TOGGLE_XP_GAIN` declaration is also defective: native registered
`OnPlayerEvent` handler reads one raw u8 and uses zero/nonzero semantics.
`ORACLE-050`, `ORACLE-050-FORCED`, and the archived owner spec document these
corrections. `SMSG_SET_FACTION_ATWAR (0x0313)` remains native-only body evidence;
pinned AzerothCore has no operational writer and wow_messages has no body
declaration.

Public tests compare independent literal read/write bytes, exact sizes, strict
prefixes, trailing bytes, count feasibility, raw values and arbitrary inputs.
Local `make check` and required local quality gates pass. No fuzz assurance,
capture-level confirmation, client execution, native EOF policy, or hosted test
run is claimed. SPEC-070's broader selected-slice audit remains open only for
its other canonical owners; SPEC-050 is complete.

## SPEC-056 selected client-settings and account-data evidence

Eight SPEC-070-selected rows are owned by SPEC-056: `SMSG_TUTORIAL_FLAGS`
(`0x00FD`), `CMSG_SET_SELECTION` (`0x013D`), `SMSG_ACCOUNT_DATA_TIMES`
(`0x0209`), `CMSG_REQUEST_ACCOUNT_DATA` (`0x020A`), `CMSG_UPDATE_ACCOUNT_DATA`
(`0x020B`), `SMSG_UPDATE_ACCOUNT_DATA` (`0x020C`),
`SMSG_UPDATE_ACCOUNT_DATA_COMPLETE` (`0x0463`), and
`CMSG_READY_FOR_ACCOUNT_DATA_TIMES` (`0x04FF`). Exact native and two pinned
source locations are recorded above; each row was compared per direction and
conditional form.

- `SMSG_TUTORIAL_FLAGS`: native registered receiver consumes the complete body
  remainder, calculates a dynamic bit count, sizes the u32 backing arrays, and
  copies all bytes into both tutorial bitfields. This establishes an unprefixed
  variable-length bitmap body, including non-u32-aligned lengths. AzerothCore
  `WorldSession::SendTutorialsData` and wow_messages declare the conventional
  eight-u32/32-byte server output, but do not narrow native input acceptance.
- `CMSG_SET_SELECTION`: native `CGGameUI__SendTarget` (`0x00518DC0`),
  `CGGameUI__ClearTarget` (`0x005241B0`), and `CGGameUI__EnterWorld`
  (`0x00528010`) each send full u64 GUIDs. AzerothCore
  `HandleSetSelectionOpcode`, `MiscHandler.cpp:534–537`, reads `ObjectGuid`;
  wow_messages declares full Guid/u64.
- `SMSG_ACCOUNT_DATA_TIMES`: native and AzerothCore select timestamp words from
  only low eight raw mask bits. The lower-priority wow_messages Wrath
  `CacheMask::read` consumes all 32; `ORACLE-056-ACCOUNT-DATA-MASK` records the
  correction. Preserve upper mask bits but do not let them select extra words.
- `CMSG_REQUEST_ACCOUNT_DATA`: native `DownloadAccountData` sends one u32;
  AzerothCore `HandleRequestAccountData` reads one u32; wow_messages agrees.
- `CMSG_UPDATE_ACCOUNT_DATA`: native `UploadAccountData` sends type, raw
  timestamp word, declared decompressed size and compressed remainder;
  cross-function state traces timestamp word to the account-times server seed
  plus native increment. AzerothCore `HandleUpdateAccountData` reads the same
  three u32 fields and remainder. wow_messages' 3.3.5 declaration encodes the
  decompressed-size u32 through its compressed field helper. Size zero skips
  compression natively; receiver skips inflation on zero.
- `SMSG_UPDATE_ACCOUNT_DATA`: native `UpdateAccountData` reads u64 GUID, u32
  type, u32 timestamp, u32 declared size, then remainder. AzerothCore
  `HandleRequestAccountData` writes the same shape; wow_messages declaration
  and shared codec agree. For declared zero, native skips inflation; retain the
  remainder without imposing a zlib interpretation.
- `SMSG_UPDATE_ACCOUNT_DATA_COMPLETE`: native registered receiver reads two
  u32s; AzerothCore emits type and zero on erase/success; wow_messages declares
  two raw u32s.
- `CMSG_READY_FOR_ACCOUNT_DATA_TIMES`: native sender emits opcode with empty
  body; AzerothCore receiver ignores body; wow_messages declares empty body.

Pinned references are wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`
and AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`. These are synthetic
source-derived contracts, not captures. Independent fixtures, tests, strict
prefix/trailing behavior, compression limits and counts are in the SPEC-056
fixture dossier. No fuzz assurance or hosted run is claimed. The later owner
review completed the remaining ten rows and independently re-audited these eight;
see [`SPEC-056 final four-source dossier`](spec-056-review.md).

## Source comparison and remaining evidence boundary

`SMSG_SET_FACTION_ATWAR (0x0313)` is admitted based on this native registered
receiver despite missing operational body code in both pinned source trees. Its
literal regression is `REP-ATWAR-SERVER-RAW`; its native-only evidence remains
explicit in the canonical SPEC-050 dossier. All 35 owner fixtures and the other
corrected namespaces/widths are indexed in the fixture README and ORACLE-050
entries in [`KNOWN-ORACLE-BUGS.md`](../../specs/KNOWN-ORACLE-BUGS.md).

For other SPEC-070 rows, the native cache survey is a reproducible endpoint
locator census, not 67 additional body-layout reviews. Those canonical owners
must still meet SPEC-070's approved source-evidence policy: exact selected source
revision/path/function, complete field/condition/count contract, independent
literal fixture, and explicitly provisional status until owner review. If a
concrete native path is reviewed during implementation, record function/range
and findings in its canonical owner's dossier. Do not represent locator hits or
provisional fixtures as native confirmation. No new native disassembly, client
execution, packet capture, or hosted test run is claimed.
