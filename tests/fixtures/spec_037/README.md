# SPEC-037 — Trade status selector matrix

Build **12340**, **S→C**, **SMSG_TRADE_STATUS 0120**. All files are complete
**body-only** inputs; no world opcode/header. Synthetic independent literals,
not captures or executable codec tests. Other trade messages, extended updates
and native slot-list boundary rules remain separate unfinished research.

## Reviewed layout correction

Status is u32 LE at offset 0. Branches are:

| Status values | Following fields | Exact body bytes |
| --- | --- | --- |
| 1 BEGIN_TRADE | full GUID u64 LE @4 | 12 |
| 2 OPEN_WINDOW | trade ID u32 LE @4 | **8**, not gtker's 4 |
| 12 CLOSE_WINDOW | raw inventory-result u32 LE @4; raw target-error u8 @8; item-limit-category ID u32 LE @9 | 13 |
| 22 WRONG_REALM / ONLY_CONJURED, 23 NOT_ON_TAPLIST | raw slot u8 @4 | 5 |
| 0, 3..11, 13..21 | no following fields | 4 |

Known status labels 0..23 fix layout; unsupported selectors retain all 32 bits in
an unsupported-layout error rather than taking AC's catch-all writer default.
Do not silently discard a selected tail or accept overlong bodies within the
reference's broad 4..13-byte precheck. Status 13 has no semantic claim beyond the
reference's UNKNOWN_13 label and status-only branch; it is not a native capture.

Inventory result in CLOSE_WINDOW **does not select a tail**. Preserve all 32 bits,
including unknown values; never narrow to u8. Preserve raw target-error octet,
trade ID, slot FF sentinel and full GUID. Do not enforce inventory membership,
slot <7, funds, trade-ID equality, transaction order or gameplay permissions.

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
| TRADE-STATUS-0C | [status-0c.hex](status-0c.hex) | 13 | status 12 CLOSE_WINDOW; inventory result 84, target error 01, item-limit category 55667788 |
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
| TRADE-CLOSE-HIGH-RESULT | [close-high-result.hex](close-high-result.hex) | 13 | status 12; raw inventory result 00000104, target-error 01, category 55667788; isolates u32 narrowing |
| TRADE-CLOSE-RAW | [close-raw.hex](close-raw.hex) | 13 | status 12; raw inventory result 00000104, target-error FE, category 55667788; **not** result 04; synthetic preservation, no native-emission claim |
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

## Two-source comparison and provenance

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
  CLOSE_WINDOW writes uint32 result, uint8 target-error, uint32 category;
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
this is not a production panic policy or proposed local decoder path. Existing
reference warnings remain; no local codec compatibility test was implemented.

Literal bytes were assembled independently from reviewed fields, not any encoder.
Nonzero trade ID and unequal close fields expose omission/order/narrowing.
`TRADE-CLOSE-RAW` deliberately demonstrates a representable unknown **non-layout**
result, not a malformed selector. Source agreement on standard seven-slot
extended updates does **not** settle whether extended updates admit fewer slots
or which of its two words controls them; that native boundary remains open.
See [SPEC-037](../../../specs/SPEC-037-trade.md).
