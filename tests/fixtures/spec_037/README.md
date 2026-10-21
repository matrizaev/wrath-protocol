# SPEC-037 — Trade message contracts and fixtures

Build **12340**. All files are independent synthetic **body-only** literals;
no world opcode/header, captures, or codec-generated expectations. Public
codec tests exercise literals separately from their hand-authored bytes. Status
cases cover **S→C `SMSG_TRADE_STATUS 0120`**; other files cover all ten **C→S**
request bodies and **S→C `SMSG_TRADE_STATUS_EXTENDED 0121`** with zero, one, and
two item records.

## Reviewed layout correction

Status is u32 LE at offset 0. Branches are:

| Status values | Following fields | Exact body bytes |
| --- | --- | --- |
| 1 BEGIN_TRADE | full GUID u64 LE @4 | 12 |
| 2 OPEN_WINDOW | trade ID u32 LE @4 | **8**, not gtker's 4 |
| 12 CLOSE_WINDOW | raw inventory-result u32 LE @4; raw target-error u8 @8; limited-item ID u32 LE @9 | 13 |
| 22 WRONG_REALM / ONLY_CONJURED, 23 NOT_ON_TAPLIST | raw slot u8 @4 | 5 |
| 0, 3..11, 13..21 | no following fields | 4 |

Known status labels 0..23 fix layout; unsupported selectors retain all 32 bits in
an unsupported-layout error rather than taking AC's catch-all writer default.
Do not silently discard a selected tail or accept overlong bodies within the
reference's broad 4..13-byte precheck. Status 13 has no semantic claim beyond the
reference's UNKNOWN_13 label and status-only branch; it is not a native capture.

Inventory result in CLOSE_WINDOW **does not select a tail**. Preserve all 32 bits,
including unknown values; never narrow to u8. Preserve raw target-error octet,
limited-item ID, trade ID, slot FF sentinel and full GUID. The last field is an
item ID (AC `ItemLimitedByLimitCategory`; native passes it as `itemId` to the
item DB lookup), not an item-limit-category ID. Do not enforce inventory
membership, slot <7, funds, trade-ID equality, transaction order or gameplay
permissions.

## Cases and independent expectations

Every row is a read/write/length fixture unless marked malformed/unsupported.
All fields omitted from a status-only row are absent, not zero-filled.

| ID | File | Bytes | Fields / branch / expected error |
| --- | --- | --- | --- |
| TRADE-STATUS-00 | [status-00.hex](status-00.hex) | 4 | status 0 BUSY |
| TRADE-STATUS-01 | [status-01.hex](status-01.hex) | 12 | status 1 BEGIN_TRADE; GUID 0807060504030201 |
| TRADE-STATUS-02 | [status-02.hex](status-02.hex) | 8 | status 2 OPEN_WINDOW; trade ID 11223344 |
| TRADE-STATUS-03 | [status-03.hex](status-03.hex) | 4 | status 3 TRADE_CANCELED |
| TRADE-STATUS-04 | [status-04.hex](status-04.hex) | 4 | status 4 TRADE_ACCEPT |
| TRADE-STATUS-05 | [status-05.hex](status-05.hex) | 4 | status 5 BUSY_2 |
| TRADE-STATUS-06 | [status-06.hex](status-06.hex) | 4 | status 6 NO_TARGET |
| TRADE-STATUS-07 | [status-07.hex](status-07.hex) | 4 | status 7 BACK_TO_TRADE |
| TRADE-STATUS-08 | [status-08.hex](status-08.hex) | 4 | status 8 TRADE_COMPLETE |
| TRADE-STATUS-09 | [status-09.hex](status-09.hex) | 4 | status 9 TRADE_REJECTED |
| TRADE-STATUS-0A | [status-0a.hex](status-0a.hex) | 4 | status 10 TARGET_TOO_FAR |
| TRADE-STATUS-0B | [status-0b.hex](status-0b.hex) | 4 | status 11 WRONG_FACTION |
| TRADE-STATUS-0C | [status-0c.hex](status-0c.hex) | 13 | status 12 CLOSE_WINDOW; inventory result 84, target error 01, limited-item ID 55667788 |
| TRADE-STATUS-0D | [status-0d.hex](status-0d.hex) | 4 | status 13 UNKNOWN_13; no unproven semantic label |
| TRADE-STATUS-0E | [status-0e.hex](status-0e.hex) | 4 | status 14 IGNORE_YOU |
| TRADE-STATUS-0F | [status-0f.hex](status-0f.hex) | 4 | status 15 YOU_STUNNED |
| TRADE-STATUS-10 | [status-10.hex](status-10.hex) | 4 | status 16 TARGET_STUNNED |
| TRADE-STATUS-11 | [status-11.hex](status-11.hex) | 4 | status 17 YOU_DEAD |
| TRADE-STATUS-12 | [status-12.hex](status-12.hex) | 4 | status 18 TARGET_DEAD |
| TRADE-STATUS-13 | [status-13.hex](status-13.hex) | 4 | status 19 YOU_LOGOUT |
| TRADE-STATUS-14 | [status-14.hex](status-14.hex) | 4 | status 20 TARGET_LOGOUT |
| TRADE-STATUS-15 | [status-15.hex](status-15.hex) | 4 | status 21 TRIAL_ACCOUNT |
| TRADE-STATUS-16 | [status-16.hex](status-16.hex) | 5 | status 22; slot FF, preserve raw sentinel |
| TRADE-STATUS-17 | [status-17.hex](status-17.hex) | 5 | status 23 NOT_ON_TAPLIST; slot 06 |
| TRADE-CLOSE-HIGH-RESULT | [close-high-result.hex](close-high-result.hex) | 13 | status 12; raw inventory result 00000104, target-error 01, limited-item ID 55667788; isolates u32 narrowing |
| TRADE-CLOSE-RAW | [close-raw.hex](close-raw.hex) | 13 | status 12; raw inventory result 00000104, target-error FE, limited-item ID 55667788; **not** result 04; synthetic preservation, no native-emission claim |
| TRADE-OPEN-SHORT | [open-short.hex](open-short.hex) | 4 | malformed; OPEN_WINDOW missing trade ID, truncation @4 |
| TRADE-OPEN-TRAIL | [open-trailing.hex](open-trailing.hex) | 9 | malformed; OPEN_WINDOW ends @8, trailing octet remains |
| TRADE-UNKNOWN-18 | [unknown-18.hex](unknown-18.hex) | 4 | unsupported selector 00000018 (decimal 24), no guessed tail |
| TRADE-UNKNOWN-HIGH | [unknown-high.hex](unknown-high.hex) | 8 | unsupported selector 00000102; never alias to OPEN_WINDOW |

For every known selector test every strict prefix, independently constructed
write and exact length; append one octet and reject trailing bytes. A strict
prefix retaining selector 2 is incomplete until all eight bytes exist, not a
valid status-only packet. Assert each selected field, not only enum equality.
No untrusted allocation/count exists in this packet; encoded bytes are bounded
by 13. Unknown selector errors differ from selected-tail truncation.

## Oracle comparison and provenance

Mandatory wow_messages pin `c649e09477528a36472f8c05baff60c0fc7db4d6`:

- `wow_message_parser/wowm/world/trade/smsg_trade_status.wowm:254–302`,
  TradeStatus values 0..23 and Wrath message branch.
- `wow_world_messages/src/world/wrath/smsg_trade_status.rs`, `read_inner:65–144`,
  `write_into_vec:241–285`, `size:298–333`, full-width status conversion and
  directional trait. No attached source byte tests.
- Declaration/codec omit trade ID on OPEN_WINDOW. Encoder/size return four bytes;
  reader accepts body sizes 4..13, consumes selector only on OPEN_WINDOW and does
  not itself establish exact selected-tail consumption.
- CLOSE_WINDOW reader @96 reads u32 then **`as u8`** before InventoryResult
  conversion; writer only re-emits the narrowed enum. `read_bool_u8` from
  `util/functions/base.rs:36–43` **panics** on any octet other than 0/1, including
  FE (`invalid integer for bool: 254`). Neither behavior preserves these raw
  non-layout scalars. Native validity of other Bool fields remains field-specific;
  do not replace this bug with global nonzero-to-true normalization.
- The same reference's `smsg_trade_status_extended.wowm` trade-ID comment
  explicitly says it must equal the OPEN_WINDOW trade ID. This corroborates the
  missing field rather than supplying independent bytes.

Mandatory AzerothCore pin `015976f5298ad374c4e6f8a8d22665946cb4ec32`:

- `src/server/game/Handlers/TradeHandler.cpp:35–62`,
  `WorldSession::SendTradeStatus`, actual serializer.
- BEGIN_TRADE writes full TraderGuid; **OPEN_WINDOW writes uint32(0)**;
  CLOSE_WINDOW writes uint32 result, uint8 target-error, uint32 limited-item ID;
  WRONG_REALM/NOT_ON_TAPLIST write uint8 slot; default no tail.
- `HandleBeginTradeOpcode:692–702` calls OPEN_WINDOW serializer for both peers;
  `HandleInitiateTradeOpcode:841–855` sends BEGIN_TRADE with initiating GUID;
  `HandleSetTradeItemOpcode:925–930` emits NOT_ON_TAPLIST with trade slot.
- `src/server/shared/SharedDefines.h:3804–3830` provides selector values.
  AC calls status 22 WRONG_REALM, gtker ONLY_CONJURED; same value/tail, different
  labels, not different layouts. AC has no named status 13.
- ByteBuffer scalar/full-GUID serializers add no alignment or implicit length.
  In-memory result/Bool types do not reduce their explicit wire widths.

Supplemental WowPacketParser `bdb1f22f134a7b324b689aa0462677d7b5125dea`:
`TradeHandler.cs::HandleTradeStatus:57–80`, parser interval
Zero..4.2.2 (thus **12340**, not the 4.3.4 bit-packed variant), independently
reads u32 trade ID on OPEN_WINDOW and corroborates every listed tail width/order.
Build-12340 opcode mapping identifies 0120 S→C. Generic later status handlers
are not substituted for this applicable branch.

A temporary external Rust probe reproduced the four-byte OPEN_WINDOW write,
CLOSE_WINDOW result 00000104 becoming 04 after read/write, and a panic on
raw target-error FE through pinned public reference APIs. The panic was caught
only by the external research probe to report the defective oracle behavior;
this is not a production panic policy or proposed local decoder path. Local
codecs/tests are implemented under SPEC-037; reference warnings remain.

Literal bytes were assembled independently from reviewed fields, not any encoder.
Nonzero trade ID and unequal close fields expose omission/order/narrowing.
`TRADE-CLOSE-RAW` deliberately demonstrates a representable unknown **non-layout**
result, not a malformed selector. The initialized native selector table is
retained in `.upstream/native-12340/spec-037/Trade-StatusDispatchTable.tsv` and
verified by `cache-spec-037-evidence.py`: status 11 maps to no-tail branch 0;
status 12 maps to u32/u8/u32 branch 5. This resolves, rather than preserves, an
earlier provisional inverted table reading. See [SPEC-037](../../../specs/implemented/SPEC-037-trade.md).

## Native-first review of all twelve opcode slots

Mandatory pins: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`,
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`. Native target is the cached
build-12340 PE SHA-256 `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`;
its `.text` SHA-256 is
`cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
Native extracts are reproducible with
`python3 .upstream/native-12340/cache-spec-037-evidence.py`. They are ignored
static research artifacts; tracked contracts below preserve findings.

| Opcode | Native build-12340 trace and body | wow_messages / AzerothCore comparison |
| --- | --- | --- |
| `0116 CMSG_INITIATE_TRADE` | `CGTradeInfo__InitiateTrade` `0x00703CF0..0x00703DF4`; `CDataStore` u32 opcode then u64 full target GUID via `0x0047B100`; body 8 bytes. | wowm/Rust full Guid agrees. AC `HandleInitiateTradeOpcode:721–724` reads ObjectGuid; agrees on wire width. |
| `0117 CMSG_BEGIN_TRADE` | `Trade_C_BeginTrade` `0x00703E00..0x00703E6F`; opcode only, empty body. | wowm/Rust empty. AC `HandleBeginTradeOpcode` ignores body; not exact-length proof. |
| `0118 CMSG_BUSY_TRADE` | `Trade_C_PlayerBusy` `0x00703E70..0x00703EDF`; opcode only. | wowm/Rust empty. AC `HandleBusyTradeOpcode` ignores body. |
| `0119 CMSG_IGNORE_TRADE` | `Trade_C_PlayerIgnored` `0x00703EE0..0x00703F4F`; opcode only. | wowm/Rust empty. AC `HandleIgnoreTradeOpcode` ignores body. |
| `011A CMSG_ACCEPT_TRADE` | `Trade_C__AcceptTrade` `0x00703F50..0x00703FC4`; writes u32 `m_playerTrade.m_stateIndex[1]` from `0x00CA0B70`; body 4 bytes. | wowm and Rust u32 agree. AC `HandleAcceptTradeOpcode:237` does not read it; this server handler behavior does not override native client serialization. |
| `011B CMSG_UNACCEPT_TRADE` | `Trade_C_UnacceptTrade` `0x00703FD0..0x0070403F`; opcode only. | wowm/Rust empty. AC `HandleUnacceptTradeOpcode` ignores body. |
| `011C CMSG_CANCEL_TRADE` | `Trade_C_CancelTrade` `0x00704040..0x007040AF`; opcode only. | wowm/Rust empty. AC `HandleCancelTradeOpcode` ignores body. |
| `011D CMSG_SET_TRADE_ITEM` | `Trade_C_AddItem` `0x007040B0..0x0070419D`; three u8 writes in order: trade slot, bag index, slot; body 3 bytes. | wowm/Rust three u8 fields agree. AC `HandleSetTradeItemOpcode:870–878` reads same order; later slot/item eligibility checks are server policy, not codec validation. |
| `011E CMSG_CLEAR_TRADE_ITEM` | `Trade_C_RemoveItem` `0x007041A0..0x0070421F`; u8 trade slot; body 1 byte. | wowm/Rust and AC `HandleClearTradeItemOpcode:935–938` agree. |
| `011F CMSG_SET_TRADE_GOLD` | `CGTradeInfo::AddMoney`, `RemoveMoney`, `SetMoney` at `0x00704220`, `0x00704320`, `0x007043C0`; each writes u32 amount; body 4 bytes. | wowm/Rust u32 agrees. AC `HandleSetTradeGoldOpcode:858–862` reads u32. Client affordability/arithmetic rules are excluded. |
| `0120 SMSG_TRADE_STATUS` | Registered to `CGTradeInfo__OnTradeStatus` at `0x007044A0`; u32 selector, then native selected tails listed above. | AC `SendTradeStatus:35–62` agrees on widths/order. wowm/Rust omit OPEN_WINDOW trade ID and narrow CLOSE_WINDOW result; see ORACLE-037. |
| `0121 SMSG_TRADE_STATUS_EXTENDED` | Registered to `CGTradeInfo__OnTradeUpdated` at `0x00704680`; 21-byte prefix plus zero or more 73-byte records until enclosing reader end. | wowm/Rust use Bool and fixed seven records; AC `SendUpdateTrade:74–133` writes standard seven. These source shapes do not prove a seven-record native validity rule. |

### Native selector and extended-update findings

`CGTradeInfo__OnTradeStatus` reads status u32 with helper `0x0047B3C0`,
checks `status <= 23`, then indexes the initialized byte table at
`0x00704664`; jump targets are in the initialized dword table at
`0x00704644`. The cached `Trade-StatusDispatchTable.tsv` preserves all 24
mappings and resolved target addresses. Selector bytes, statuses 0 through 23:

```text
00 01 02 03 07 00 00 07 04 07 00 00 05 03 00 00 00 00 00 00 00 00 06 06
```

Dispatch target `0x007044E4` reads full u64 GUID (status 1);
`0x00704517` reads trade-ID u32 (status 2);
`0x007045B5` reads inventory-result u32, target-error u8 and limited-item u32
(status 12); `0x00704567` reads slot u8 (statuses 22/23). Other known selector
targets read no selected tail. The initialized table directly resolves the
provisional inverted interpretation: status 11 is no-tail; status 12 selects
u32/u8/u32. This matches the full status switch in wowdecomp `Trade_C.cpp`
and AzerothCore `SendTradeStatus`; no source discrepancy remains for those
branches. Native readers `0x0047B340`, `0x0047B3C0`, and `0x0047B400` read u8,
u32, and u64 respectively, with bounds helper `0x0047B290`.

Native `CGTradeInfo__OnTradeUpdated` reads, in order, raw side u8, trade ID u32,
client-state index u32, state index u32, money u32, and enchant spell u32.
It then loops while the CDataStore read offset is below message size. Each record
is exactly 73 bytes: slot u8; item ID, display ID, stack count and wrapped word
as four u32; gift-creator full GUID; permanent enchant u32; three socket-enchant
u32s; item-creator full GUID; then spell charges, suffix factor, random-property
ID, lock ID, max durability and durability as six u32s. Native reads raw side
and wrapped values without canonical-boolean checks, and reads records through
the enclosing message end. The decoder therefore preserves these raw words,
uses the body remainder rather than either wowm count-labelled word, rejects a
non-multiple-of-73 remainder, and applies no arbitrary list cap. This establishes
wire record boundaries; it does not promise the client safely handles
out-of-range side or slot values.

The native two counter words are not item counts: the first is compared with
`s_clientStateIndex` for side zero; the second is stored to
`m_playerTrade.m_stateIndex[side]`. wowm labels them `trade_slot_count1/2`, and
AC emits `TRADE_SLOT_COUNT` in both words; the bytes remain two raw u32s. AC's
`TradeSlot` writer confirms 73-byte field order. The fixed-seven Rust array and
AC's seven-slot writer describe those implementations, not native input
cardinality. Applicable pre-4.2.2 WPP parsing reads item records to message end;
it is supplemental only and does not replace native evidence.

### Remaining source limits and local fixtures

Native code establishes client sender/receiver paths and reads/writes, not
server emission, network frame boundaries, trailing-byte policy, EOF acceptance,
or captures. AC handlers that ignore a CMSG body are not treated as proof of
empty native requests. AC's gameplay validation and normal seven-slot output
are not codec constraints. Status 22 has conflicting labels WRONG_REALM
(AzerothCore) and ONLY_CONJURED (wowm); local representation uses neutral raw
status-slot variants rather than asserting either meaning. Status 13 remains
neutral.

Client request fixtures are independently authored literal bytes:

| Fixture | File | Length | Expected wire fields |
| --- | --- | ---: | --- |
| `S037-0116-CS-INITIATE-FULL-GUID` | `cmsg-initiate-trade-full-guid.hex` | 8 | full GUID `efcdab8967452301` |
| `S037-0117-CS-BEGIN-EMPTY` | `cmsg-begin-trade-empty.hex` | 0 | no fields |
| `S037-0118-CS-BUSY-EMPTY` | `cmsg-busy-trade-empty.hex` | 0 | no fields |
| `S037-0119-CS-IGNORE-EMPTY` | `cmsg-ignore-trade-empty.hex` | 0 | no fields |
| `S037-011A-CS-ACCEPT-STATE-INDEX` | `cmsg-accept-trade-state-index.hex` | 4 | raw state-index u32 `89abcdef` |
| `S037-011B-CS-UNACCEPT-EMPTY` | `cmsg-unaccept-trade-empty.hex` | 0 | no fields |
| `S037-011C-CS-CANCEL-EMPTY` | `cmsg-cancel-trade-empty.hex` | 0 | no fields |
| `S037-011D-CS-SET-ITEM-RAW` | `cmsg-set-trade-item-raw-fields.hex` | 3 | raw octets `06 80 ff` |
| `S037-011E-CS-CLEAR-ITEM-RAW` | `cmsg-clear-trade-item-raw-slot.hex` | 1 | raw slot `fe` |
| `S037-011F-CS-SET-GOLD-RAW` | `cmsg-set-trade-gold-raw-u32.hex` | 4 | raw u32 `a1b2c3d4` |
| `S037-0121-SC-UPDATE-EMPTY-ITEMS` | `trade-update-empty-items.hex` | 21 | raw prefix; zero records |
| `S037-0121-SC-UPDATE-ONE-ITEM` | `trade-update-one-item-raw-fields.hex` | 94 | unequal nonzero fields, raw side/wrapped, high GUIDs |
| `S037-0121-SC-UPDATE-TWO-ITEMS` | `trade-update-two-items-raw-fields.hex` | 167 | two unequal 73-byte records and distinct counters/currency |
| `S037-0121-SC-UPDATE-PARTIAL-RECORD` | `trade-update-partial-record.hex` | 22 | malformed final record; one slot octet only |

Bodies are synthetic expected-byte fixtures, not captures. The source review
and fixture IDs feed public tests in [`tests/spec_037.rs`](../../spec_037.rs).
Arbitrary-input/property tests run; no fuzz assurance is claimed. Static native
code does not establish server emission, captures, packet boundaries, or EOF
policy.
