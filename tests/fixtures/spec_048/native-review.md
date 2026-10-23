# SPEC-048 native and pinned-source review

## Scope, identities, and trace limits

Target is unmodified World of Warcraft 3.3.5a Windows x86 build 12340. Cached PE SHA-256 is `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`. Existing full LLVM 18.1.3 `.text` disassembly was reused; VMA `0x00401000`, size `0x005DD3B3`. Exact focused and exhaustive opcode-literal reports are under ignored `.upstream/native-12340/spec-048/`; reproduce them with the cache script documented in `.upstream/native-12340/README.md`. Reports are navigation data, not wire proof. No native binary execution, client capture, or server capture was used.

Pinned references:

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- AzerothCore WotLK `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.

Native instructions/control flow decide direction and layout. wowdecomp is reconstructed corroboration; its labels alone do not prove behavior. AzerothCore server policy and limits are not native client validity. wow_messages-generated enum/string/body-size rules are not native validity where native differs. Complete-body suffix rejection is this library's API contract; static handlers do not establish native transport packet boundaries, EOF behavior, or whether unread suffixes are tolerated.

## Native endpoint and field traces

All opcode registrations below were checked in native instructions, not inferred from names or opcode literals alone. `CGPlayer_C::PlayerInitializeMessageHandlers` at `0x006E87C0` installs the shared petition event handler for the responses routed through `Packet_Group_15` (`0x006DEEF0`); shutdown clears those registrations. `Packet_Group_15` compares opcode values and routes to the concrete readers. The petition query response is separately registered in `DBCache_RegisterHandlers` (`0x00635B40`; `0x01C7` → `ReceivePetition` at `0x00635390`). `CGPetitionInfo::InitializeGame` (`0x005CEC40`) separately registers `SMSG_OFFER_PETITION_ERROR` (`0x038F`) to `0x005CEA00`; shutdown clears it.

| Opcode / direction | Native route and body proof |
|---|---|
| `0x01BB` C→S | `CGPlayer_C::TalkToNpcPetition` (`0x006D2480`) writes the opcode then the full NPC GUID. Body: `u64 GUID`, 8 bytes. |
| `0x01BC` S→C | Registered `Packet_Group_15` branch at `0x006DEF2B` calls `CGPlayer_C::OnPetitionShowList` (`0x006D69F0`). The handler reads NPC GUID, `u8` count, then six `u32` words per entry. The safe accepted count is `0..=10` because native storage has ten records; body is `9 + 24*n`, maximum 249 bytes. The raw `u8` field width does not make counts above ten safe. |
| `0x01BD` C→S | `CGPlayer_C::BuyPetition` (`0x006D6B10`) writes the vendor GUID and calls `CGPetition::Pack` (`0x0098CF70`). Body is vendor GUID followed by complete petition record. |
| `0x01BE` C→S | `CGPlayer_C::RequestPetitionSignatures` (`0x006D6E00`) writes one full charter-item GUID. Body: 8 bytes. |
| `0x01BF` S→C | Registered `Packet_Group_15` branch at `0x006DEF21` calls `CGPlayer_C::OnPetitionShowSignatures` (`0x006D6D20`). Reads item GUID, owner GUID, `u32` petition/cache ID, `u8` count, then each signer GUID plus raw `u32`. Native allocates count-sized GUID and `u32` arrays and iterates the count (`0x006D6D58..0x006D6DA6`); body is `21 + 12*n`, `0 <= n <= 255`. |
| `0x01C0` C→S | `Script_SignPetition` (`0x005CF140`) writes charter GUID and one raw byte slot. Body: 9 bytes. |
| `0x01C1` S→C | `Packet_Group_15` branch (`0x006DEF53`/`0x006DEF6F`) calls `CGPlayer_C::OnSignedResults` (`0x006CEFD0`), which reads petition GUID, signer/player GUID, and raw `u32` result. Body: 20 bytes. |
| `0x01C2` C→S / S→C | `CGPetitionInfo::SetPetition` (`0x005CEEF0`) sends the petition GUID when declining the current petition. `Packet_Group_15` routes `0x01C2` through its `0x01C1`–`0x01C2` range branch to `CGPlayer_C::OnPetitionDecline` (`0x006CF140`), which reads one GUID. The native client therefore uses one 8-byte layout in both directions; semantic GUID role differs by direction. |
| `0x01C3` C→S | `Script_OfferPetition` (`0x005CF220`) writes a raw `u32`, petition GUID, and target-player GUID. Body: 20 bytes. The leading word varies by client path; no codec interpretation is inferred. |
| `0x01C4` C→S | Native senders establish two exact forms. `CGPlayer_C::TurnInGuildCharter` (`0x006DD3A0`) sends GUID-only bodies. `Script_TurnInPetition` (`0x005A2600`) sends GUID plus five `0xFFFFFFFF` words. `CGPlayer_C::TurnInArenaCharter` (`0x006DD680`) sends GUID plus five emblem words. Body is exactly 8 or 28 bytes; all five words are raw. |
| `0x01C5` S→C | `Packet_Group_15` branch at `0x006DEF49` routes to `CGPlayer_C::OnTurnInPetitionResults` (`0x006CF1A0`), which reads one raw `u32`. Body: 4 bytes. |
| `0x01C6` C→S | The native petition cache constructor is called at `0x009CB87C`; setup instructions push query opcode `0x01C6` at `0x009CB868` and requester-enabled before calling the `DBCache<CGPetition>` constructor (`0x00676860`). Generic `SendSingleQuery` (`0x00669060–0x006690D9`) loads the configured opcode from cache offset `0x3C`, writes that word and the record key via `CDataStore::Put`, writes the requester field when enabled, and sends. `GetRecord` supplies the petition key and callback GUID. `GetRecord` supplies the petition record key and item/requester GUID. Body: raw `u32` key plus full GUID, 12 bytes; do not treat source field name `guild_id` as native semantics. |
| `0x01C7` S→C | `DBCache_RegisterHandlers` registers `0x01C7` to `ReceivePetition` (`0x00635390`). The reader populates `CGPetition` through `Unpack` (`0x0098D090`), which reads the exact petition-record order below. |
| `0x01F2` C→S / S→C | `CGPlayer_C::TalkToTabardVendor` (`0x006D2500`) sends vendor GUID. Native registered handler `Packet_MSG_TABARDVENDOR_ACTIVATE` (`0x006CC560`) reads vendor GUID. Both directions use 8 bytes. |
| `0x02C1` C→S / S→C | `Script_RenamePetition` (`0x005CF450`) sends petition GUID and NUL-terminated name. `Packet_Group_15` routes `0x02C1` to `CGPlayer_C::OnPetitionRename` (`0x006DD270`), which reads the same fields. Body is GUID + raw CString. The native receive helper is passed a 96-byte local name buffer; this handler has no later body fields. Over-capacity input clears the local name and returns without action, not a parse error. The codec preserves variable-length raw CStrings without importing the generated body cap or gameplay name validation, and does not claim transport EOF behavior. |
| `0x038F` S→C | `CGPetitionInfo::InitializeGame` registers `Packet_SMSG_OFFER_PETITION_ERROR` (`0x005CEA00`). That active handler reads one full GUID and uses it as a name-cache lookup key. Body: 8 bytes. This is not catalog-only. No server sender is established by the client trace. |

All 16 owned opcode slots and 19 directional contracts have native body evidence. None qualify as catalog-only: each direction has an active sender or message-specific receiver, including `0x038F`, whose server sender remains unproven but whose native client receiver is active. No catalog-only disposition blocks SPEC-048.

For `0x01BC`, the identity-verified native disassembly at `0x006D69F0..0x006D6B05` shows GUID and byte-count reads at `0x006D69FE..0x006D6A14`, zeroing exactly `0xF0` bytes at static array base `0x00C9EB78` (`0x006D6A15..0x006D6A26`), then looping on the received count at `0x006D6A26..0x006D6A83`. Each iteration performs six `CDataStore::Get(uint32_t*)` calls (`0x0047B3C0`), advances the record pointer by `0x18`, and compares loop index against the original count; no ten-entry guard precedes the writes. The no-registrar path then calls `CGPetitionVendorInfo::ShowPetitionList` at `0x005A22A0`; its clamp at `0x005A22EB..0x005A22F5` (`count >= 10` becomes 10) runs after the array writes. The registrar path also follows the write loop. This establishes the ten-record native storage ceiling and makes `count > 10` unsafe for the supported client. The separate `0x01BF` receiver (`OnPetitionShowSignatures`, `0x006D6D20..0x006D6DFC`) reads the `u8` count, allocates `count * 8` bytes for GUIDs and `count * 4` bytes for raw words (`0x006D6D58..0x006D6D77`), then iterates while its byte index is below the count (`0x006D6D79..0x006D6DA6`); thus all 255 representable records fit its dynamic storage shape. Cached text locator: `.upstream/native-12340/client-12340.text.disassembly.txt`, lines 1,105,759–1,105,858 for showlist, 1,106,095–1,106,170 for signatures, and 642,969–642,991 for the later showlist display clamp; image digest and cache provenance are recorded above and in `.upstream/native-12340/README.md`. No new disassembly was generated.

### Petition record used by `0x01BD` and `0x01C7`

Native `CGPetition::Pack` (`0x0098CF70`) and `CGPetition::Unpack` (`0x0098D090`) establish this exact order:

```text
u32 record/cache ID
u64 owner GUID
CString title; client destination buffer 256 bytes including NUL
CString body text; client destination buffer 4096 bytes including NUL
u32 minimum signatures
u32 maximum signatures
u32 deadline
u32 issue date
u32 allowed guild ID
u32 allowed class mask
u32 allowed race mask
u16 allowed gender word
u32 allowed minimum level
u32 allowed maximum level
u32 choice-count word
CString choice text[10]; each client destination buffer 64 bytes including NUL
u32 MUID
u32 charter type
```

The `CGPetition` native structure in `Object/CGPetition.h` confirms buffer sizes and scalar offsets. `Pack` order, not structure-member order, controls the final `MUID`/charter-type wire order. Every string is raw bytes, not UTF-8. Native destination capacities include their terminators, so content maxima are 255, 4095, and 63 bytes. Public `PetitionTitle`, `PetitionBodyText`, and `PetitionChoiceText` types validate each content maximum before allocating their raw-byte storage; decoder and encoder/length checks also enforce native NUL-inclusive capacities. The codec preserves raw bytes and uses checked count/length arithmetic. Native minimum record is 74 bytes; maximum is 5,054 bytes. `CMSG_PETITION_BUY` adds its 8-byte vendor GUID: 82–5,062 bytes under these native storage capacities. These are derived native buffer bounds, not AzerothCore/gameplay caps.

Native shared `CDataStore::GetString` is at `0x0047B480` (`0x0047B480–0x0047B55D`). Its loop copies at most `maxChars`, including NUL; if capacity is exhausted first, it sets the reader position to `m_size + 1`, then clears the destination's first byte. In `CGPetition::Unpack`, that prevents successful reading of the remainder of an over-capacity record field, which is why record-string capacities are enforced as native read bounds.

## Pinned-source comparison

The table lists declaration and generated/manual codec by wow_messages path; Rust paths are relative to `wow_world_messages/src/world/`. AzerothCore files are relative to `src/server/game/`. wowdecomp paths in the final column are relative to `WoW/Source/`, except the shared helper under `Engine/Source/`. Each matching reader/writer/handler body was inspected; the table is not a claim that game policy is wire validation.

| Opcode | wow_messages declaration / codec | AzerothCore body path | wowdecomp reconstructed path(s) |
|---|---|---|---|
| `0x01BB` | `wowm/world/guild/cmsg_petition_showlist.wowm`; `shared/cmsg_petition_showlist_vanilla_tbc_wrath.rs` | `Handlers/PetitionsHandler.cpp::HandlePetitionShowListOpcode` | `Object/ObjectClient/Player_C.cpp::TalkToPetitionVendor` |
| `0x01BC` | `wowm/world/guild/smsg_petition_showlist.wowm`; `shared/smsg_petition_showlist_tbc_wrath.rs`, `shared/petition_showlist_tbc_wrath.rs` | `Handlers/PetitionsHandler.cpp::SendPetitionShowList` | `Object/ObjectClient/Player_C.cpp::OnPetitionShowList` |
| `0x01BD` | `wowm/world/guild/cmsg_petition_buy.wowm`; `wrath/cmsg_petition_buy.rs` | `Handlers/PetitionsHandler.cpp::HandlePetitionBuyOpcode` | `Object/ObjectClient/Player_C.cpp::BuyPetition`; `Object/CGPetition.cpp::Pack` |
| `0x01BE` | `wowm/world/guild/cmsg_petition_show_signatures.wowm`; `shared/cmsg_petition_show_signatures_vanilla_tbc_wrath.rs` | `Handlers/PetitionsHandler.cpp::HandlePetitionShowSignOpcode` | `Object/ObjectClient/Player_C.cpp::RequestPetitionSignatures` |
| `0x01BF` | `wowm/world/guild/smsg_petition_show_signatures.wowm`; `shared/smsg_petition_show_signatures_vanilla_tbc_wrath.rs`, `shared/petition_signature_vanilla_tbc_wrath.rs` | `Handlers/PetitionsHandler.cpp` petition signature response writer | `Object/ObjectClient/Player_C.cpp::OnPetitionShowSignatures` |
| `0x01C0` | `wowm/world/guild/cmsg_petition_sign.wowm`; `shared/cmsg_petition_sign_vanilla_tbc_wrath.rs` | `Handlers/PetitionsHandler.cpp::HandlePetitionSignOpcode` | `Ui/PetitionInfo_Scripts.cpp::Script_SignPetition` |
| `0x01C1` | `wowm/world/guild/smsg_petition_sign_results.wowm`; `shared/smsg_petition_sign_results_tbc_wrath.rs` | `Handlers/PetitionsHandler.cpp` sign-result writer | `Object/ObjectClient/Player_C.cpp::OnSignedResults` |
| `0x01C2` | `wowm/world/guild/msg_petition_decline.wowm`; `shared/msg_petition_decline_vanilla_tbc_wrath.rs` | `Handlers/PetitionsHandler.cpp::HandlePetitionDeclineOpcode` and decline response writer | `Ui/PetitionInfo.cpp` decline sender; `Object/ObjectClient/Player_C.cpp::OnPetitionDecline` |
| `0x01C3` | `wowm/world/guild/cmsg_offer_petition.wowm`; `shared/cmsg_offer_petition_tbc_wrath.rs` | `Handlers/PetitionsHandler.cpp::HandleOfferPetitionOpcode` | `Ui/PetitionInfo_Scripts.cpp::Script_OfferPetition` |
| `0x01C4` | `wowm/world/guild/cmsg_turn_in_petition.wowm`; `shared/cmsg_turn_in_petition_vanilla_tbc_wrath.rs` | `Handlers/PetitionsHandler.cpp::HandleTurnInPetitionOpcode` | `Object/ObjectClient/Player_C.cpp::TurnInGuildCharter`, `Object/ObjectClient/Player_C.cpp::TurnInArenaCharter`, `Ui/PetitionVendor_Scripts.cpp::Script_TurnInPetition` |
| `0x01C5` | `wowm/world/guild/smsg_turn_in_petition_results.wowm`; `shared/smsg_turn_in_petition_results_tbc_wrath.rs` | `Handlers/PetitionsHandler.cpp` turn-in result writers | `Object/ObjectClient/Player_C.cpp::OnTurnInPetitionResults` |
| `0x01C6` | `wowm/world/queries/cmsg_petition_query.wowm`; `shared/cmsg_petition_query_vanilla_tbc_wrath.rs` | `Handlers/PetitionsHandler.cpp::HandlePetitionQueryOpcode` | `DB/DBClient/DBCacheInstances.cpp::g_petitionCache`; `DB/DBClient/DBCache.h::SendSingleQuery` |
| `0x01C7` | `wowm/world/queries/smsg_petition_query_response.wowm`; `wrath/smsg_petition_query_response.rs` | `Handlers/PetitionsHandler.cpp::SendPetitionQueryOpcode` | `DB/DBClient/DBCacheInstances.cpp::ReceivePetition`; `Object/CGPetition.cpp::Unpack` |
| `0x01F2` | `wowm/world/guild/msg_tabardvendor_activate.wowm`; `shared/msg_tabardvendor_activate_vanilla_tbc_wrath.rs` | `Handlers/NPCHandler.cpp::HandleTabardVendorActivateOpcode` | `Object/ObjectClient/Player_C.cpp::TalkToTabardVendor`; `Object/ObjectClient/Player_C.cpp::Packet_MSG_TABARDVENDOR_ACTIVATE` |
| `0x02C1` | `wowm/world/guild/msg_petition_rename.wowm`; `shared/msg_petition_rename_vanilla_tbc_wrath.rs` | `Handlers/PetitionsHandler.cpp::HandlePetitionRenameOpcode` and rename echo | `Ui/PetitionInfo_Scripts.cpp::Script_RenamePetition`; `Object/ObjectClient/Player_C.cpp::OnPetitionRename`; `Engine/Source/Base/CDataStore.cpp::GetString` |
| `0x038F` | No petition-error wowm declaration or Rust codec at pinned revision. | `Opcodes.h/.cpp` list the opcode as `STATUS_NEVER`; no matching game sender/handler found. | `Ui/PetitionInfo.cpp::CGPetitionInfo::InitializeGame` registers `Packet_SMSG_OFFER_PETITION_ERROR`, which reads one GUID. |

`wowdecomp` corroboration is in `WoW/Source/Object/CGPetition.{cpp,h}`, `Object/ObjectClient/Player_C.cpp`, `Ui/{PetitionInfo.cpp,PetitionInfo_Scripts.cpp,PetitionVendor.cpp,PetitionVendor_Scripts.cpp}`, and `DB/DBClient/{DBCache.h,DBCacheInstances.cpp}`. Native disassembly controls where reconstructed comments or source candidates disagree.

### Adjudicated source discrepancies

1. **Query response choice strings:** pinned wowm and generated Wrath Rust model `unknown10` as a fixed ten-byte array. Native `CGPetition::Pack`/`Unpack` iterates ten `PutString`/`GetString` calls; AzerothCore emits ten empty C strings in its current writer. Empty strings happen to occupy ten zero bytes, but nonempty choice text has variable CString lengths. Codec uses ten independent bounded raw `WireCString`s.
2. **Petition record scalar preservation:** generated `SMSG_PETITION_QUERY_RESPONSE` narrows `charter_type` from `u32` through `u8` into a closed enum. Native reads a full `u32` into `m_staticType`; preserve all 32 bits. Sign and turn-in result fields are likewise read as raw `u32`, not restricted to common wowm enum values.
3. **Buy/query size limits:** generated buy reader caps body size at 3,142 bytes and generated query-response reader at 584 bytes, besides converting strings to UTF-8. Native record buffers permit a 5,054-byte record and 5,062-byte buy body. Local code follows native NUL-inclusive capacities and raw bytes; it does not copy these generated limits.
4. **Turn-in tail:** wowm/generated `CMSG_TURN_IN_PETITION` exposes only GUID. Native guild path emits GUID-only; native arena and petition-vendor paths emit GUID plus five `u32` values. AzerothCore reads the GUID for all requests and consumes five words in its arena-team branch; this server-side conditional corroborates, but does not establish, native client emission. Accept exactly 8- and 28-byte native forms; do not interpret all-ones sentinel words.
5. **Query key name:** wowm labels the leading query `u32` `guild_id`; native cache code writes a petition-record/cache key and a callback GUID. Preserve the first word raw and name it for cache-key use, not guild authorization or server-side ID policy.
6. **C strings and result catalogs:** generated Rust uses UTF-8 `String` and closed enum conversions; generated `MSG_PETITION_RENAME` also imposes a 9–264-byte body range. Native byte readers do not establish UTF-8 or reject unknown result/type words. `WireCString` and raw `u32` fields preserve them. `OnPetitionRename` passes a 96-byte local buffer to `GetString`, then returns if the helper cleared the name; native instructions at `0x006DD285–0x006DD296` and helper `0x0047B480–0x0047B55D` establish that 96 bytes limits the action buffer, not wire acceptance. With no later body fields or error result, the codec does not copy the generated 264-byte maximum and preserves variable-length raw CStrings. Independent public regressions `S048-02C1-RENAME-95` and `S048-02C1-RENAME-96` cover content at and above native action capacity. No arbitrary gameplay name policy is copied.
7. **`0x038F`:** absence of a wow_messages codec and AzerothCore's `STATUS_NEVER` do not prove native absence. Native client actively registers a handler and reads a full GUID; the row is implemented as `SmsgOfferPetitionError`, not catalog-only.
8. **`0x01BC` count ceiling:** wowm and its generated Wrath codec treat the `u8` count as allowing up to 255 records (generated size check reaches 6,153 bytes and reader reserves/iterates the declared count). AzerothCore's actual sender emits one petition for a tabard designer or three for an arena vendor; those outputs fit but do not express the client's maximum. Native `OnPetitionShowList` zeroes a fixed ten-record array and writes every received record before calling the later display helper, where count is clamped to ten. Preserve the 24-byte record layout and `u8` field, but validate `count <= 10` before feasibility/allocation/read; a larger value is unsafe for the supported client. This is a native-consumer storage constraint, not adoption of an AzerothCore cap.

No independent packet-byte test in either pinned source checkout was used as an oracle. Generated `to_test_case_string` support, where present, is generated from the same codec and is not an independent expected-byte fixture. AzerothCore bodies were inspected for field order/width and direction; its eligibility checks, name rules, interaction rules, and arena/guild policy are excluded from codec validity.

## Exhaustive literal-reference review

The cached exhaustive cross-reference has 363 instruction-immediate hits for the 16 numeric values. Counts below are from each retained `*-all-literals.txt`; all raw rows are retained in the [opcode-literal cross-reference](../../../.upstream/native-12340/opcode-literal-crossrefs.tsv), with per-opcode reports under `.upstream/native-12340/spec-048/`. The `direct route sites` column counts packet send/handler registration/clear literals identified in instructions; `0x01C2` shared dispatch is additionally established by the reviewed range branch in `Packet_Group_15` (`0x006DEF53–0x006DEF5E`), not by a standalone `0x01C2` immediate. The 0x01F2 literals in mirror-handler setup use a different helper (`0x004D5A80`), not `ClientServices::SetMessageHandler` (`0x006B0B80`), and are not tabard packets.

| Value | All immediate hits | Direct route sites | Hit disposition |
|---|---:|---:|---|
| `0x01BB` | 11 | 1 | One `TalkToNpcPetition` sender; remaining loot, vehicle, statistics, and unrelated numeric paths. |
| `0x01BC` | 15 | 3 | Seven push-, seven arithmetic-, and one compare-immediate hits. Petition group register/clear and direct `OnPetitionShowList` branch; remaining hash/file/math/loot/database paths. |
| `0x01BD` | 9 | 1 | One `BuyPetition` sender; remaining file, UI, loot, player-event, and database paths. |
| `0x01BE` | 11 | 1 | One signature-request sender; remaining trade, agreement, target-script, timing, and database paths. |
| `0x01BF` | 6 | 3 | Five push- and one compare-immediate hit. Petition group register/clear and direct signature-response branch; remaining trade/time/database paths. |
| `0x01C0` | 78 | 1 | One `Script_SignPetition` sender. Of 78 raw hits, 62 are arithmetic immediates, 9 comparisons, 3 moves, and the other push-immediates are outside packet construction. |
| `0x01C1` | 10 | 3 | Seven push-, two move-, and one arithmetic-immediate hit. Petition group register/clear and direct sign-result branch; remaining game-object/UI/party/loot/database paths. |
| `0x01C2` | 15 | 3 | Twelve push-, two move-, and one compare-immediate hit. Petition decline sender and group register/clear. Shared receiver branch is range arithmetic `0x01C1..0x01C2`; unrelated literals are other game/UI/database paths. |
| `0x01C3` | 8 | 1 | Six push- and two move-immediate hits. One `Script_OfferPetition` sender; remaining quest, binder, UI, agreement, and database paths. |
| `0x01C4` | 10 | 3 | Eight push- and two arithmetic-immediate hits. Three native turn-in sender paths; remaining party, pet, map, database, and unrelated numeric paths. |
| `0x01C5` | 9 | 3 | Eight push- and one compare-immediate hit. Petition group register/clear and direct turn-in-result branch; remaining mail/player-event/database paths. |
| `0x01C6` | 5 | 1 | Petition-cache constructor query opcode; generic `DBCache::SendSingleQuery` sends its configured field. Remaining hits are unrelated UI/database numeric values. |
| `0x01C7` | 153 | 2 | Two register/clear hits; 121 named `WowClientDB__*LoadRecords` references, one `StaticDBLoadAll` line-number argument, 25 unlabeled static DB/table-helper references, and four unrelated group/summon error-path immediates. |
| `0x01F2` | 6 | 3 | Tabard sender and player handler register/clear. Two mirror-handler hits call a distinct non-network helper; one raid-target script hit is unrelated. |
| `0x02C1` | 8 | 4 | Seven push- and one compare-immediate hit. Petition rename sender, group register/clear, and direct `Packet_Group_15` branch; remaining hits are unrelated UI/script/database paths. |
| `0x038F` | 9 | 2 | Petition error handler register/clear; spell-error constants are unrelated and do not enter petition message handling. |
| **Total** | **363** | **35** | Every raw hit is accounted for by instruction class and surrounding function/control flow; names and numeric values alone are not treated as proof. |

`StaticDBLoadAll` references in this range are source-line arguments to database load/reload calls, not packet IDs. In particular, its contiguous `0x01BB..0x01C7` values align with source line numbers; wowdecomp `DB/DBClient/DBClient.cpp::StaticDBLoadAll` confirms the call pattern. The 121 `0x01C7` `WowClientDB__*LoadRecords` hits and 25 unlabeled `0x00659...–0x00662...` references were reviewed as static database-record/helper paths; together with two route hits, one `StaticDBLoadAll` line argument, and four error/UI hits, they reconcile all 153 entries. The four `OnGroup*`/`OnSummonCancel` `0x01C7` push-immediates flow to error/UI reporting, not petition query dispatch. Direct dispatch proof comes from the handler registration and its target, not these numerically matching pushes.

## Accepted body contract and error boundaries

All GUIDs are full little-endian `u64`; scalar words are little-endian. Petition records keep raw CString bytes and raw numeric fields. Showlist/signature counts are `u8`, with fixed records of 24/12 bytes; showlist count is additionally limited to ten by the native client's fixed array, while signature count retains 0–255. Declared count feasibility is checked before allocation. Query response and buy strings respect native NUL-inclusive destination capacities 256/4096/64. `0x01C4` accepts only exact 8- and 28-byte bodies. All other complete bodies reject truncation and trailing bytes. Unknown result words, charter types, signature extras, emblem words, and leading offer/query words are retained. No guild/arena eligibility, authorization, name validation, inventory mutation, emblem-cost, or session policy belongs in these codecs.

The 26 independent fixture files and stable assertion IDs are listed in [README.md](README.md), including an independently specified 3,081-byte maximum-count signature body. They contain no captured identities or generated codec output. Public tests cover both directions for same-layout MSG forms, empty and populated counted records, raw/non-UTF-8 values, minimum petition records, the safe ten-entry showlist maximum and count-11 rejection, 255 signature entries, capacity overflow, every strict prefix where not another native layout, forbidden suffixes, and arbitrary inputs. No fuzz target exists; property testing is not fuzz assurance.