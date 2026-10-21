# SPEC-038 native case review

Each opcode-scoped fixture ID below occurs once and maps directly to same-named `.hex` file.
Byte lengths, expected fields, opcode and direction are tabulated in
[`README.md`](README.md). Fixtures are synthetic expectations, not captures.
Native evidence comes from identity-verified original build-12340 PE
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8` and
cached disassembly under `.upstream/native-12340/`. Pinned comparisons:

- wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`, paths relative to
  `.upstream/wowdecomp/WoW/Source/`.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`, paths relative to
  `.upstream/azerothcore-wotlk/src/server/game/`.
- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`, paths relative to
  `.upstream/wow_messages/`.

## Native path and source comparison

### N-HELLO

- Native registration maps `0x0255` to `CGAuctionHouse__OnAuctionHello`
  (`0x0059FF40`; retained excerpt `message-handler-excerpts/0x0059FF40_...asm`).
  Its S→C reads are one full 8-byte GUID, house u32, and enabled u8. Client-side
  auctioneer interaction passes full GUID to `MSG_AUCTION_HELLO`; the registered
  callback and `WorldSession::HandleAuctionHelloOpcode` at ACore
  `Handlers/AuctionHouseHandler.cpp` establish C→S direction/body. ACore
  `SendAuctionHello` writes GUID, house u32, enabled u8.
- wowm `msg_auction_hello_client.wowm` and `msg_auction_hello_server.wowm`, plus
  the pinned shared client/server codecs, agree on these widths. Preserve enabled
  as raw byte; do not normalize it to Bool.

| Fixture ID | Derivation |
| --- | --- |
| `S038-0255-CS-HELLO-READ` | Independent little-endian full-GUID literal, matching native client request and native server read. |
| `S038-0255-SC-HELLO-READ` | Independent GUID/u32/u8 literal; noncanonical `0xA5` verifies raw selector-byte preservation. |

### N-SEARCH

- Original `Script_QueryAuctionItems` (`0x0059BCF0`) in cached native `.text`
  writes `0x0258`, full GUID, page u32, NUL-terminated name, min/max u8,
  inventory/class/subclass/quality u32s, usable/full u8s, sort-count u8, and
  count pairs of raw u8 sort-column/u8 reverse values. The loop traverses 12
  criteria and writes only valid entries; count is therefore at most 12.
  wowdecomp `Ui/AuctionHouse_Scripts.cpp`, same function and offset, reconstructs
  the identical order. ACore `Handlers/AuctionHouseHandler.cpp`,
  `WorldSession::HandleAuctionListItems`, reads same fields; its `AUCTION_SORT_MAX`
  comparison corroborates 12. The native trace establishes emitted maximum, not
  application filter policy or validity of selector meanings.
- Counted layouts derive from widths directly: fixed fields total 33 bytes after
  the terminated name, plus the NUL and two bytes per criterion. Each fixture
  below is literal data; no generated writer supplies expectations.

| Fixture ID | Derivation |
| --- | --- |
| `S038-0258-CS-SEARCH-FILTERS-READ` | Three ASCII name bytes plus NUL; all filters nonzero/raw; two literal sort pairs including reverse bytes `02` and `FF`. |
| `S038-0258-CS-SEARCH-ZERO-SORT-READ` | Empty name is its NUL byte; all fixed filter values zero; explicit count zero. |
| `S038-0258-CS-SEARCH-MAX-SORT-READ` | Empty name, count `0C`, and 12 explicit column/reverse pairs; exact 58-byte body. |

### N-REQUESTS

- Native client sender `CGAuctionHouse::GetOwnerList` (`0x0059CC50`) emits
  `0x0259`, full GUID, start-offset u32, then independently emits `0x048F`
  with full GUID as side effect. `RequestListPendingSales` (`0x0059CD90`) also
  emits `0x048F` and GUID only. `BidderListItems` (`0x0059CE50`) emits `0x0264`,
  full GUID, page u32, count u32, then that many auction-ID u32s. Original
  `Script_PlaceAuctionBid` (`0x0059DA40`) emits `0x025A`, full GUID, auction ID
  u32, price u32. Matching wowdecomp
  `Ui/AuctionHouse.cpp` functions agree. ACore readers in
  `Handlers/AuctionHouseHandler.cpp` read the same field order. Its bidder-list
  policy checks `16 + count*4` and imposes its own cap; neither is native wire
  validity, so local codec validates count feasibility against input only.
- wowm CMSG declarations agree on byte layouts. Static client sender control
  flow plus corresponding native server readers establish direction and layout;
  cached extractor/name/literal hits alone are not used as proof.

| Fixture ID | Derivation |
| --- | --- |
| `S038-0259-CS-OWNER-LIST-READ` | Full GUID and independently chosen offset `0xAABBCCDD`. |
| `S038-025A-CS-PLACE-BID-READ` | Full GUID plus independent auction ID and price words. |
| `S038-0264-CS-BIDDER-LIST-READ` | Full GUID, page, count two, and two independent IDs; count/data boundary is explicit. |
| `S038-0264-CS-BIDDER-LIST-ZERO-COUNT-READ` | Distinct full GUID and page with explicit zero count; exact 16-byte body. |
| `S038-048F-CS-PENDING-SALES-REQUEST-READ` | Full 8-byte GUID only. |

### N-COMMAND

- Native `CGAuctionHouse__OnAuctionCommandResult` (`0x0059FFB0`) first reads
  auction ID, action, result as three u32 words. Result 0/action 2 reads one
  additional u32; result 1 reads one u32 inventory result; result 5 reads full
  8-byte GUID plus two u32 words. Result 0 with other action has no tail. The
  switch bounds result to 0..13 and dispatches only selectors 0, 1 and 5 to
  paths with datastore reads; selectors 2–4 and 6–13 route to no-read UI
  branches, while values above 13 use no-tail fallback. Selector 0 reads a u32
  only when action is 2; selector 1 reads its u32 before dispatch; selector 5
  reads a full GUID plus two u32s. Jump table bytes at `0x005A0444` are retained in
  `.upstream/native-12340/spec-038/auction-command-result-jump-table.txt`,
  reproduced by `python3 .upstream/native-12340/cache-spec-038-evidence.py`.
  In particular index 5 targets `0x005A023B`, which calls the 8-byte read helper
  `0x0047B400` then two 4-byte reads `0x0047B3C0`; index 6 targets fallback
  `0x005A0428`. Helpers' instruction bodies prove widths (8 and 4 bytes).
- ACore `WorldSession::SendAuctionCommandResult` in
  `Handlers/AuctionHouseHandler.cpp` writes ID/action/result and appends one
  u32 only for successful nonzero actions. Native handling narrows the action-0
  success case to the bid/action-2 reader. The wowm 3.3.5 command-result schema
  records the result-1 inventory selector but omits native result-5's GUID/u32/u32
  tail and its result-0/action-2 tail. Native instructions control. ACore uses
  matching result constants; source enum names do not constrain raw values.
- The library retains raw action, result, and inventory words. Its selected
  body model admits only native selector shapes listed above; no gameplay policy
  is inferred. Native callback does not prove packet EOF/trailing policy.

| Fixture ID | Derivation |
| --- | --- |
| `S038-025B-SC-SUCCESS-BID-READ` | Result 0/action 2 plus one independent u32 tail. |
| `S038-025B-SC-SUCCESS-OTHER-ACTION-READ` | Result 0/action 1, exactly the fixed 12-byte prefix. |
| `S038-025B-SC-INVENTORY-ERROR-READ` | Result 1 plus raw u32 tail, distinct from enum-narrowed u8 candidates. |
| `S038-025B-SC-HIGHER-BID-READ` | Result 5 plus full GUID, bid u32, increment u32; 28 bytes total. |
| `S038-025B-SC-SELECTOR-6-NO-TAIL-READ` | Selector 6 exercises native jump-table no-read fallback; exactly 12 bytes. |
| `S038-025B-SC-UNKNOWN-RESULT-READ` | `0xDEADBEEF` exceeds native selector-table range and uses no-tail fallback. |

### N-LISTS

- Native `0x025C` registration calls `CGAuctionHouse__OnAuctionList`
  (`0x0059E160`); owner and bidder registrations call `0x0059E480` and
  `0x0059ECD0`. Each reads count u32, then count auction records, then total
  count and search-delay u32s. The common Wrath record is 148 bytes: auction and
  item IDs; seven triples of u32 enchantment words; random property, suffix,
  quantity, charges and flags; full owner GUID; bid, minimum bid, buyout and
  time u32s; full highest-bidder GUID and highest bid. Native helper call sites
  show GUID reads as 8-byte operations and other scalars as 4-byte operations.
- ACore `AuctionHouseSearcher.cpp` `SearchListRequest`, `SearchOwnerListRequest`
  and `SearchBidderListRequest` write the same count/records/total/delay shape;
  `SearchableAuctionEntry::BuildAuctionInfo` writes the same item fields. The
  pinned wowm Wrath `smsg_auction_list_result.wowm` and shared `auction_common.wowm`
  agree on the fixed record and suffix. Native count is validated locally for
  checked width/arithmetic and remaining bytes before allocation; no arbitrary
  native count cap is introduced. `total_amount_of_auctions` remains distinct
  from page count.

| Fixture ID | Derivation |
| --- | --- |
| `S038-025C-SC-EMPTY-LIST-READ`, `S038-025D-SC-EMPTY-LIST-READ`, `S038-0265-SC-EMPTY-LIST-READ` | Count zero followed by explicit zero total and delay; row-specific literal files exercise each of three result opcodes. |
| `S038-025C-SC-TWO-RECORDS-READ`, `S038-025D-SC-TWO-RECORDS-READ`, `S038-0265-SC-TWO-RECORDS-READ` | Two independently written full 148-byte records with distinct IDs/GUIDs/nonzero enchantment words, followed by distinct large total and delay; each row has an explicit same-layout fixture copy. |

### N-NOTIFICATIONS

- Native `CGAuctionHouse__OnBidderNotification` (`0x005A0480`) reads two u32
  words, a full 8-byte GUID via `0x0047B400`, then four u32 words via
  `0x0047B3C0`: 32 bytes total. This complete handler read sequence conflicts
  with pinned wowm 3.3.5 `smsg_auction_bidder_notification.wowm`, which declares
  five u32 words after the GUID (36 bytes). Matching ACore
  `WorldSession::SendAuctionBidderNotification` writes four trailing u32s
  (`bidSum`, `diff`, item template, zero), so native and ACore agree on width;
  native code is authoritative. The local type retains each word and does not
  claim meanings beyond those used by implementation/source.
- Native `CGAuctionHouse__OnOwnerNotification` (`0x005A0790`) reads three u32s,
  full u64 GUID, then three u32s, including final float bits; total 32 bytes.
  ACore `SendAuctionOwnerNotification` writes exactly this shape and wowm's
  owner-notification declaration agrees. Preserve float as raw IEEE bits.
- Native `CGAuctionHouse__OnAuctionRemovedNotification` (`0x005A0AC0`) reads
  three u32s (12 bytes). wowm declares `Item` plus two u32s. AzerothCore
  registers the opcode but no matching notification writer was found; its source
  therefore does not corroborate body width. Preserve all three native words.

| Fixture ID | Derivation |
| --- | --- |
| `S038-025E-SC-BIDDER-NOTIFICATION-READ` | Four nonzero/distinct trailing words distinguish offsets; first two fields, GUID, and four words total exactly 32 bytes. |
| `S038-025F-SC-OWNER-NOTIFICATION-READ` | Distinct words and full GUID; `7FC01234` preserves a NaN payload exactly. |
| `S038-028D-SC-REMOVED-NOTIFICATION-READ` | Three distinct little-endian u32 words. |

### N-PENDING

- Native client sender `RequestListPendingSales` (`0x0059CD90`) writes opcode
  `0x048F` plus full GUID. ACore `WorldSession::HandleAuctionListPendingSales`
  reads a u64 GUID; its current response writer sends count u32 zero only.
- Native `CGAuctionHouse__OnOwnerPendingSalesList` (`0x0059E880`) reads count
  u32 then each record's two NUL-terminated byte strings, two u32 words, and a
  4-byte float. Both string reads pass `0x100` as destination capacity; the
  handler uses two 256-byte stack buffers. `CDataStore::GetString` at
  `0x0047B480` bounds copied bytes by that capacity and requires a terminator
  within it for a complete string, so each content is at most 255 bytes plus
  NUL. wowdecomp `AuctionHouse.cpp` reproduces `char subject[256]`, `char
  body[256]`, and `GetString(..., sizeof(...))`. Pinned wowm `CString` has no
  declared fixed cap; ACore's response currently sends count zero and its
  commented record writer does not independently establish one. Native bound
  controls: codec rejects strings whose terminator falls outside 256 wire bytes.

| Fixture ID | Derivation |
| --- | --- |
| `S038-0490-SC-EMPTY-PENDING-SALES-READ` | Count-zero response exactly as ACore writer currently emits. |
| `S038-0490-SC-ONE-PENDING-SALE-READ` | Count one; both strings are explicit NUL-terminated literals, followed by two distinct raw u32s and exact float bits. |
| `S038-0490-SC-MAX-STRINGS-READ` | Both fields contain 255 ASCII bytes plus NUL at byte 256; raw words and exact float bits follow. Literal is 528 bytes. |

The named regression in `tests/spec_038.rs` rejects 256 content bytes in each
field on both constructor and decoder paths; native `0x100` capacity includes
the terminator, so 255 is maximum content width.

## Pinned source comparison inventory

- **wowdecomp** (`b1c71b8bd108823bca952f16c6f83a7ad33b9648`):
  `Ui/AuctionHouse_Scripts.cpp` contains `Script_QueryAuctionItems` and
  `Script_PlaceAuctionBid`; `Ui/AuctionHouse.cpp` contains owner/bidder/pending request paths,
  auction registration and shutdown, plus the named `Packet_SMSG_*` receivers
  for hello, command/list results, notifications and pending sales. These are
  reconstruction/source checks only; the native paths above establish direction
  and body reads/writes.
- **AzerothCore** (`015976f5298ad374c4e6f8a8d22665946cb4ec32`):
  `Server/Protocol/Opcodes.cpp` registers CMSG/MSG handlers;
  `Handlers/AuctionHouseHandler.cpp` contains
  `HandleAuctionHelloOpcode`, `HandleAuctionListItems`,
  `HandleAuctionListOwnerItems`, `HandleAuctionPlaceBid`,
  `HandleAuctionListBidderItems`, `HandleAuctionListPendingSales`,
  `SendAuctionCommandResult`, `SendAuctionBidderNotification`, and
  `SendAuctionOwnerNotification`; `AuctionHouse/AuctionHouseSearcher.cpp`
  contains `SearchListRequest`, `SearchOwnerListRequest`,
  `SearchBidderListRequest`, and `SearchableAuctionEntry::BuildAuctionInfo`.
  Source-specific search caps and gameplay checks are not adopted as codec
  validity. Filename search found no dedicated auction packet fixture/test in
  this pinned checkout.
- **wow_messages** (`c649e09477528a36472f8c05baff60c0fc7db4d6`): declarations are
  under `wow_message_parser/wowm/world/auction/{auction_common.wowm,msg/,cmsg/,smsg/}`;
  Wrath generated codecs are under `wow_world_messages/src/world/wrath/`, with
  shared generated hello/notification codecs under
  `wow_world_messages/src/world/shared/`. `msg_auction_hello_client.wowm` is the
  only auction schema containing an authored `test` block, and that vector is
  tagged 1.12, not 3.3.5; other auction schemas have no authored message test
  blocks. Generated test-case printers are not independent vectors. The pinned
  Wrath schemas/codecs agree on ordinary field widths and 148-byte auction
  records, but generated enum constraints are not imposed on raw native selectors.
- **Material source discrepancies / decisions:** `SMSG_AUCTION_COMMAND_RESULT`
  wowm's 3.3.5 shape omits native result-0/action-2 and result-5 tails;
  `SMSG_AUCTION_BIDDER_NOTIFICATION` wowm is 36 bytes while native and ACore are
  32; `SMSG_AUCTION_LIST_PENDING_SALES` wowm `CString` lacks the native 255-byte
  content bound. `MSG_AUCTION_HELLO` house/enabled, search quality, command and
  inventory selectors are enums in parts of wowm but remain raw values in this
  codec. `SMSG_AUCTION_REMOVED_NOTIFICATION` uses wowm's 12-byte `Item` plus two
  u32s; native confirms 12 bytes but exposes only three raw u32 reads. Native
  evidence takes precedence in each disagreement.

## Exhaustive native literal-hit review

The complete per-opcode immediate-hit address inventory (109 hits across 14
rows), positive registration/sender sites and unrelated-literal dispositions is
in [`native-literal-dispositions.md`](native-literal-dispositions.md). The full
cached extractor output preserves instruction text at every address. These hits
were checked against registration, clear, sender and handler control flow; a
numeric literal or symbol-name overlap alone is never treated as opcode proof.

## Limits and accepted discrepancies

Native disassembly establishes direct registrations and parser/sender reads, not
server emission, captures, network frame boundaries, or native EOF policy.
Message body codecs here deliberately reject trailing bytes under the repository
complete-message contract. ACore source is corroboration, not authority for
application limits or native validity. wow_messages discrepancy for bidder
notification width and command-result conditional tails is tracked in
[`specs/KNOWN-ORACLE-BUGS.md`](../../../specs/KNOWN-ORACLE-BUGS.md).
