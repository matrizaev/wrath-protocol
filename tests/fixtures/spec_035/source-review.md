# SPEC-035 source and native review

Reviewed target: unmodified 3.3.5a client build 12340, SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
Pinned source revisions: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`;
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`. Native excerpts are
retained under `.upstream/native-12340/spec-035/`; see cache README and manifest.
Instruction addresses below are image virtual addresses. Function names identify
reviewed disassembly entries, not proof by name alone.

Evidence order: native control flow and byte operations first, exercised
AzerothCore reader/writer second, wow_messages declaration/manual codec third.
All integer fields are little-endian. This dossier records wire contracts only;
server gameplay checks, handler availability, and client UI limits are not codec
validity constraints. Literals are synthetic independent body bytes, not packet
captures. Public exact-byte tests are in `tests/spec_035.rs`.

## Row-by-row disposition

| Opcode / direction | Native build-12340 evidence and contract | AzerothCore comparison | wow_messages comparison | Fixture / disposition |
|---|---|---|---|---|
| `019E CMSG_LIST_INVENTORY` C→S | `CGPlayer_C__ShopFromMerchant` (`006DAF60–006DB00F`): selects `019E` at `006DAF9E`, writes full u64 vendor GUID, and calls `ClientServices::Send` at `006DAFDE`. Body 8 bytes. | `ItemPackets.cpp` `WorldPackets::Item::ListInventory::Read` reads one `ObjectGuid`; `NPCPackets::Hello::Read` is the shared one-GUID request reader. | `cmsg_list_inventory.wowm:3–7`, one GUID. Match. | `S035-019E-CS-LIST-INVENTORY-GUID-READ`; implemented. |
| `019F SMSG_LIST_INVENTORY` S→C | `OnVendorEvent` (`006DEFA0–006DF034`) dispatches to `CGPlayer_C__OnVendorInventory` (`006D9960–006D9B35`). After reading GUID and u8 count (`006D9995`), native compares count with `0x96` at `006D999C–006D99A1`; unsigned-above branches to the invalid-count path before the first record read at `006D9A60`. Thus count 150 is maximum; zero count reads one result u8; nonzero counts read eight u32 words per record. Length 10 for zero, else `9+32*n`, maximum 4,809. | `ItemHandler.cpp` `SendListInventory` writes same fields and zero-count result byte; `Creature.h:40` defines `MAX_VENDOR_ITEMS 150` as the SMSG limitation, and writer stops after 150 records (`ItemHandler.cpp:948–950`). | `smsg_list_inventory.wowm:39–46` omits zero-count tail and declares u8 count. Generated Wrath `smsg_list_inventory_tbc_wrath.rs::read_inner` reads any u8 count without a 150 check, with body-size upper bound 8201; `write_into_vec` narrows length to u8 and `size` has no 150 cap. Native and ACore establish 150 maximum; generated source accepts excess counts. No message-specific max-count fixture/test is present in pinned wow_messages. | `S035-019F-SC-LIST-INVENTORY-EMPTY-ERROR-READ`, `S035-019F-SC-LIST-INVENTORY-TWO-RAW-ITEMS-READ`, `S035-019F-SC-LIST-INVENTORY-MAX-COUNT-150-READ`, `S035-019F-SC-LIST-INVENTORY-MAX-COUNT-PLUS-ONE-151-READ`; implemented, see `ORACLE-035-VENDOR-LIST-EMPTY-TAIL` and `ORACLE-035-VENDOR-LIST-MAX-COUNT`. |
| `01A0 CMSG_SELL_ITEM` C→S | `CGPlayer_C__SellItem` (`006D2D40–006D2DD2`): writes `01A0` at `006D2D49`, then two full u64 values and u32 amount; `ClientServices::Send` at `006D2DA3`. Length 20. | `ItemPackets.cpp` `SellItem::Read` reads vendor GUID, item GUID, count. | `cmsg_sell_item.wowm:9–15` agrees. | `S035-01A0-CS-SELL-ITEM-RAW-COUNT-READ`; implemented. |
| `01A1 SMSG_SELL_ITEM` S→C | `OnVendorEvent` dispatches to `CGPlayer_C__OnSellResponse` (`006D1540–006D1622`): two full GUIDs and u8 result. Length 17. | `PlayerStorage.cpp` `SendSellError` writes same base when `param==0`; all pinned call sites use zero. Optional u32 branch is not read natively. | `smsg_sell_item.wowm:48–54` agrees on base; optional extension excluded. | `S035-01A1-SC-SELL-ITEM-RAW-RESULT-READ`; implemented. |
| `01A2 CMSG_BUY_ITEM` C→S | `CGPlayer_C__XBuyItem` (`006D2DE0–006D2E92`): writes `01A2` at `006D2DF5`, then full vendor GUID, two u32 item/slot words, u32 amount, u8 final field; `ClientServices::Send` at `006D2E62`. Length 21. | `ItemPackets.cpp` `BuyItem::Read` reads vendor, item, slot, count, unknown u8. | `cmsg_buy_item.wowm:11–19` agrees. | `S035-01A2-CS-BUY-ITEM-RAW-FIELDS-READ`; implemented. |
| `01A3 CMSG_BUY_ITEM_IN_SLOT` C→S | Unlabeled sender (`006D2EA0–006D2F61`): writes `01A3` at `006D2EB5`, then full GUID, two u32 words, full GUID, u8, u32; `ClientServices::Send` at `006D2F32`. Length 29. | `ItemPackets.cpp` `BuyItemInSlot::Read` matches those widths/order. | `cmsg_buy_item_in_slot.wowm:11–21` agrees. | `S035-01A3-CS-BUY-ITEM-IN-SLOT-READ`; implemented. |
| `01A4 SMSG_BUY_ITEM` S→C | Registered to `OnVendorEvent`; dispatch index 5 calls `CGPlayer_C__OnBuySucceeded` (`006CDD10–006CDD7A`): GUID plus three u32 fields. Length 20. | `Player.cpp` `BuyItemFromVendorSlot` writes same order. | `smsg_buy_item.wowm:3–12` agrees. | `S035-01A4-SC-BUY-ITEM-SUCCESS-READ`; implemented. |
| `01B0 CMSG_TRAINER_LIST` C→S | `CGPlayer_C__TalkToTrainer` (`006D1F20–006D1FBC`): writes `01B0` at `006D1F50`, then full u64 trainer GUID; `ClientServices::Send` at `006D1F8D`. Length 8. | `NPCPackets.cpp` `Hello::Read` reads one unit GUID; registration maps `CMSG_TRAINER_LIST` to `HandleTrainerListOpcode`. | `cmsg_trainer_list.wowm:3–7` agrees. | `S035-01B0-CS-TRAINER-LIST-GUID-READ`; implemented. |
| `01B1 SMSG_TRAINER_LIST` S→C | `PlayerInitializeMessageHandlers` registers `01B1` to `OnTrainerEvent` (`006E8677–006E8683`). `OnTrainerEvent` selects B1 at `006D8444–006D844A`; `CGPlayer_C__OnTrainerList` (`006D12C0–006D1537`) reads GUID u64, trainer type u32, count u32, then count rows. Each row: u32 spell, u8 state, three u32 cost/rank words, u8 required level, two u32 skill words, three u32 required-spell IDs: 38 bytes. At `006D1493–006D14A1`, it calls `CDataStore::GetString` (`0047B480–0047B55D`) with destination size `0x800`. Helper scans available bytes up to requested capacity and stops/consumes on NUL (`0047B4D0–0047B51D`); if capacity exhausts without NUL, it advances cursor beyond datastore end and clears destination byte zero (`0047B526–0047B554`). This establishes client-buffer behavior, not a protocol length cap or explicit rejection of overlong greetings; no codec cap inferred. Native exact-EOF behavior remains unestablished. | `NPCPackets.cpp` `TrainerList::Write` emits same header, 38-byte records, and greeting; `NPCPackets.h` names fields. ACore’s signed int32 words have same raw little-endian representation. | `smsg_trainer_list.wowm:28–36` and `TrainerSpell` definition agree on count/record/greeting shape. | `S035-01B1-SC-TRAINER-LIST-EMPTY-READ`, `S035-01B1-SC-TRAINER-LIST-TWO-SPELLS-READ`; implemented. Body length `16 + 38*n + greeting_bytes + 1`. |
| `01B2 CMSG_TRAINER_BUY_SPELL` C→S | `CGPlayer_C__TrainerBuySpell` (`00594DA0–00594E48`): writes `01B2` at `00594DCB`, then full trainer GUID and u32 spell ID; `ClientServices::Send` at `00594E19`. Length 12. | `NPCPackets.cpp` `TrainerBuySpell::Read` reads GUID and u32. | `cmsg_trainer_buy_spell.wowm:3–8` agrees. | `S035-01B2-CS-TRAINER-BUY-SPELL-READ`; implemented. |
| `01B3 SMSG_TRAINER_BUY_SUCCEEDED` S→C | Build-12340 `PlayerInitializeMessageHandlers` registers B1 and B4 to `OnTrainerEvent` (`006E8677–006E8694`), not B3; cached handler map has no B3 registration. `OnTrainerEvent` branches on B1 and B4 only (`006D8444–006D8453`). All seven raw B3 hits were reviewed in retained functions/windows: `00572D74`, `00572EA9`, `00572FAB`, `00575603`, and `006CC250` pass B3 as a `FrameScript_SignalEvent` event ID; `005876B2` passes it to `CGGameUI__DisplayError` (`005216F0`); `00634518` passes it as a `StaticDBLoadAll` table/key value. No native packet reader/send or registered client receiver. Native does not establish client consumption or body bytes; this absence does not contradict a server-to-client packet definition. | Pinned AzerothCore has operative server writers: `Trainer::BuySpell` calls `Trainer::SendTeachSucceeded` (`Trainer.cpp:114–117, 242–248`), which invokes `NPC::TrainerBuySucceeded::Write` (`NPCPackets.cpp:63–68`); `NPCHandler.cpp::SendBindPoint` (`326–329`) independently writes B3. `ObjectGuid.cpp:70–74` establishes `ObjectGuid` serialization as raw u64; writer then emits int32 spell ID. Both are 12-byte bodies. | `smsg_trainer_buy_succeeded.wowm:3–8` declares Guid + Spell; pinned generated `smsg_trainer_buy_succeeded_vanilla_tbc_wrath.rs` reads/writes u64 + u32 and enforces 12 bytes. Matches AzerothCore. Native is silent on body representation. | `S035-01B3-SC-TRAINER-BUY-SUCCEEDED-READ`; implemented from matching operational AzerothCore writer and wow_messages definition/codec. Explicit limitation: no build-12340 client receiver path is evidenced; codec models the defined S→C wire body and makes no claim that native client consumes it. |
| `01B4 SMSG_TRAINER_BUY_FAILED` S→C | Registered to `OnTrainerEvent` (`006E8688–006E8694`); branch B4 at `006D8450–006D8453` reads GUID u64, spell u32, reason u32 (`006D8455–006D8475`). Native presents only recognized reason values but consumes raw u32. Length 16. | `NPCPackets.cpp` `TrainerBuyFailed::Write` emits same words. Handler-reason enum is application behavior. | `smsg_trainer_buy_failed.wowm:15–20` declares typed reason; its enum narrowing is not applied. | `S035-01B4-SC-TRAINER-BUY-FAILED-READ`; implemented, raw reason retained. |
| `01B7 CMSG_BANKER_ACTIVATE` C→S | `CGPlayer_C__TalkToBanker` (`006D2340–006D23B7`): writes `01B7` at `006D2349`, then full banker GUID; `ClientServices::Send` at `006D2389`. Length 8. | `NPCPackets.cpp` `Hello::Read` reads one GUID; bank activation is listed among shared Hello opcodes. | `cmsg_banker_activate.wowm:3–7` agrees. | `S035-01B7-CS-BANKER-ACTIVATE-READ`; implemented. |
| `01B8 SMSG_SHOW_BANK` S→C | Registered to `OnPlayerEvent` at `006E8953–006E895F`; event branch `006E351B–006E353D` reads GUID u64 and passes it to bank display path. Length 8. | `BankPackets.cpp` `ShowBank::Write` emits banker GUID. | `smsg_show_bank.wowm:3–7` agrees. | `S035-01B8-SC-SHOW-BANK-READ`; implemented. |
| `01B9 CMSG_BUY_BANK_SLOT` C→S | `Script_PurchaseSlot` (`0057BBC0–0057BC89`): writes `01B9` at `0057BC47`, then full banker GUID; `ClientServices::Send` at `0057BC74`. Length 8. | `BankPackets.cpp` `BuyBankSlot::Read` reads banker GUID. | `cmsg_buy_bank_slot.wowm:3–7` agrees. | `S035-01B9-CS-BUY-BANK-SLOT-READ`; implemented. |
| `01BA SMSG_BUY_BANK_SLOT_RESULT` S→C | Registered to `OnPlayerEvent` (`006E8964–006E8970`); branch `006E353E–006E3570` reads one u32. Native UI branches for values below 3; all u32 values remain structurally readable. Length 4. | `BankPackets.cpp` `BuyBankSlotResult::Write` emits u32. ACore enum values 0–3 are not wire validation. | `smsg_buy_bank_slot_result.wowm:10–14` candidate numeric enum; retain raw u32. | `S035-01BA-SC-BUY-BANK-SLOT-RESULT-SUCCESS-READ`, `S035-01BA-SC-BUY-BANK-SLOT-RESULT-UNKNOWN-READ`; implemented. |
| `0256 CMSG_AUCTION_SELL_ITEM` C→S | `CGAuctionHouse__SellNextItem` (`0059BA80–0059BC8B`) writes opcode at `0059BA9E`, u32 item-record count, then loops over `(GUID u64, count u32)` records; sends at `0059BBD4`. `Script_StartAuction` (`0059F990–0059FD5A`) independently writes opcode at `0059FBFA` and sends at `0059FC66`; it emits one-record form: auctioneer GUID, count 1, item GUID/count, then bid/buyout/duration u32s. The fixed one-item body is 36 bytes; variable body is `24 + 12*n`. | `AuctionHouseHandler.cpp::HandleAuctionSellItem` reads auctioneer GUID, `itemsCount` u32, that many GUID/u32 pairs, then bid, buyout, duration. Its `MAX_AUCTION_ITEMS`, item-count, money, and eligibility checks are server policy, not wire caps. | `world/auction/cmsg/cmsg_auction_sell_item.wowm:11–19` declares the fixed one-item-shaped 3.3.5 form with `unknown1` and `unknown2`. Generated `wow_world_messages/src/world/wrath/cmsg_auction_sell_item.rs::read_inner` rejects every `body_size != 36`, then reads Guid, u32, Guid, and four trailing u32 words (`unknown2` plus bid/buyout/duration); `write_into_vec` emits the same fixed fields, and `size_without_header` returns 36. `world/wrath/opcodes.rs:704` routes opcode 0x0256 to that reader. Review found no message-specific 3.3.5 literal/test case: the `.wowm` declaration has no attached test, and generated `to_test_case_string` is only a formatter, not a test vector. Thus generated-code behavior confirms the fixed-size defect; it does not validate counted records. Native sender and exercised AC reader establish the repeated-record grammar. | `S035-0256-CS-AUCTION-SELL-ZERO-ITEMS-READ`, `S035-0256-CS-AUCTION-SELL-ONE-ITEM-READ`, `S035-0256-CS-AUCTION-SELL-TWO-ITEMS-READ`; implemented with native u32 count and repeated records. |
| `0282 CMSG_AUTOSTORE_BANK_ITEM` C→S | `CGPlayer_C__AutoStoreBankItem` writes `0282` at `006D2AB6`, then two u8 values (bag, slot) in order; `ClientServices::Send` at `006D2AF8`. Length 2. | `BankPackets.cpp` `AutoStoreBankItem::Read` reads u8 Bag, u8 Slot. | `cmsg_autostore_bank_item.wowm` declares two u8s; matches. | `S035-0282-CS-AUTOSTORE-BANK-ITEM-READ`; implemented. |
| `0283 CMSG_AUTOBANK_ITEM` C→S | `CGPlayer_C__AutoBankItem` writes `0283` at `006D2BA6`, then two u8 values (bag, slot) in order; `ClientServices::Send` at `006D2BE8`. Length 2. | `BankPackets.cpp` `AutoBankItem::Read` reads u8 Bag, u8 Slot. | `cmsg_autobank_item.wowm` declares two u8s; matches. | `S035-0283-CS-AUTOBANK-ITEM-READ`; implemented. |
| `0290 CMSG_BUYBACK_ITEM` C→S | `Script_BuybackItem` (`005855C0–005856C1`): writes `0290` at `0058567D`, then full vendor GUID and u32 slot; `ClientServices::Send` at `005856A8`. Length 12. | `ItemPackets.cpp` `BuybackItem::Read` reads GUID and u32 slot. | `cmsg_buyback_item.wowm:43–48` agrees. | `S035-0290-CS-BUYBACK-ITEM-RAW-SLOT-READ`; implemented; prior native/source dossier retained in SPEC-070 evidence. |
| `02A8 CMSG_REPAIR_ITEM` C→S | `Script_RepairAllItems` (`00585C90–00585F57`) writes NPC GUID, zero item GUID, u8 flag and sends at `00585F08`; four separately reviewed one-item paths send at `005D81C8`, `005D8801`, `005E890D`, and `005E8B93`, writing selected item GUID and trailing zero. Native senders emit 0/1 but establish no receive-side rejection. | `NPCHandler.cpp::HandleRepairItemOpcode:759–771` reads NPC GUID, item GUID, raw `uint8 guildBank` without validation. | `cmsg_repair_item.wowm:8–14` declares GUID, GUID, `Bool<u8>`; generated helper panics outside 0/1. Preserve raw u8 per native-silent / AC-reader evidence; do not copy bool narrowing. | `S035-02A8-CS-REPAIR-ITEM-GUILD-BANK-READ`, `S035-02A8-CS-REPAIR-ITEM-RAW-FLAG-READ`; implemented; see `ORACLE-035-REPAIR-RAW-OCTET`; native paths retained in SPEC-070 dossier. |

## Exhaustive opcode-literal census and dispositions

The identity-checked extractor was rerun for all 21 opcode names/values. Its
focused and all-literal reports read the handler map, function-name index,
focused opcode-immediate index, `ClientServices::Send` call index, and exhaustive
`opcode-literal-crossrefs.tsv`; all 377 matching immediate rows were reviewed
against the full `.text` listing. Per-opcode reports and their SHA-256 values are
retained in `.upstream/native-12340/spec-035/manifest.json`. Counts below are raw
literal collisions, not packet evidence. Only endpoints listed in the preceding
row table are admitted as wire paths.

| Opcode | Raw literal hits | Correlated wire endpoint(s) |
|---|---:|---|
| `019E` | 6 | `CGPlayer_C__ShopFromMerchant` opcode write at `006DAF9E` |
| `019F` | 5 | handler registration at `006E840C`; body reader is `CGPlayer_C__OnVendorInventory` |
| `01A0` | 23 | `CGPlayer_C__SellItem` opcode write at `006D2D49` |
| `01A1` | 14 | handler registration at `006E8442`; `OnVendorEvent` dispatches to `CGPlayer_C__OnSellResponse` |
| `01A2` | 15 | `CGPlayer_C__XBuyItem` opcode write at `006D2DF5` |
| `01A3` | 14 | unlabeled sender opcode write at `006D2EB5` |
| `01A4` | 21 | handler registration at `006E8431`; body reader is `CGPlayer_C__OnBuySucceeded` |
| `01B0` | 14 | `CGPlayer_C__TalkToTrainer` opcode write at `006D1F50` |
| `01B1` | 8 | handler registration at `006E867E`; `OnTrainerEvent` dispatches to `CGPlayer_C__OnTrainerList` |
| `01B2` | 11 | `CGPlayer_C__TrainerBuySpell` opcode write at `00594DCB` |
| `01B3` | 7 | no native packet sender, receiver registration, or body reader; all seven hits are disambiguated below |
| `01B4` | 18 | handler registration at `006E868F`; `OnTrainerEvent` reads the failure body |
| `01B7` | 18 | `CGPlayer_C__TalkToBanker` opcode write at `006D2349` |
| `01B8` | 20 | handler registration at `006E895A`; `OnPlayerEvent` reads the bank GUID |
| `01B9` | 6 | `Script_PurchaseSlot` opcode write at `0057BC47` |
| `01BA` | 7 | handler registration at `006E896B`; `OnPlayerEvent` reads the result word |
| `0256` | 9 | `CGAuctionHouse__SellNextItem` and `Script_StartAuction` opcode writes at `0059BA9E` and `0059FBFA` |
| `0282` | 5 | `CGPlayer_C__AutoStoreBankItem` opcode write at `006D2AB6` |
| `0283` | 3 | `CGPlayer_C__AutoBankItem` opcode write at `006D2BA6` |
| `0290` | 7 | `Script_BuybackItem` opcode write at `0058567D` |
| `02A8` | 146 | five actual opcode writes, enumerated in exhaustive `0x02A8` disposition below |

Every remaining hit was rejected as a wire endpoint by its instruction/dataflow
and direct callee, not by its numeric value or function name alone. The reviewed
false-positive classes are: `StaticDBLoadAll` table/key operands; message
handler registration/clear calls (which identify a handler but do not encode or
parse its body); `FrameScript_SignalEvent` event IDs; `CGGameUI__DisplayError`
error arguments; assertion/diagnostic arguments; and ordinary local helper,
lookup, allocation, arithmetic, copy-length, stack-size, or game/UI values.
These paths do not reach the reviewed packet writer, body reader, or a correlated
`ClientServices::Send` body construction. In particular, the `01B4` hit at
`006D1596` is a local sell-response UI error value, and `OnPlayerEvent` literal
hits call `CGGameUI__DisplayError` (`005216F0`) rather than parsing those
client-originated opcodes. Full disassembly offsets, call contexts, and the
individual unrelated hit instructions remain available in each retained report;
no universal nonexistence claim follows from the census.

The extractor's same-function `ClientServices::Send` correlation is deliberately
only a lead; every reported callsite was checked against its buffer writes. The
matching sender calls are recorded in the row table above (the unlabeled `01A3`
path sends at `006D2F32`). Nonmatching candidates do not carry the queried
literal into that send: `0059BBD4` constructs `0256`; `005D8801` constructs
`02A8`; `006D2DA3` constructs `01A0`; `005A01D5` constructs `0102` although its
function separately uses `01A2` as a script-event ID; `005A18C9` constructs
`026F`; `006D546C` and `006D5665` construct `015F`; `005755BC` and `0057565E`
construct `027F` and `0321`; `0080306B`, `00803458`, and `008034E0` construct `048D`, `0136`, and `026B`
respectively in `Spell_C_CancelActiveSpell`, separate from `01B8`'s player-event
receive path; and `0056FEBA` is a mail-command send using its local command
state, not the `01B4` value found in sell-response UI logic.
`005E871F` constructs `0268`, not `02A8`. The candidate callsite lists and exact
contexts are retained in each per-opcode report.

The seven B3 hits are: five `FrameScript_SignalEvent` event IDs at `00572D74`,
`00572EA9`, `00572FAB`, `00575603`, and `006CC250`; a `CGGameUI__DisplayError`
argument at `005876B2`; and a `StaticDBLoadAll` table/key value at `00634518`.
None is packet serialization or receive dispatch. `005216F0` is
`CGGameUI__DisplayError`, not an assertion routine.

## Exhaustive `0x02A8` literal-hit disposition

The cached all-instruction report contains 146 immediate hits. All 81 arithmetic
hits are non-opcode operands: 76 are `subl $0x2a8, %esp` local stack allocations;
the other five are pointer/record-size arithmetic, including the `SpellRec` stride
at `0x006608DD`. Of 65 `pushl $0x2a8` hits, 54 pass the value to `0x004CFBB0`,
whose instructions use it as byte-copy length; three pass it to stack-probe helper
`0x0040BB80`; two pass it to `AssertAndCrash` (`0x0095D980`) in `SpellRec` record
processing; and one passes it to diagnostic wrapper `0x005326D0`. The remaining
five are actual opcode writes through the four-byte buffer writer at
`0x0047B0A0`: `Script_RepairAllItems` (`0x00585EBF`),
`Script_PickupContainerItem` (`0x005D8184`), `Script_UseContainerItem`
(`0x005D87C0`), `CGCharacterInfo__PickupItem` (`0x005E88CC`), and
`CGCharacterInfo__UseItem` (`0x005E8B4A`). Their corresponding repair send calls
are `0x00585F08`, `0x005D81C8`, `0x005D8801`, `0x005E890D`, and `0x005E8B93`;
`CGCharacterInfo__PickupItem` also has a separate `0x0268` send at `0x005E871F`.
Thus the many numeric collisions do not imply additional repair routes. The
reproducible [cached report](../../../.upstream/native-12340/spec-035/02A8-CMSG_REPAIR_ITEM-all-literals.txt)
contains these hits; extractor provenance and PE identity are recorded in the
[cache manifest](../../../.upstream/native-12340/spec-035/manifest.json).

## Implementation and test contract

All 21 admitted message directions have public codecs. `SMSG_LIST_INVENTORY` accepts at most 150 records; independent `list-inventory-150-items.hex` proves the maximum body (4,809 bytes), and `list-inventory-151-count.hex` proves count 151 fails before record reads. The auction zero-count form is independently represented by the hand-authored 24-byte `S035-0256-CS-AUCTION-SELL-ZERO-ITEMS-READ` fixture; it has no records and contains the required three-u32 suffix. The repair raw-flag fixture independently records `0xFE`; its public test also iterates every u8 value. `01B3` uses the matching
pinned AzerothCore writer and wow_messages layout because native evidence is
silent on body shape; its absent native receiver remains an explicit limitation,
not a reason to omit a defined server-to-client body. Counted trainer and auction readers check record-size feasibility with checked
arithmetic against remaining bytes before reserve/iteration, use
fallible reserve, require a greeting NUL within supplied body (without the
native UI-buffer cap), reject truncation and trailing bytes, and retain
unknown raw u32/u8 values. Auction records have no application-defined count
cap. Each complete decoder has literal read/write/length tests and all strict
prefixes plus trailing-byte checks. Structured and arbitrary-input property
tests cover both counted decoders. Synthetic fixtures are not captures. No fuzz
target or fuzz assurance is claimed.

The earlier nine SPEC-070 provisional codecs are now included in SPEC-035 owner
coverage; their detailed native findings remain linked in
[`docs/evidence/spec-070-native-review.md`](../../../docs/evidence/spec-070-native-review.md).
