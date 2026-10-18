# SPEC-035 vendor-message fixtures

Synthetic independent body literals for SPEC-070's provisional SPEC-035 subset.
Target is unmodified WoW 3.3.5a build 12340. No frame headers or captures.
Native-first field review is in [`docs/evidence/spec-070-native-review.md`](../../../docs/evidence/spec-070-native-review.md); pinned AzerothCore and wow_messages comparisons are recorded there. Assertions are in [`tests/spec_035.rs`](../../spec_035.rs).

| Fixture ID | File | Bytes | Message/direction | Literal and test intent |
| --- | --- | ---: | --- | --- |
| `S035-019E-CS-LIST-INVENTORY-GUID` | `list-inventory-request.hex` | 8 | `CMSG_LIST_INVENTORY`, C→S, `0x019E` | Full GUID little-endian. Native `ShopFromMerchant`; AC `ListInventory::Read`; wow_messages definition match. |
| `S035-019F-SC-LIST-INVENTORY-EMPTY-ERROR` | `list-inventory-empty-result.hex` | 10 | `SMSG_LIST_INVENTORY`, S→C, `0x019F` | Count zero plus raw error octet; native confirms required result tail omitted by wow_messages layout. |
| `S035-019F-SC-LIST-INVENTORY-TWO-RAW-ITEMS` | `list-inventory-two-items.hex` | 73 | `SMSG_LIST_INVENTORY`, S→C, `0x019F` | Two unequal 32-byte records; includes `u32::MAX` availability and other high-bit/raw fields. Native, AC, and wow_messages agree on record order; native/AC establish zero-count tail. |
| `S035-01A0-CS-SELL-ITEM-RAW-COUNT` | `sell-item-request.hex` | 20 | `CMSG_SELL_ITEM`, C→S, `0x01A0` | Full vendor/item GUIDs, raw u32 count. Native sender, AC reader, and wow_messages agree. |
| `S035-01A1-SC-SELL-ITEM-RAW-RESULT` | `sell-item-response-raw-result.hex` | 17 | `SMSG_SELL_ITEM`, S→C, `0x01A1` | Raw result octet. Native reader consumes 17 bytes; AC optional parameter extension excluded. |
| `S035-01A2-CS-BUY-ITEM-RAW-FIELDS` | `buy-item-request-raw-fields.hex` | 21 | `CMSG_BUY_ITEM`, C→S, `0x01A2` | Full vendor GUID, item/slot/count words and unknown octet. Native sender, AC reader, wow_messages agree. |
| `S035-01A3-CS-BUY-ITEM-IN-SLOT` | `buy-item-in-slot.hex` | 29 | `CMSG_BUY_ITEM_IN_SLOT`, C→S, `0x01A3` | Full vendor/bag GUIDs, item/vendor-slot words, bag-slot octet, count. Native sender widths/order corroborate AC and wow_messages. |
| `S035-01A4-SC-BUY-ITEM-SUCCESS` | `buy-item-success.hex` | 20 | `SMSG_BUY_ITEM`, S→C, `0x01A4` | Full vendor GUID and three raw u32 values. Native reader, AC writer, wow_messages agree. |
| `S035-0290-CS-BUYBACK-ITEM-RAW-SLOT` | `buyback-item-request.hex` | 12 | `CMSG_BUYBACK_ITEM`, C→S, `0x0290` | Full vendor GUID and raw u32 slot. Native sender, AC reader, wow_messages agree. |
| `S035-02A8-CS-REPAIR-ITEM-GUILD-BANK` | `repair-item-request.hex` | 17 | `CMSG_REPAIR_ITEM`, C→S, `0x02A8` | Full NPC/item GUIDs and canonical boolean true. Native sender paths establish field order and u8 width; AC reads u8; wow_messages defines Bool<u8> and accepts only 0/1. |

All literals are hand-authored from frozen fields, not emitted by a codec or
oracle. Read tests compare explicit values; separately constructed write values
must reproduce each literal. Every strict prefix and one trailing-byte case is
checked per layout. The counted-list tests cover u8 max 255, max+1 rejection,
infeasible declared count, both zero/nonzero shapes and preservation of raw
availability. Arbitrary-input testing complements fixtures; no fuzz assurance
or capture provenance is claimed.
