# SPEC-036 native-first wire review

Target: unmodified WoW 3.3.5a Windows 386 build 12340. Client image SHA-256:
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Reviewed source revisions: wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`; AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`.

Reusable extracts are under
[`.upstream/native-12340/spec-036/`](../../../.upstream/native-12340/spec-036/).
Regenerate from identity-checked cached inputs with
`python3 .upstream/native-12340/cache-spec-036-evidence.py`; no new
client-disassembly run is needed. The complete manifest records input and
extract hashes, exact half-open ranges, and the limits of static evidence.

Evidence priority: reviewed build-12340 native paths control; applicable,
exercised AzerothCore readers/writers corroborate or resolve semantics; pinned
wow_messages declarations/codecs/tests are comparison candidates, not native
proof. `STATUS_NEVER`, missing handlers, enum names, and opcode names do not
make native-valid representations invalid. No captures, live-client
execution, packet-boundary evidence, EOF policy, or trailing-byte policy is
claimed.

## Admitted message-direction contracts

Lengths below are complete payload-body lengths, excluding world framing.
Integers are little-endian. Raw values and unknown bits stay raw unless a wire
invariant requires validation.

| Opcode / direction | Native path and selected contract | AzerothCore / wow_messages comparison |
| --- | --- | --- |
| `0108` C→S `CMSG_AUTOSTORE_LOOT_ITEM` | `AutoStoreLootItem.asm`: sender writes one u8 slot. Body 1. | `LootHandler.cpp::HandleAutostoreLootItemOpcode` reads u8; pinned `cmsg_autostore_loot_item.wowm` agrees. |
| `0109` C→S `CMSG_STORE_LOOT_IN_SLOT` | `PutLootInSlot.asm` (`006D2CA0..006D2D3C`) writes opcode `0109`, then calls the proven one-byte writer three times: computed slot index, then two caller-supplied octets. Body 3; meanings remain unassigned raw octets. | AzerothCore catalog marks `STATUS_NEVER`/`Handle_NULL`; no matching wowm declaration or reader. Native sender controls admission and width; do not invent field semantics. |
| `015D` C→S `CMSG_LOOT` | `LootCorpse.asm` and `LootUnit.asm` construct opcode `015D` and append full u64 GUID. Body 8. | `LootHandler.cpp::HandleLootOpcode` reads full `ObjectGuid`; `cmsg_loot.wowm` agrees. |
| `015E` C→S `CMSG_LOOT_MONEY` | `LootMoneySender.asm` constructs opcode `015E` with no payload append. Body 0. | `HandleLootMoneyOpcode` consumes no body; `cmsg_loot_money.wowm` declares empty body. |
| `015F` C→S `CMSG_LOOT_RELEASE` | `CloseLootSender.asm` and response-driven release path send full u64 GUID. Body 8. | `HandleLootReleaseOpcode` reads full `ObjectGuid`; `cmsg_loot_release.wowm` agrees. |
| `0160` S→C `SMSG_LOOT_RESPONSE` | `LootEventDispatcher.asm` routes to `LootResponseHandler.asm` (`006D53B0..006D5827`). Reads full GUID and method u8. Method 0 reads one error u8 and returns through error handling. Any nonzero method reads gold u32, count u8, then count records of 22 bytes: slot u8, five u32 item words, slot-type u8. Lengths: error 10; success `14 + 22*n`. | `Player::SendLootError` writes only GUID, `LOOT_NONE`, error; normal `Player::SendLoot` writes success tail. `LootMgr.cpp::operator<<(ByteBuffer&, LootItem const&)` writes item id/count/display/suffix/property; caller adds slot before and slot-type after. wowm puts success fields after the error conditional unconditionally; native and AC reject that candidate. See `ORACLE-036-LOOT-ERROR`. |
| `0161` S→C `SMSG_LOOT_RELEASE_RESPONSE` | Dispatcher routes to `LootReleaseResponseHandler.asm`; full GUID then raw u8 result. Body 9. | `Player::SendLootRelease` writes GUID plus observed result 1; `smsg_loot_release_response.wowm` agrees on widths. Preserve other raw result bytes. |
| `0162` S→C `SMSG_LOOT_REMOVED` | Dispatcher routes to `LootRemovedHandler.asm`; one raw slot u8. Body 1. | `Player::SendNotifyLootItemRemoved` writes u8; `smsg_loot_removed.wowm` agrees. |
| `0163` S→C `SMSG_LOOT_MONEY_NOTIFY` | Dispatcher routes to `LootMoneyNotifyHandler.asm`; reads amount u32 then raw u8. Body 5. | `LootHandler.cpp` writers emit u32 plus u8. wowm calls second byte `Bool`; native does not validate canonical 0/1, so codec preserves all byte values. |
| `0164` S→C `SMSG_LOOT_ITEM_NOTIFY` | Dispatcher routes to `LootItemNotifyHandler.asm` (`006CED80..006CEDCF`): full u64 GUID, two raw u8 values, raw u32, NUL-terminated byte string. The reader helper receives destination capacity `0x40`; this is native consumer buffer behavior, not an evidenced wire maximum. Codec imposes no 64-byte application cap and requires terminator. | AzerothCore server-opcode table says `STATUS_NEVER`; no matching writer or wowm declaration. Native registered receiver and sequential reads establish direction and field widths. Semantics of the two bytes/word/text remain raw. |
| `0165` S→C `SMSG_LOOT_CLEAR_MONEY` | Dispatcher routes to the coin-cleared path without reading payload. Body 0. | `Player::SendNotifyLootMoneyRemoved` sends empty packet; `smsg_loot_clear_money.wowm` agrees. |
| `01FB` C→S `MSG_RANDOM_ROLL` | `RandomRollClientSender.asm` constructs opcode and appends minimum u32 and maximum u32. Body 8. Native argument checks are script policy, not codec restrictions. | `msg_random_roll_client.wowm` and AzerothCore agree. |
| `01FB` S→C `MSG_RANDOM_ROLL` | Registered to `OnPlayerEvent`. `RandomRollServerEventHandler.asm` plus `PlayerEventDispatchTables.asm`: opcode index `01FB - 0112 = 00E9`; byte at `006E42DD` selects dispatch id `0x16`; table entry at `006E41E8` reaches `006E37AF`. That path reads three u32 words then a full u64 GUID. Body 20. | `msg_random_roll_server.wowm` and the corresponding AzerothCore writer agree: minimum, maximum, result, roller GUID. Client and server forms are distinct. |
| `029E` S→C `SMSG_LOOT_ALL_PASSED` | Dispatcher jump table routes to `LootRollAllPassedHandler.asm`; full GUID, slot u32, item u32, random-property u32, random-suffix u32. Body 24. | `Group::SendLootAllPassed` and `smsg_loot_all_passed.wowm` agree on order. |
| `029F` S→C `SMSG_LOOT_ROLL_WON` | Dispatcher routes to `LootRollWonHandler.asm`; full source GUID, slot/item/suffix/property u32s, full winner GUID, roll u8, vote u8. Body 34. | `Group::SendLootRollWon` and `smsg_loot_roll_won.wowm` agree. Vote remains raw. |
| `02A0` C→S `CMSG_LOOT_ROLL` | `LootRollRequestSender.asm` constructs opcode `02A0`, writes full item GUID, slot u32, vote u8. Body 13. No client receiver is registered for this C→S message. | `LootHandler.cpp::HandleLootRollOpcode` and `cmsg_loot_roll.wowm` agree. Vote is preserved raw, not closed to application choices. |
| `02A1` S→C `SMSG_LOOT_START_ROLL` | Dispatcher routes to `LootRollStartHandler.asm`. Reads full GUID, seven u32 words, then raw flags u8. Body 37. Seven words follow AzerothCore order: map, slot, item, suffix, property, item count, countdown. | `Group.cpp::SendLootStartRoll` and `SendLootStartRollToPlayer` write seven words, including `itemCount`. wowm `smsg_loot_start_roll.wowm` omits that word and yields 33-byte candidate; native reads seven words and AC writer confirms 37. See `ORACLE-036-LOOT-START-ROLL-COUNT`. |
| `02A2` S→C `SMSG_LOOT_ROLL` | Dispatcher routes to `LootRollHandler.asm`; full source GUID, slot u32, full player GUID, item/suffix/property u32s, roll/vote/auto-pass u8s. Body 35. | `Group::SendLootRoll` and `smsg_loot_roll.wowm` agree on order/width. Keep all three bytes raw. |
| `02A3` C→S `CMSG_LOOT_MASTER_GIVE` | `GiveMasterLootSender.asm` writes full loot GUID, slot u8, full recipient GUID. Body 17. No client receiver is registered for this C→S message. | `LootHandler.cpp::HandleLootMasterGiveOpcode` and `cmsg_loot_master_give.wowm` agree. |
| `02A4` S→C `SMSG_LOOT_MASTER_LIST` | Dispatcher routes to `LootRollMasterLootHandler.asm`; count u8 followed by count full u64 GUIDs. Body `1 + 8*n`; native u8 count supports 0..255, with no codec narrowing to current roster size. | `Group.cpp::MasterLoot` writes u8 count and full GUIDs; `smsg_loot_master_list.wowm` agrees. |
| `03F9` S→C `SMSG_LOOT_LIST` | `OnLootList.asm` reads full source GUID, then `LootListPackedGuidHelper.asm` reads two packed GUIDs. | `Group::SendLooter`, `Unit.cpp` empty-list path, and `smsg_loot_list.wowm` agree. Both packed GUIDs are independently decoded; native packed-GUID reader is retained. |
| `0409` C→S `CMSG_OPT_OUT_OF_LOOT` | `SetOptOutOfLoot.asm` constructs opcode and writes one raw u32. Body 4; do not narrow to bool. | `GroupHandler.cpp` reads u32; `cmsg_opt_out_of_loot.wowm` agrees on width. |
| `04FD` S→C `SMSG_LOOT_SLOT_CHANGED` | Dispatcher routes opcode directly to `LootSlotChangedHandler.asm` (`006D58D0..006D59D5`). Reads full GUID, slot u8, then five u32 words in order. Body 29; meanings stay raw. | AzerothCore server-opcode table says `STATUS_NEVER`; no writer or wowm declaration. Native registered receiver plus complete instruction path establish layout. |

## `0x0469` reviewed catalog-only disposition

`SMSG_DYNAMIC_DROP_ROLL_RESULT` has no native client registration or dispatch
case in the reviewed handler map/control flow, and no native sender correlation
was found. Its two raw immediate hits are retained as complete containing
functions in `DynamicDropLiteralFalsePositive-RaidRoster.asm` and
`DynamicDropLiteralFalsePositive-AddonState.asm`; one is a raid-roster
DB2/data lookup key and the other is add-on state, not a transport call. These
are false-positive literal matches, not packet evidence. Pinned AzerothCore
`Opcodes.cpp:1260` catalogs the opcode as `STATUS_NEVER`; no production writer
was found. Pinned wow_messages has no matching declaration. Decision: retain
catalog slot as `REVIEWED_CATALOG_ONLY`, with no payload codec and no claim
that an arbitrary server implementation could never send it.

## Oracle decisions and fixture assurance

- `ORACLE-036-LOOT-ERROR`: native error branch plus AC error writer override
  wowm's unconditional success tail. Independent body fixture
  `LOOT-ERROR-DIDNT-KILL-10B` is exactly ten bytes.
- `ORACLE-036-LOOT-START-ROLL-COUNT`: native seven-word read plus AC writer
  override wowm's six-word candidate. Independent 37-byte fixture
  `S036-02A1-SC-LOOT-START-ROLL-37B` includes distinct values for each word.
- `tests/fixtures/spec_036/README.md` identifies every independent synthetic
  exact-byte fixture. `tests/spec_036.rs` checks each codec through public
  APIs, exact encoded bytes/lengths, all strict prefixes of representative
  layouts, trailing bytes, raw unknown values, conditional branches, count
  feasibility, count 255/max+1, packed-GUID behavior, and arbitrary inputs.
  Named oracle corrections have exact expected-byte regressions. No fixture is
  emitted by a codec or upstream encoder.
- Native client truncation/remainder behavior is not adopted as codec EOF
  policy. This layer decodes complete bodies and rejects trailing bytes;
  callers needing prefix/stream handling use the shared explicit reader APIs.
- Decoder fuzz targets are not yet present; property/arbitrary-input tests are
  not fuzz assurance. No native capture or client-run assurance is claimed.
