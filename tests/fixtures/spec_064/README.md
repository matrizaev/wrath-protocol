# SPEC-064 implementation-stage catalog evidence

This dossier records bounded row-by-row dispositions for 65 catalog-only entries, eight initial native endpoint/body candidates, and resolved contracts for the implemented source-evidenced rows. Five candidate rows now have typed routes: `0x0017`, `0x01E1`, `0x0295`, and `0x03C0` use new diagnostic codecs; `0x039B` reuses SPEC-017's item-record codec through shared native parser. All 65 previously provisional catalog rows now have bounded `ReviewedCatalogOnly` dispositions; three earlier shared-handler/stub cases retain their own bounded dispositions. All 68 remain codec-free. No body, empty-layout, traffic-absence, capture, or full-coverage claim is made.

## Evidence pins and limits

- wowdecomp: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- A focused build-12340 static-index review was performed for each row in `catalog-row-review.tsv`; bounded index evidence is not universal sender/receiver proof. The `0x0017` dynamic-opcode sender below demonstrates why missing filtered-index hits cannot prove endpoint absence.

## `0x000C CMSG_DEBUG_CHANGECELLZONE`

- Direction remains catalog metadata C→S; no native sender or body contract is admitted. This bounded status does not establish absence or an empty body.
- wowdecomp `WoW/Source/Net/Types.h:20` names the enum only; exact-name search found no matching sender, handler, reader, or writer. AzerothCore `Opcodes.h:42` / `Opcodes.cpp:143` register `STATUS_NEVER` / `WorldSession::Handle_NULL`; no reader/writer was found. No matching wow_messages body declaration was found.
- The focused native protocol-context immediate index (`.upstream/native-12340/opcode-immediate-reference-index.tsv`) contains 91 references for value `0x000C`. Review classified them as stack cleanup/allocation, unrelated connection/graphics/socket uses, or non-packet byte comparisons; none establishes a message-specific sender or receiver. The handler map has no direct `0x000C` registration. This is bounded index evidence, not proof of universal absence.
- The row now has bounded `ReviewedCatalogOnly` status and no codec. Do not infer absent native applicability, empty body, or no traffic; reopen if concrete endpoint/body evidence appears.

A secondary pass over the filtered native opcode-immediate index found 55 hits across nine values (`0x0017`, `0x001F`, `0x0024`, `0x0025`, `0x0028`, `0x002E`, `0x002F`, `0x0030`, `0x0400`). The `0x0017` dynamic-opcode sender is now implemented from its native source. The other hits resolve to connection lifecycle/auth constants, stack/frame sizes, Rain rendering values, character-create state/logging, result-byte comparison, client-stamp ASCII checks, and 1 KiB buffer limits; no additional body contract was admitted. Function-name candidate review also adjudicated `0x0028`/`0x0221` cooldown/force-animation name collisions, `0x02B5`/`0x02B6` generic script names, and `0x04CA` profile-file helpers. All 65 row outcomes, hit counts, source comparisons, and bounded dispositions appear in [`catalog-row-review.tsv`](../spec_068/catalog-row-review.tsv). Zero filtered hits do not prove endpoint absence; no row receives an empty-body or traffic-absence claim.

## Focused native route/body candidates; five routes admitted

The eight initial rows have concrete native endpoint or body-path evidence. Four now have dedicated diagnostic codecs and one reuses SPEC-017's item parser. The three remaining handler/stub rows received bounded nonblocking dispositions below; native receive paths do not prove server production. AzerothCore marks both client requests `STATUS_NEVER` / `Handle_NULL` and all listed server messages `STATUS_NEVER`; that does not negate client-side native evidence.

| Opcode | Build-12340 evidence | Pinned wowdecomp comparison | Remaining contract gap |
| --- | --- | --- | --- |
| `0x0017 CMSG_BOT_DETECTED2` | At `0x006B5220`, native code writes a computed first dword, then `0x2BD76673`, then sends the datastore. The PE static word at VA `0x00A31160` is `0x4C`; native code subtracts `0x35`, yielding opcode `0x17`. | `FriendList.cpp:2096–2101` builds `CMSG_BOT_DETECTED2` plus `0x2BD76673`; `Client.cpp:2215–2220` shows shared two-u32 sender. | Two-word client codec and synthetic fixture implemented. Server-side semantics and native suffix/EOF policy remain unproven. |
| `0x01E1 SMSG_COOLDOWN_CHEAT` | Registration `0x008101A1` routes to `0x00804110`; handler reads exactly one 8-byte datastore value via helper `0x0047B400`, then compares it with player/pet GUIDs. | `Spell_C.cpp:4454–4473` reads `WOWGUID` and clears cooldown state; registration at line 715. | Full-GUID typed codec and synthetic fixture implemented. Native suffix/EOF policy and server writer remain unproven. |
| `0x0295 SMSG_TEST_DROP_RATE_RESULT` | Registration `0x006E8C68` routes to `OnLootEvent` (`0x006D84F0`); opcode branch calls bounded string reader `0x0047B480` with capacity `0x400`. | `Player_C.cpp:4000–4005` reads a string into `char[1024]` and writes it to console; handler registration at line 4548. | Raw NUL-terminated codec with 0x400-byte wire maximum and synthetic fixture implemented. Native suffix/EOF behavior remains unproven. |
| `0x039B SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE` | Registration `0x00635C36` routes to `ReceiveSingleItem` (`0x006354D0`). | `DBCacheInstances.cpp:231–233` passes datastore to `g_itemDBCache.AddItems(msg, true)`; registration at line 452. | Same handler and `AddItems(single=true)` parser as `0x0058`; route reuses SPEC-017 item codec and independent body fixture. |
| `0x03A9 SMSG_IGNORE_REQUIREMENTS_CHEAT` | Registration `0x006E8A39` routes to shared `OnPlayerEvent` (`0x006E2E90`). | `Player_C.cpp:4516` registers `Packet_Group_9`; its bounded switch has no matching case and default returns 0. | Bounded reviewed catalog-only/nonblocking; no body or empty-layout claim. |
| `0x03C0 CMSG_BOT_DETECTED` | Native sender at `0x00403FC0` writes opcode `0x03C0`, three byte fields, and a 20-byte array before `ClientServices::Send2`. Sender is guarded by a bot-check path. | `Client.cpp:2104–2159` computes SHA1 and writes three check bytes plus 20-byte digest. | Three-octet plus 20-byte client codec and synthetic fixture implemented. Gate conditions, traffic, digest semantics, and native suffix/EOF policy are not claimed. |
| `0x0406 SMSG_IGNORE_DIMINISHING_RETURNS_CHEAT` | Registration `0x006E8A4A` routes to shared `OnPlayerEvent` (`0x006E2E90`). | `Player_C.cpp:4517` registers `Packet_Group_9`; its bounded switch has no matching case and default returns 0. | Bounded reviewed catalog-only/nonblocking; no body or empty-layout claim. |
| `0x04FC SMSG_DEBUG_SERVER_GEO` | Registration `0x006E8E86` routes to `0x008C8DE0`, a return-true handler with no datastore read. | `Player_C.cpp:4412` returns `1`; registration at line 4579. | Bounded reviewed catalog-only/nonblocking; do not infer empty body from stub's no-read behavior. |

The native static handler-map index (`.upstream/native-12340/native-message-handler-map.tsv`) yielded six registrations among the original 73 runtime-unimplemented rows at the time of that census: `0x01E1`, `0x0295`, `0x039B`, `0x03A9`, `0x0406`, and `0x04FC`. It indexes static opcode/handler pairs only and does not establish universal absence of other endpoints.

wowdecomp is pinned to `b1c71b8bd108823bca952f16c6f83a7ad33b9648`; these reconstructed paths corroborate or locate native behavior but do not replace it. AzerothCore is pinned to `015976f5298ad374c4e6f8a8d22665946cb4ec32`; its registrations are catalog/implementation evidence, not proof of build-12340 server production. wow_messages is pinned to `c649e09477528a36472f8c05baff60c0fc7db4d6`; no matching body declarations were found for these names. Rows `0x03A9`, `0x0406`, and `0x04FC` now have bounded `ReviewedCatalogOnly` dispositions; do not infer empty bodies.

## Implemented native diagnostic layouts

### `0x0017 CMSG_BOT_DETECTED2`

The native sender writes a computed u32 followed by raw u32 `0x2BD76673` in little-endian order before sending. The codec preserves both words; it does not infer first-word meaning or a server acceptance rule. `S064-0017-CS-TWO-U32` in `cmsg-bot-detected2-two-u32.hex` is synthetic: first word `0x12345678`, source-observed second word `0x2BD76673`. Public owner tests cover exact body bytes, length, strict prefixes, local suffix rejection, and arbitrary inputs. Native suffix/EOF behavior remains unproven.

### `0x03C0 CMSG_BOT_DETECTED`

The native sender writes three byte fields followed by a 20-byte SHA1 result before sending. The codec preserves three octets and twenty raw bytes, without enforcing digest semantics or sender gate conditions. `S064-03C0-CS-RAW-23` in `cmsg-bot-detected-three-bytes-digest.hex` is synthetic; its 20-byte tail is not an observed digest. Public owner tests cover exact body bytes, length, strict prefixes, local suffix rejection, and arbitrary inputs. Native suffix/EOF behavior and traffic are not claimed.

### `0x01E1 SMSG_COOLDOWN_CHEAT`

The native receiver consumes one full u64 GUID and compares it against active player/pet GUIDs. The typed body preserves a `Guid` without gameplay action. `S064-01E1-SC-FULL-GUID` in `smsg-cooldown-cheat-guid.hex` is synthetic. Server writer and native suffix/EOF behavior remain unproven.

### `0x0295 SMSG_TEST_DROP_RATE_RESULT`

The native receiver calls `CDataStore::GetString` into `char[1024]`; the retained helper review establishes a NUL-terminated field bounded to 0x400 wire bytes including terminator. The codec stores raw bytes through `WireCString` and applies that capacity. `S064-0295-SC-RAW-CSTRING` in `smsg-test-drop-rate-result-cstring.hex` is synthetic. Server writer and native suffix/EOF behavior remain unproven.

### `0x039B SMSG_CHEAT_DUMP_ITEMS_DEBUG_ONLY_RESPONSE`

Native registration and `0x0058 SMSG_ITEM_QUERY_SINGLE_RESPONSE` share `ReceiveSingleItem`; both call `g_itemDBCache.AddItems(msg, true)`. The route uses SPEC-017's item-record codec and `S017-0058-SC-PRESENT` fixture; body identity follows the shared parser, not name similarity. No server writer is claimed.

## Resolved native contract: `0x0015 SMSG_CHECK_FOR_BOTS`

**Evidence status: native direction and field layout resolved; typed codec implemented under canonical owner SPEC-064.** This is an admitted S→C message, not catalog-only. Native evidence establishes one fixed 16-byte opaque field. The handler compares read position with datastore size; when the read position exceeds size, it branches to common exit and returns `1` rather than returning an error. The handler does not require cursor-equals-size, so native short-input, suffix, and EOF policy remain unproven. The complete-body codec requires exactly 16 bytes and rejects trailing bytes as local API policy; it does not claim native rejection of suffixes. SPEC-068 may add this row to successful dispatch through its own typed dispatch work.

- Native client identity: PE32/i386 build-12340 SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.
- Native registration: `0x006B995D–0x006B9964` passes handler `0x006B9670` and opcode `0x0015` to `ClientServices__SetMessageHandler` (`0x006B0B80`). `AccountDataInitializeBasicSystem` registers this message family.
- Native handler: `0x006B9670–0x006B9722` takes the message datastore, calls `CDataStore::GetArray` (`0x0047B560`) with count `0x10` into a 16-byte local array (`0x006B967A–0x006B9682`), then compares `m_read` with `m_size` (`0x006B9687–0x006B968D`). If `m_read > m_size`, it branches to common exit (`0x006B9719`), which returns `1`; this branch is not a native rejection. Otherwise it passes the array and length `0x10` to helper `0x0086FAF0` (`0x006B9693–0x006B9699`). The handler does not require cursor-equals-size. It is active: it invokes the helper, whose traced path derives/compares a 20-byte result and conditionally invokes a callback. Thus direction and the 16-byte field are established; native short-input, EOF, and suffix policy are not. Full instructions are in ignored `.upstream/native-12340/client-12340.text.disassembly.txt` at those addresses.
- wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`: `WoW/Source/WowSvcs/WowSvcsClient/AccountData.cpp:518` registers `Packet_SMSG_CHECK_FOR_BOTS`; `WoW/Source/Win64/BotCheck.cpp:48–52` reads `uint8_t key[16]` using `GetArray`. This corroborates the native 16-byte read; reconstructed source is not native proof.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`: `Opcodes.h:51` / `Opcodes.cpp:152` provide catalog metadata only (`STATUS_NEVER` server opcode); no sender/writer was found.
- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`: no matching declaration/body codec found.
- AzerothCore `STATUS_NEVER` and absence of a writer, plus wow_messages absence, are recorded discrepancies/gaps; they do not override the higher-priority native trace. wowdecomp independently reconstructs the 16-byte read. No capture is available or claimed.
- Independent synthetic body literal `S064-0015-SC-RAW-16` is stored in `smsg-check-for-bots-raw-16.hex`: `10 32 54 76 98 BA DC FE 01 23 45 67 89 AB CD EF` (16 bytes). Expected decoded field is exactly these 16 raw octets. Values are a deliberately varied constructed pattern, not observed traffic. Public codec tests cover exact read/write/length, every strict prefix, one trailing byte, arbitrary input, and directional resolver availability; no capture is claimed.
