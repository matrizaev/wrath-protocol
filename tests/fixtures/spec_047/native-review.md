# SPEC-047 native and source review

## Scope and source identity

Reviewed target: unmodified WoW 3.3.5a Windows x86 build 12340. Cached PE SHA-256: `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8` (`.upstream/native-12340/manifest.json`). Native instruction source: `.upstream/native-12340/client-12340.text.disassembly.txt`, `.text` VMA `0x00401000`, section size `0x005DD3B3`, extracted with cached LLVM objdump 18.1.3. Reviewed focused and exhaustive literal reports: `.upstream/native-12340/spec-047/`; report SHA-256 values are in its `SHA256SUMS`. No upstream source checkout or native binary was changed; the cached reports were regenerated in place and verified byte-identical to the recorded SHA-256 values.

Pinned source revisions:

- `wow_messages`: `c649e09477528a36472f8c05baff60c0fc7db4d6`
- AzerothCore WotLK: `015976f5298ad374c4e6f8a8d22665946cb4ec32`
- `wowdecomp`: `b1c71b8bd108823bca952f16c6f83a7ad33b9648`

Relevant source files: wowm declarations under `.upstream/wow_messages/wow_message_parser/wowm/world/{guild_bank,queries,guild}/`; generated/shared codecs under `.upstream/wow_messages/wow_world_messages/src/world/{wrath,shared}/`; AzerothCore `.upstream/azerothcore-wotlk/src/server/game/Server/Packets/GuildPackets.{h,cpp}`, `.upstream/azerothcore-wotlk/src/server/game/Handlers/GuildHandler.cpp`, `.upstream/azerothcore-wotlk/src/server/game/Guilds/{Guild.cpp,Guild.h}`, and `.upstream/azerothcore-wotlk/src/server/shared/Packets/ByteBuffer.h`; reconstructed client sources `.upstream/wowdecomp/WoW/Source/Ui/{GuildBankFrame.cpp,GuildBankFrame.h,GuildBankFrame_Scripts.cpp,GuildInfo.cpp}` and `Object/ObjectClient/Player_C.cpp`. Reconstructed source is corroboration, not native proof.

## Per-direction pinned-source comparison

Compared every admitted body in both pinned projects; paths below are relative to the listed source roots. In `wow_messages`, declaration is `.upstream/wow_messages/wow_message_parser/wowm/world/` and generated codec is `.upstream/wow_messages/wow_world_messages/src/world/wrath/` unless `shared/` is explicit. AzerothCore body methods are in `Server/Packets/GuildPackets.cpp`, class fields in `GuildPackets.h`, and packet dispatch/application handlers in `Handlers/GuildHandler.cpp`. Source-class names and integer signs are recorded as written; neither source's gameplay checks are codec validity rules.

| Opcode / direction | `wow_messages`: declaration and generated body codec | AzerothCore: body method and routed handler |
|---|---|---|
| `0x03E6` C→S | `guild_bank/cmsg_guild_banker_activate.wowm`; `cmsg_guild_banker_activate.rs::{read_inner,write_into_vec}`: Guid + Bool | `GuildBankActivate::Read`; `HandleGuildBankerActivate` |
| `0x03E7` C→S | `guild_bank/cmsg_guild_bank_query_tab.wowm`; `cmsg_guild_bank_query_tab.rs::{read_inner,write_into_vec}`: Guid + u8 + Bool | `GuildBankQueryTab::Read`; `HandleGuildBankQueryTab` |
| `0x03E8` S→C | `guild_bank/smsg_guild_bank_list.wowm`; `smsg_guild_bank_list.rs::{read_inner,write_into_vec}` and `guild_bank_slot.rs::{read,write_into_vec}`; shared `guild_bank_tab_tbc_wrath.rs` | `GuildBankQueryResults::Write`; `Guild::SendBankTabsInfo` / `Guild::SendBankTabData` populate the packet |
| `0x03E9` C→S | `guild_bank/cmsg_guild_bank_swap_items.wowm` (3.3.5 declaration); `cmsg_guild_bank_swap_items.rs::{read_inner,write_into_vec}`: source/mode branches plus `unknown5` remainder | `GuildBankSwapItems::Read`; `HandleGuildBankSwapItems` |
| `0x03EA` C→S | `guild_bank/cmsg_guild_bank_buy_tab.wowm`; `cmsg_guild_bank_buy_tab.rs::{read_inner,write_into_vec}` | `GuildBankBuyTab::Read`; `HandleGuildBankBuyTab` |
| `0x03EB` C→S | `guild_bank/cmsg_guild_bank_update_tab.wowm`; `cmsg_guild_bank_update_tab.rs::{read_inner,write_into_vec}` | `GuildBankUpdateTab::Read`; `HandleGuildBankUpdateTab` |
| `0x03EC` C→S | `guild_bank/cmsg_guild_bank_deposit_money.wowm`; `cmsg_guild_bank_deposit_money.rs::{read_inner,write_into_vec}` | `GuildBankDepositMoney::Read`; `HandleGuildBankDepositMoney` |
| `0x03ED` C→S | `guild_bank/cmsg_guild_bank_withdraw_money.wowm`; `cmsg_guild_bank_withdraw_money.rs::{read_inner,write_into_vec}` | `GuildBankWithdrawMoney::Read`; `HandleGuildBankWithdrawMoney` |
| `0x03EE` C→S | `queries/msg_guild_bank_log_query.wowm` client declaration; `msg_guild_bank_log_query_client.rs::{read_inner,write_into_vec}`: tab only | `GuildBankLogQuery::Read`; `HandleGuildBankLogQuery` |
| `0x03EE` S→C | Same wowm file's server declaration; `msg_guild_bank_log_query_server.rs::{read_inner,write_into_vec}` plus `MoneyLogItem` | `GuildBankLogQueryResults::Write`; `Guild::SendBankLog` populates entries |
| `0x03FE` C→S | `guild/msg_guild_bank_money_withdrawn.wowm`; `msg_guild_bank_money_withdrawn_client.rs::{read_inner,write_into_vec}`: empty | `GuildBankRemainingWithdrawMoneyQuery::Read` is inline empty in `GuildPackets.h`; `HandleGuildBankMoneyWithdrawn` |
| `0x03FE` S→C | Same wowm file's server declaration; `msg_guild_bank_money_withdrawn_server.rs::{read_inner,write_into_vec}`: u32 | `GuildBankRemainingWithdrawMoney::Write`; `Guild::SendMoneyInfo` populates it |
| `0x040A` C→S | `queries/msg_query_guild_bank_text.wowm`; `msg_query_guild_bank_text_client.rs::{read_inner,write_into_vec}`: tab | `GuildBankTextQuery::Read`; `HandleQueryGuildBankTabText` |
| `0x040A` S→C | Same wowm file's server declaration; `msg_query_guild_bank_text_server.rs::{read_inner,write_into_vec}`: tab + CString | `GuildBankTextQueryResult::Write`; `Guild::SendBankTabText` populates it |
| `0x040B` C→S | `guild_bank/cmsg_set_guild_bank_text.wowm`; `cmsg_set_guild_bank_text.rs::{read_inner,write_into_vec}` | `GuildBankSetTabText::Read`; `HandleSetGuildBankTabText` |

### Pinned-source differences and disposition

- **`0x03E8` list:** wowm/generated Rust insert `GuildBankContentResult` and gate slot records on that selector; native has no such byte and always reads slot count after optional metadata. wowm gates tab metadata only on its enum, while native and AzerothCore additionally require tab zero. AzerothCore item output agrees with native field order/conditional random seed/socket shape. Adopt native. Generated list/tab string types are UTF-8 `String` and impose generated body-size bounds; codecs here preserve raw `WireCString` bytes and native u8 counts without those caps.
- **`0x03E9` swap:** the 3.3.5 wowm has u32 bank amount, split amount, and automatic unknown4; its generated codec consumes all remaining `unknown5` bytes. Native sender traces prove the u32 fields and show no emitted remainder. AzerothCore `BankOnly`/`AutoStore` booleans select corresponding layouts but are source names, not native semantic types. Use native selectors 0/1, raw IDs/unknown fields, and no suffix.
- **`0x03EE` log:** wowm/generated server body is `unix_time + slot + count + MoneyLogItem[]`, not native body. AzerothCore writer emits tab/count and item/move/money variants; `Guild.h` numeric event values 1–9 match native branches for known values, but its default maps every unlisted type to money. Native's fallback for all values outside 4/5/6/8/9 is item form, so preserve raw type and use native fallback. Do not copy source Unix time.
- **Boolean bytes (`0x03E6`, `0x03E7`, swap manual tail):** native senders write 0/1. wowm `Bool` and generated `read_bool_u8` define/restrict to 0/1 (the generated helper panics on other values); AzerothCore `ByteBuffer::operator>>(bool&)` instead assigns `read<char>() > 0`, so it accepts a wider positive-byte set and treats signed negative bytes as false. Our codecs use the declared canonical Bool representation and return typed errors; this does not claim native server rejection behavior, which client disassembly cannot establish.
- **`0x03FE` server amount:** wowm declares u32 and native handler reads u32. AzerothCore stores `RemainingWithdrawMoney` as `int32` and writes four little-endian bytes; matching width/bytes do not establish its sign semantics. Preserve raw u32 as native reads it.
- **C strings (`0x03EB`, list tab names/icons, `0x040A` S→C, `0x040B`):** generated `wow_messages` fields use UTF-8 `String`; generated body caps are source behavior, not native limits. AzerothCore writers emit C strings from `std::string`, with application policy elsewhere. Native client senders for `0x03EB`/`0x040B` write strings but establish no receive-buffer bound. Native client receivers for list tab name/icon and `0x040A` text call `GetString` with destination capacities `0x40`, `0x100`, and `0x2000`, including space for NUL. Their inbound decoders require a NUL within that capacity and reject missing terminators. Fallible S→C constructors reject content beyond matching maxima of 63, 255, and 8,191 bytes; encoders and length methods revalidate. C→S strings have no such bound in this evidence.

For the remaining scalar rows, both pinned source layouts agree with native byte order/width/order. Full AC handler policy and wow_messages generated size/UTF-8 behavior were inspected but not promoted. `wowdecomp` source offsets/functions were compared as a third corroborating view; it is reconstructed and never controls a conflict against native instructions.

### Pinned-source test and shared-helper review

The pinned wow_messages checkout has no independent build-12340 guild-bank golden-byte test cases in its message-parser fixtures/tests. Generated Wrath modules expose `to_test_case_string` support, but that formats values through the same generated codec and is not independent byte evidence; the bank-list formatter also contains an unsupported `VariableItemRandomProperty` panic path. The pinned AzerothCore checkout has no guild-bank cases in its `src/test`/`tests` trees. Its operational packet readers/writers remain useful source evidence, but no source test result is treated as wire proof. Local independent byte fixtures are listed in [README.md](README.md).

Shared source helpers were followed where used: wow_messages Wrath scalar/Guid/CString/Bool readers and `GuildBankTab`, `GuildBankSlot`, `GuildBankSocket`, and `VariableItemRandomProperty` methods; AzerothCore `ByteBuffer` little-endian scalar/Guid operators, `operator>>(bool&)`, C-string read/write paths, and vector/string serialization call sites. This review found no helper behavior that overrides native evidence or changes the accepted local contract.

## Native direction and control-flow evidence

Native initialization at `CGGuildBankInfo::InitializeGame` (`0x005A77D0`) registers four active server-to-client handlers: `SMSG_GUILD_BANK_LIST` (`0x03E8` → `0x005A7250`), `MSG_GUILD_BANK_LOG_QUERY` (`0x03EE` → `0x005A4800`), `MSG_GUILD_BANK_MONEY_WITHDRAWN` (`0x03FE` → `0x005A4AB0`), and `MSG_QUERY_GUILD_BANK_TEXT` (`0x040A` → `0x005A4AE0`). Shutdown at `0x005A7830` clears the same handlers. The message-specific handler code and actual call sites were reviewed, not inferred from registrations alone.

| Opcode / direction | Native route and body evidence |
|---|---|
| `0x03E6` C→S activation | `CGPlayer_C::TalkToGuildBanker` (`0x006D23C0`–`0x006D247D`): sends opcode, 8-byte banker GUID, then one byte from the native full-update state. |
| `0x03E7` C→S query tab | `0x005A5800` (`SendGuildBankQueryTabOpcode` in pinned wowdecomp `GuildBankFrame.cpp`): opcode at `0x005A581B`; GUID writer call `0x005A5853`; tab byte `0x005A585F`; needs-full-update byte `0x005A587A`; send call `0x005A5886`. |
| `0x03E8` S→C list | Registered handler `0x005A7250`; reviewed all reads and nested branches below. |
| `0x03E9` C→S swap | Active senders `CGGuildBankInfo::SwapItems` (`0x005A50C0`), `SwapBankItems` (`0x005A5410`), `Script_AutoStoreGuildBankItem` (`0x005A63F0`), and `CGPlayer_C::SwapGuildBankItem` (`0x006DB880`). The selectors, modes, fields, and conditional tails were traced. |
| `0x03EA` C→S buy tab | `CGGuildBankInfo::BuyGuildBankTab` (`0x005A5010`, pinned wowdecomp `GuildBankFrame.cpp`): opcode at `0x005A5033`; GUID writer call `0x005A506A`; tab byte `0x005A5076`; send call `0x005A5082`. |
| `0x03EB` C→S update tab | `CGGuildBankInfo::SetTabInfo` (`0x005A5A00`): GUID + tab + name CString + icon CString. |
| `0x03EC` C→S deposit | `CGGuildBankInfo::DepositMoney` (`0x005A5B00`): GUID + u32 amount. |
| `0x03ED` C→S withdraw | `CGGuildBankInfo::WithdrawMoney` (`0x005A5BA0`): GUID + u32 amount. |
| `0x03EE` C→S query / S→C result | `CGGuildBankInfo::QueryGuildBankLog` (`0x005A58C0`) sends one-byte tab. Registered result handler `0x005A4800` reads tab, count, and conditional entries below. |
| `0x03FE` C→S request / S→C result | Empty client bodies: `CGGuildBankInfo::EnterWorld` (`0x005A56F0`; opcode `0x005A57AC`, send `0x005A57D2`), `CGGuildInfo::QueryPermissions` (`0x005CAA40`; its `0x03FE` opcode at `0x005CAA81`, send `0x005CAAA7`; same function separately sends `0x03FD`), and `OnGuildEvent` (`0x006D92D0`; branches at `0x006D9776`/`0x006D97FA`, sends `0x006D97A2`/`0x006D9820`). Each `0x03FE` frame writes only opcode before send. Registered result handler `0x005A4AB0` calls u32 reader `0x0047B3C0`. Wowm declares u32; AzerothCore writes four bytes from an `int32` field, so only width/representation agrees; native is decisive for unsigned read. |
| `0x040A` C→S query / S→C result | `CGGuildBankInfo::QueryGuildBankText` (`0x005A5940`) sends one-byte tab. Registered result handler `0x005A4AE0` reads tab and a NUL-terminated string. |
| `0x040B` C→S set text | `CGGuildBankInfo::SetGuildBankText` (`0x005A5C40`): tab + CString. |

The native sender evidence is exact opcode construction followed by CDataStore writes and a `ClientServices::Send` call in the same reviewed control flow. It establishes client-direction use; it does not establish a server implementation.

### wowdecomp corroboration

Pinned wowdecomp revision `b1c71b8bd108823bca952f16c6f83a7ad33b9648` reconstructs matching send/receive paths. These are corroboration only; native instructions decide wire layout. Exact locations are `WoW/Source/Object/ObjectClient/Player_C.cpp:6100` (`0x03E6`) and `:9890` (`0x03E9`); `WoW/Source/Ui/GuildBankFrame.cpp:104,120,225,565,581,595,611,637,652,667` (`0x03E7`, `0x03E9` bank path, `0x03EA`–`0x03ED`, `0x040A`, `0x040B`); `WoW/Source/Ui/GuildBankFrame_Scripts.cpp:437` (`0x03E9` automatic path); and `WoW/Source/Object/ObjectClient/Player_C.cpp:11998,12008`, `WoW/Source/Ui/GuildBankFrame.cpp:341`, and `WoW/Source/Ui/GuildInfo.cpp:85` (empty `0x03FE` requests). Receive handler registration and reads are in `GuildBankFrame.cpp:70–73,446,513,530,682`: these corroborate the `0x03EE`, `0x03FE`, `0x040A`, and `0x03E8` server-to-client bodies. The `0x03E8` handler reads the same optional tab metadata, unconditional slot count, item fields, conditional random seed, and socket records as native.

wowdecomp `WoW/Source/Net/Types.h:1006–1043` uses aliases `CMSG_GUILD_BANK_ACTIVATE`, `SMSG_GUILD_BANK_QUERY_RESULTS`, and `CMSG_GUILD_BANK_SET_TAB_TEXT` for numeric slots `0x03E6`, `0x03E8`, and `0x040B`; those names do not imply different opcodes or layouts. Its reconstructed text sanitation, tab checks, balance clamp, and fixed local buffers are application behavior, not wire validity. No third-source contradiction remains; wowdecomp does not establish server production or native transport behavior.

## Accepted build-12340 body layouts

All scalar integers are little-endian. GUIDs are full 8-byte little-endian values using the shared `Guid` codec, not packed GUIDs. Complete-body codecs reject suffix bytes as API policy; native static code does not prove network packet-boundary or EOF behavior.

### Single-direction bodies

- `0x03E6`: GUID, u8 activation/full-update flag.
- `0x03E7`: GUID, u8 tab, u8 full-update flag.
- `0x03EA`: GUID, u8 tab.
- `0x03EB`: GUID, u8 tab, NUL-terminated raw-byte name, NUL-terminated raw-byte icon.
- `0x03EC`, `0x03ED`: GUID, u32 amount.
- `0x03EE` C→S: u8 tab.
- `0x040A` C→S: u8 tab.
- `0x040B`: u8 tab, NUL-terminated raw-byte text.

The native client emits 0/1 for boolean-valued fields. The codec uses canonical Bool bytes per pinned wowm contract; AzerothCore's broader bool conversion does not prove server acceptance, and native server receive behavior was not reviewed. Client-side application checks, including tab ranges, text sanitation/lengths, guild permissions, and money limits, do not define codec validity.

### `0x03E8` S→C bank-list body

Native handler reads exactly:

1. `u64` bank balance.
2. `u8` tab ID.
3. `u32` remaining withdrawal count.
4. `u8` full-update selector. Native tests zero/nonzero; preserve this raw byte.
5. If selector is nonzero **and** tab ID is zero: `u8` tab count, then that many `(CString name, CString icon)` records.
6. `u8` slot-update count, always present.
7. Each slot: `u8` slot index, `u32` item ID. If item ID is nonzero: `u32` flags, `u32` random-property ID, conditional `u32` random-property seed when ID is nonzero, `u32` item count, `u32` enchant ID, `u8` charges, `u8` socket count, then that many `(u8 socket index, u32 gem ID)` records.

Trace: `0x005A7250` reads balance/tab/withdrawals/full-update at `0x005A7262`–`0x005A7287`; condition is `fullUpdate != 0 && tab == 0` at `0x005A736B`–`0x005A7379`; tab strings/count are read at `0x005A737F`–`0x005A7416`; slot count is read at `0x005A7419`; slot records run from `0x005A7488` through `0x005A7692`; random seed is conditional on random-property ID; sockets are read in the loop at `0x005A75F8`–`0x005A7632`. The native helper widths were reviewed at `0x0047B340` (u8), `0x0047B3C0` (u32), and `0x0047B400` (u64).

### Native bounded `GetString` behavior

The tab-name and icon calls at `0x005A7395`–`0x005A739D` and `0x005A73A2`–`0x005A73B0` pass destination capacities `0x40` and `0x100`; the local arrays are `name[64]` and `icon[256]` in pinned wowdecomp `GuildBankFrame.cpp:713–717`. Native `0x0047B480` (`CDataStore::GetString`) computes each copy width as the minimum of remaining source bytes and remaining destination capacity (`0x0047B4B1`–`0x0047B4F3`), copies bytes including the NUL when present, and exits on that NUL (`0x0047B504`–`0x0047B51D`). Capacity therefore includes terminator space: valid content maximum is capacity minus one. If capacity is exhausted without NUL, the helper sets the datastore cursor to `size + 1` (`0x0047B526`–`0x0047B544`) and clears the first destination byte when it detects the cursor beyond size (`0x0047B549`–`0x0047B554`). Later body fields cannot be read from that cursor. The bounded decoder requires a NUL within capacity and returns `MissingTerminator` otherwise; it does not parse fields the native reader cannot reach. The fallible S→C list constructor rejects 64-byte names and 256-byte icons, keeping message values within client buffers; encoders and length methods revalidate.

The `0x040A` handler `0x005A4AE0` allocates its text buffer and calls `GetString` at `0x005A4B00`–`0x005A4B0E` with capacity `0x2000` (`char text[8192]` in wowdecomp `GuildBankFrame.cpp:530–535`). This is followed by a fixed-buffer scrub/copy. If no NUL occurs within the `0x2000` capacity, `GetString` sets the cursor to `size + 1` and clears `text[0]`; the handler then passes empty text to `ScrubString` (native `0x007E1830`; pinned wowdecomp `Game/ValidateName.cpp:1441`), which clears destination before copying, so malformed over-capacity text is cleared in native tab state. Production decoders use shared `Reader::c_string_with_wire_limit`, with the NUL-inclusive native capacity; the fallible S→C constructor enforces the 8,191-byte content maximum, and encoder/length methods revalidate. Native code does not establish transport packet-boundary or EOF behavior, nor additional server-side validity caps.

### `0x03E9` C→S swap body

GUID + u8 source selector. Source `1` (bank-to-bank): destination tab u8, destination slot u8, destination item ID u32, source tab u8, source slot u8, source item ID u32, raw `unknown2` u8, amount u32. Source `0` (inventory): bank tab u8, bank slot u8, item ID u32, u8 mode. Mode `0` (manual): bag u8, bag slot u8, transfer flag u8, split amount u32. Mode `1` (automatic): auto-count u32, raw u8, raw u32. Unknown source and mode values have no native branch and are rejected. No suffix/remainder is emitted by build-12340 senders.

Evidence: `0x005A5410` constructs source `1` and the bank-to-bank fields; at `0x005A5661` it pushes zero to the u8 writer `0x0047AFE0` for `unknown2`. That sender constant establishes byte position/value, not semantics. Pinned wowm names it `unknown2`; matching AzerothCore calls the corresponding property `AutoStore` but does not branch on it in the bank-only case. Keep raw `unknown2`; do not promote the AzerothCore name to native semantics. `0x005A50C0` constructs inventory/manual source `0`; `0x005A63F0` constructs inventory/automatic mode `1`; `0x006DB880` supplies the inventory/manual branch including item ID, mode zero, bag/slot, transfer byte, and u32 amount. AzerothCore `GuildBankSwapItems::Read` corroborates field widths/order and tail selection; the pinned wowm is also consistent for the 3.3.5 branch. `wow_messages`'s extra `unknown5` remainder comes from other source/version context and is not emitted in reviewed 12340 paths.

### `0x03EE` S→C log result

`u8 tab`, `u8 count`, then each record: `u8 event type`, 8-byte GUID, event-dependent fields, `u32 age`.

Native `0x005A4800` treats event types `4, 5, 6, 8, 9` as money and reads one u32. All other raw type bytes use item ID u32 + item count u32; types `3` and `7` additionally read other-tab u8. Then every record reads age u32. Preserve unknown event-type bytes; native routes unrecognized types through item form. Do not add a timestamp or unix-time prefix.

### `0x03FE` and `0x040A` server responses

- `0x03FE` S→C: remaining-withdrawal amount u32; native handler `0x005A4AB0` reads one u32.
- `0x040A` S→C: tab u8 + raw-byte NUL-terminated CString; native handler `0x005A4AE0` reads one byte then a NUL-terminated string.

## Source disagreement adjudication

The source crosswalk above is direction-specific. `GuildPackets.cpp` exact methods and matching handler functions were inspected for every AzerothCore-backed row; every matching wowm declaration and generated `read_inner`/`write_into_vec` implementation was inspected for each wow_messages row. Native instruction review controls disagreements; `wowdecomp` function names below are corroborating reconstructed labels, not symbol proof.

1. **Bank-list body / selector** — pinned wowm `smsg_guild_bank_list.wowm` models both a tab-result enum and a second content-result enum, and gates tab metadata only on tab-result. Native has no second content-result read: after optional metadata it reads slot count directly, unconditionally. Native also requires `tab_id == 0` for tab metadata. AzerothCore `GuildBankQueryResults::Write` agrees: `u8 FullUpdate`, tabs only for `!Tab && FullUpdate`, then item count. Native is decisive. Fixtures `S047-03E8-SC-LIST-MINIMAL-READ`, `S047-03E8-SC-LIST-FULL-TABS-ITEMS-READ`, and `S047-03E8-SC-LIST-NONZERO-TAB-READ` encode the native layout.
2. **Bank-list slot item details** — the pinned wowm 3.3.5 `GuildBankSlot` uses generic `unknown1/2/3` names and its generated Rust layer models `VariableItemRandomProperty`; AzerothCore writes item ID, flags, random-property ID, conditional seed, count, enchant, charges, and sockets. Native handler reads that same order and conditional shape. Use these fields, not 2.4.3 slot structure or 3.3.0-only fields.
3. **Log result prefix and entries** — pinned wowm adds `u32 unix_time` and models flat `MoneyLogItem`; native reads tab then count and per-type records. AzerothCore `GuildBankLogQueryResults::Write` corroborates tab/count and item/money conditional records. Native additionally establishes exact event-type partition and that unknown event types take item form; AzerothCore's default writer treats unknown types as money, so that fallback is not copied. Fixture `S047-03EE-SC-LOG-EVENT-FORMS-READ` covers event types 9, 3, 1, and unknown type `0`; independent `S047-03EE-SC-LOG-EVENT-{4,5,6,7,8}-*` fixtures exercise every remaining explicit money/move selector, including the type-7 other-tab tail.
4. **Swap bank item field name** — wowm labels the bank branch's destination u32 `unknown1`; AzerothCore reads that position into `ItemID`. Native sender `0x005A5410` writes a u32 there. Preserve raw u32; neither source name changes layout.
5. **Bank-to-bank `unknown2` meaning** — wowm labels the byte `unknown2`; AzerothCore names the corresponding property `AutoStore` but does not branch on it in its bank-only case. Native sender `0x005A5410` writes zero at `0x005A5661`. Since native evidence establishes no semantic interpretation or nonzero validity rule, preserve it as raw `unknown2`. `S047-03E9-CS-SWAP-BANK-TO-BANK-UNKNOWN2-RAW-*` is a synthetic nonzero-preservation fixture, not a claim that the native sender emits nonzero.
6. **Upstream policy limits** — AzerothCore text limit/scrubbing, tab/permission checks, and wow_messages generated body-size caps are not native wire constraints. No such arbitrary caps are included.

## Exhaustive literal cross-reference disposition

The native disassembler's complete immediate-operand cross-reference contains **193** hits for the twelve owned numeric values. Per-opcode all-instruction reports and name-based reports are retained under `.upstream/native-12340/spec-047/`; `SHA256SUMS` verifies those files. Reports are navigation indexes, not protocol proof. Every hit below was checked against its decoded instruction and surrounding function/control flow; exact packet contracts come from the traced sender/handler routes above. Names emitted by Binana are locators, not evidence by themselves.

| Value | All immediate hits | Packet-route hits | Non-packet hits |
|---|---:|---:|---:|
| `0x03E6` | 1 | 1 | 0 |
| `0x03E7` | 5 | 1 | 4 |
| `0x03E8` | 119 | 2 | 117 |
| `0x03E9` | 8 | 4 | 4 |
| `0x03EA` | 6 | 1 | 5 |
| `0x03EB` | 7 | 1 | 6 |
| `0x03EC` | 9 | 1 | 8 |
| `0x03ED` | 5 | 1 | 4 |
| `0x03EE` | 11 | 3 | 8 |
| `0x03FE` | 15 | 6 | 9 |
| `0x040A` | 6 | 3 | 3 |
| `0x040B` | 1 | 1 | 0 |
| **Total** | **193** | **25** | **168** |

Packet-route hits, with role: `0x03E6` sender `0x006D23EB`; `0x03E7` sender `0x005A581B`; `0x03E8` register `0x005A77D7` and clear `0x005A7830` (handler body `0x005A7250` has no opcode immediate); `0x03E9` senders `0x005A5281`, `0x005A54C1`, `0x005A653D`, `0x006DB907`; `0x03EA` sender `0x005A5033`; `0x03EB` sender `0x005A5A62`; `0x03EC` sender `0x005A5B16`; `0x03ED` sender `0x005A5BB6`; `0x03EE` sender `0x005A58D6`, register `0x005A77E8`, clear `0x005A783A`; `0x03FE` empty senders `0x005A57AC`, `0x005CAA81`, `0x006D9776`, `0x006D97FA`, register `0x005A77F9`, clear `0x005A7844`; `0x040A` sender `0x005A5967`, register `0x005A780A`, clear `0x005A784E`; `0x040B` sender `0x005A5C62`.

All non-packet hit addresses and contextual disposition:

- `0x03E7` — `0x0047F639`, `0x008DD3E8` are `0x3E7` arithmetic/mask or bound operations; `0x004EDB86`, `0x004EDC67` are Geo/render-preparation arguments. None enters a packet constructor or bank handler.
- `0x03E8` — the 117 non-packet addresses are `0x00404000`, `0x0040EE6F`, `0x0041ACFC`, `0x0041AD4B`, `0x0041AF17`, `0x004281BA`, `0x0045354F`, `0x00453657`, `0x00468773`, `0x00469195`, `0x004A9D8B`, `0x004ACE00`, `0x004ACE06`, `0x004ACE19`, `0x004B0417`, `0x004CA294`, `0x004E4D9A`, `0x0051BD2A`, `0x005250DF`, `0x00525232`, `0x0052C4BA`, `0x0052D914`, `0x00548921`, `0x0055CDC6`, `0x00582A46`, `0x005CF8DD`, `0x005E0547`, `0x005EC946`, `0x006119AB`, `0x0061AB57`, `0x0061AE60`, `0x0062E5A1`, `0x0062E81C`, `0x0062F09E`, `0x0062F270`, `0x0062FB06`, `0x0062FE01`, `0x00630CF3`, `0x00630E03`, `0x0068371E`, `0x00683734`, `0x006B2423`, `0x006BAFE0`, `0x006CC111`, `0x006CC162`, `0x006E19E6`, `0x006E9FA3`, `0x006E9FAB`, `0x00702063`, `0x00703D30`, `0x007070ED`, `0x0071ABF5`, `0x0071B79E`, `0x0071EB4E`, `0x00722F5B`, `0x00722FFE`, `0x0073EB82`, `0x00744A6B`, `0x00744DF2`, `0x00750430`, `0x0075B040`, `0x00792378`, `0x007D6584`, `0x007D65A6`, `0x007D65C8`, `0x007D65EA`, `0x007E7D24`, `0x007F920F`, `0x00805E39`, `0x0080FE0B`, `0x00847A8E`, `0x0086AE8C`, `0x0086AEEE`, `0x0086DFEE`, `0x0086DFF8`, `0x0087F6C0`, `0x00883459`, `0x008C9FCE`, `0x008D1E45`, `0x008D6DB2`, `0x008D8BBF`, `0x008E3CC2`, `0x008E3D0E`, `0x008E3D6B`, `0x008E595E`, `0x008E5965`, `0x008E962D`, `0x008E9635`, `0x008E9F10`, `0x008F5D46`, `0x008F8887`, `0x00901135`, `0x00905FF5`, `0x009090B5`, `0x0090BB25`, `0x009100C0`, `0x00911A40`, `0x009148A6`, `0x009149E7`, `0x009215BB`, `0x009215F8`, `0x0092375E`, `0x0092689F`, `0x009268A7`, `0x00927087`, `0x0093C3C0`, `0x0095425A`, `0x0095E9A7`, `0x0095EA00`, `0x0098CCA5`, `0x009966A0`, `0x009A1DC2`, `0x009AB320`, `0x009AB328`, `0x009C491C`, `0x009C49C5`, `0x009D27D0`. Each uses immediate decimal 1000 as arithmetic/scaling, comparison/limit, stored state, timer/rate, or non-bank API argument; none is a guild-bank opcode write or handler registration. The two same-function `ClientServices::Send` candidates were checked rather than discarded by name: `CGPartyInfo__ChangeRaidDifficulty` has `0x03E8` only as multiply constant at `0x0052D914`; its send path constructs `0x01FD` at `0x0052D955` (another branch constructs `0x02CA` at `0x0052D93C`). `CGTradeInfo__InitiateTrade` adds `0x03E8` to timer state at `0x00703D30`, then constructs `0x0116` at `0x00703D35` before the send at `0x00703D78`. Neither sends `0x03E8`.
- `0x03E9` — unrelated hits `0x0047A227` (BZip2 `mainQSort3` error argument), `0x004DFE29` (adjacent-value component table initialization), `0x004EDEF5` (Geo/render arithmetic), and `0x008E0681` (numeric multiply). Only the four bank sender sites listed above construct this opcode.
- `0x03EA` — `0x0047AC11` is BZip2 `mainSort`; `0x00407CA7`, `0x00407CB4`, `0x004D57D4`, and `0x009C4284` are non-guild numeric/helper paths (compare/store/arithmetic arguments), not opcode construction. The bank sender is `0x005A5033`.
- `0x03EB` — `0x0047ADBE` is BZip2 `BZ2_blockSort`; `0x008373D6` is texture conversion; `0x0073F4B9`, `0x008F816A`, `0x009365A3`, and `0x009C4732` are unrelated non-bank helper/constant paths. Only `0x005A5A62` is a bank packet sender.
- `0x03EC` — `0x004795FD` is BZip2 `fallbackQSort3`; `0x00822D33` is scene animation; `0x0088CFF9`, `0x008BEF05`, and `0x008BEF0B` are numeric/helper or stride arithmetic; `0x00917B86`, `0x00917F24`, and `0x00918300` are non-bank utility arguments in routines without Binana symbols. Only `0x005A5B16` constructs the deposit opcode.
- `0x03ED` — `0x00479D06` is BZip2 `fallbackSort`; `0x0088CEC9` is a numeric/helper path; `0x00755888` and `0x009129CF` are non-bank helper arguments. Only `0x005A5BB6` constructs the withdraw opcode.
- `0x03EE` — `0x00437823`, `0x0046088B`, `0x0046089D`, `0x00460ABB`, and `0x00460ADF` are file-operation/error-code paths (`SFileCreateFile` and its helpers); `0x0047AA31` is BZip2 `mainSort`; `0x008920E7` and `0x00892216` are floating-point helper branches. The cross-reference's function-range send correlation also lists two calls around the neighboring log/text queries: branch-level construction distinguishes the real `0x03EE` sender at `0x005A58D6` from the `0x040A` sender at `0x005A5967`.
- `0x03FE` — `0x0040ED09`, `0x0041155A`, `0x00411670`, `0x00891B89`, and `0x009C4810` are numeric conversion/bit/exponent operations; `0x00451956`, `0x0045195E` are path-length clamps in `Blizzard__File__RemoveDirectoryAndContents`; `0x00623137` is UI tooltip stack handling; `0x007EA2BD` is an effect-construction argument. These do not enter guild message routing.
- `0x040A` — `0x00424CD9` is an `SFile__OpenEx` argument, `0x007EA3BE` an `EffectDeath__constructor` argument, and `0x009C5E43` a non-bank helper argument adjacent to string/data pointers. The query sender, handler registration, and clear sites are separately listed above.

`0x03E6` and `0x040B` have no unrelated immediate hits. The exact focused/exhaustive reports include instruction bytes, available function symbols, handler registrations, and candidate send-call sites; this disposition does not treat a numeric literal, source symbol, registration table, or function-name overlap alone as wire proof.

## Fixture and inference limits

Exact synthetic expected bytes are documented by stable SPEC-047 IDs and body length in [README.md](README.md). They are independently constructed from reviewed field contracts; they are not packet captures and were not produced by a reference codec. The 32-body set includes `S047-03E8-SC-LIST-ZERO-TAB-SLOT-COUNTS-*` for zero tab and slot counts, `S047-03EE-SC-LOG-ZERO-ENTRIES-*` for an empty log, `S047-03E8-SC-LIST-ITEM-RANDOM-PROPERTY-ZERO-*` for populated item data with zero random-property ID and absent seed, `S047-03E9-CS-SWAP-BANK-TO-BANK-UNKNOWN2-RAW-*` for nonzero raw-byte preservation, and separate log fixtures for every money selector (4/5/6/8/9) and move-item selector (3/7). Tests cover direction-specific bodies, all swap branches, full bank-list branches and nested item data, log event branches, maximum valid NUL-inclusive tab-name/icon/text capacities, missing-terminator capacity overflow rejection, malformed selector/boolean values where the wire type requires a canonical boolean, truncations, count feasibility, trailing bytes, and arbitrary byte input; successful arbitrary decodes are re-encoded and checked for valid equivalent decoding.

Static native code does not prove server packet production, packet boundaries, transport EOF behavior, or real captures. No native runtime execution/capture was used. This dossier establishes the client build's active handler routing, client send paths, field read/write operations, widths, and conditions only. `wow_messages` Rust body-size caps and AzerothCore application policies are not promoted to native validity.
