# SPEC-035: Vendors, banks, trainers and auctions

Status: implemented and archived.

## Goal and scope

Own all 21 build-12340 world opcode slots listed below, with codecs for every
admitted direction and a reviewed nonblocking disposition where no native body
contract is admitted. Codecs own wire bodies only; no sockets, sessions,
application-model conversions, persistence, authorization, gameplay rules, or
server policy.

| Opcode | Message | Direction | Final disposition |
|---|---|---|---|
| `0x019E` | `CMSG_LIST_INVENTORY` | C→S | implemented |
| `0x019F` | `SMSG_LIST_INVENTORY` | S→C | implemented; zero-count tail and 150-item maximum corrections |
| `0x01A0` | `CMSG_SELL_ITEM` | C→S | implemented |
| `0x01A1` | `SMSG_SELL_ITEM` | S→C | implemented; excludes unread emulator extension |
| `0x01A2` | `CMSG_BUY_ITEM` | C→S | implemented |
| `0x01A3` | `CMSG_BUY_ITEM_IN_SLOT` | C→S | implemented |
| `0x01A4` | `SMSG_BUY_ITEM` | S→C | implemented |
| `0x01B0` | `CMSG_TRAINER_LIST` | C→S | implemented |
| `0x01B1` | `SMSG_TRAINER_LIST` | S→C | implemented |
| `0x01B2` | `CMSG_TRAINER_BUY_SPELL` | C→S | implemented |
| `0x01B3` | `SMSG_TRAINER_BUY_SUCCEEDED` | S→C | implemented; matching AzerothCore/wow_messages body; native receiver absent |
| `0x01B4` | `SMSG_TRAINER_BUY_FAILED` | S→C | implemented; raw reason retained |
| `0x01B7` | `CMSG_BANKER_ACTIVATE` | C→S | implemented |
| `0x01B8` | `SMSG_SHOW_BANK` | S→C | implemented |
| `0x01B9` | `CMSG_BUY_BANK_SLOT` | C→S | implemented |
| `0x01BA` | `SMSG_BUY_BANK_SLOT_RESULT` | S→C | implemented; raw result retained |
| `0x0256` | `CMSG_AUCTION_SELL_ITEM` | C→S | implemented; counted item records |
| `0x0282` | `CMSG_AUTOSTORE_BANK_ITEM` | C→S | implemented |
| `0x0283` | `CMSG_AUTOBANK_ITEM` | C→S | implemented |
| `0x0290` | `CMSG_BUYBACK_ITEM` | C→S | implemented |
| `0x02A8` | `CMSG_REPAIR_ITEM` | C→S | implemented; raw u8 guild-bank flag |

The native-first, per-row disassembly/source comparison, evidence locators,
source disagreements, exact body lengths and disposition rationale are in the
[SPEC-035 source-review dossier](../../tests/fixtures/spec_035/source-review.md).
Pinned sources: wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6` and
AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`. Native target image is
build 12340, SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`.

## Wire contract

All scalars use little-endian encoding. Full GUIDs are u64. Preserve raw integer,
boolean-like, result, state, and sentinel values unless the native wire contract
requires rejection. Successful decoding proves wire structure only; it does not
prove identity, authorization, gameplay eligibility, or application meaning.

- `SMSG_LIST_INVENTORY` starts with full vendor GUID and u8 count. Native
  `CGPlayer_C__OnVendorInventory` rejects counts above `0x96` (150) before
  reading records; admitted nonempty counts are 1..=150, with eight u32 words
  per record. A zero count has one raw result octet: body length is 10 bytes for
  zero records, otherwise `9 + 32 * count` (maximum 4,809 bytes). Native and
  AzerothCore correct wow_messages' zero-count omission; native and
  AzerothCore's `MAX_VENDOR_ITEMS` agree on the 150-item maximum. See
  `ORACLE-035-VENDOR-LIST-EMPTY-TAIL` and
  `ORACLE-035-VENDOR-LIST-MAX-COUNT`.
- Trainer request is one GUID (8 bytes); purchase request and success response
  are GUID + spell u32 (12 bytes); failure response is GUID + spell u32 + raw
  reason u32 (16 bytes).
  Trainer list is GUID + trainer type u32 + spell count u32 + 38-byte records +
  NUL-terminated greeting. Each spell record is u32 spell ID, u8 state, three
  u32 cost/rank words, u8 required level, two u32 skill words, and three u32
  required-spell IDs. Encoded length is `16 + 38*n + greeting_bytes + 1`.
  Native `CGPlayer_C__OnTrainerList` calls `CDataStore::GetString` (`0047B480`)
  with a 0x800-byte destination (`006D1493–006D14A1`). The helper scans
  available bytes up to requested capacity, consumes a found NUL, and on
  capacity exhaustion without NUL advances past datastore end and clears the
  destination's first byte (`0047B504–0047B51D`, `0047B526–0047B554`). This is
  client-buffer behavior, not an evidenced protocol maximum or explicit
  rejection rule; codec imposes no greeting cap and still requires a terminating
  NUL within supplied body. Native exact-EOF behavior remains unestablished.
- `SMSG_TRAINER_BUY_SUCCEEDED` is 12 bytes: trainer GUID u64 and spell ID u32.
  Pinned AzerothCore has operative writers and wow_messages declares the same
  shape; native evidence is silent on body bytes and has no registered B3
  receiver. Codec admits matching source-defined S→C layout without claiming
  that unmodified client consumes it. All seven native literal hits are
  disambiguated in the dossier.
- Bank activation, show-bank, and buy-bank-slot each carry one GUID (8 bytes);
  bank-slot result carries one raw u32 (4 bytes). Auto-bank and auto-store each
  carry distinct opcode plus two raw u8 bag/slot values (2 bytes).
- Auction sell carries auctioneer GUID, u32 item-record count, that many
  `(item GUID u64, quantity u32)` rows, then starting bid, buyout and duration
  as u32s. Exact length is `24 + 12*n`; count feasibility is checked before
  allocation/iteration, but no emulator/gameplay item cap is imposed. Native
  and AzerothCore establish repeated records. Pinned generated
  `wow_world_messages/src/world/wrath/cmsg_auction_sell_item.rs` functions
  `read_inner`, `write_into_vec`, and `size_without_header` enforce/emit fixed
  36-byte form; no message-specific `.wowm` test fixture exists. This
  generated-code defect is corrected in `ORACLE-035-AUCTION-COUNTED-RECORDS`.
- Buyback carries vendor GUID + raw u32 slot. Repair carries NPC GUID, item GUID,
  and raw guild-bank u8. Native repair-all and repair-one senders emit canonical
  0/1, but no native receiver establishes rejection of other octets. AzerothCore
  reads the field as u8 without validation, so the codec preserves all values;
  see `ORACLE-035-REPAIR-RAW-OCTET`. The exhaustive 146-hit `0x02A8` immediate
  report is fully classified in the source-review dossier.

Shared checked reader/writer primitives are used. Variable counts are checked
with checked arithmetic against remaining body bytes before reserve or loops;
fallible reserves map to typed errors. Complete decoders reject trailing bytes.
Owned encoders validate sizes/capacity before returning a buffer, so no partial
output escapes. There is no stateful crypto or retry state in these codecs.

## Evidence, fixtures and tests

- All 21 message directions have public typed encode/decode codecs across 21
  owned opcode slots. Message and `VendorItem` fields are private; constructors
  and read-only accessors expose validated/raw-preserving values. The public
  `VendorItemFields` bundle is construction input, not decoded message storage.
  `SmsgListInventory::try_new` accepts explicit `VendorInventoryContents::{Empty,
  Items}` branches; empty item vectors are rejected and the 150-item bound is
  checked before constructing a message.
  B3 uses matching operational AzerothCore and wow_messages
  contracts; native client receive behavior remains unestablished.
- `tests/fixtures/spec_035/README.md` indexes 28 independent valid synthetic
  body literals and one malformed count fixture: earlier SPEC-070 provisional
  literals plus trainer (including B3), bank, transfer, auction, and vendor
  count-boundary cases. They are hand-authored expected bytes, not
  oracle output or captures. `tests/spec_035.rs` asserts public values, exact
  bytes and lengths, every strict prefix, forbidden trailing bytes, conditional
  inventory shape, raw high values, malformed counts, all repair-flag octets,
  and opcode directions. Inventory-list tests assert explicit empty/items
  variants and `try_new` rejects an empty items variant.
- Structured property tests reach counted trainer and auction rows; arbitrary
  byte property tests exercise decoder no-panic/round-trip behavior. No fuzz
  target or fuzz assurance is claimed. No capture provenance is claimed.
- `make check` passes locally: nightly formatting, all-target/all-feature
  Clippy, all-feature tests/doctests including architecture, and warning-denied
  rustdoc. Independent review, hosted CI, captures, and fuzz assurance remain
  unavailable or unclaimed.
- Earlier nine SPEC-070 provisional codecs are now owned and reviewed under this
  spec; their historical detailed native findings remain in
  `docs/evidence/spec-070-native-review.md`.

The [shared feature contract](../CONTRACT.md) remains normative. No application
caps, gameplay checks, status enums that discard raw bits, generator, or new
third-party dependency were added.
