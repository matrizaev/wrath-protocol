# SPEC-038: Auction messages

Status: unimplemented.

**Planning/evidence status:** source-backed candidate contracts and explicit
blocking research obligations; not a claim of completed compatibility.

Prerequisites: [SPEC-037](implemented/SPEC-037-trade.md). Numeric implementation order still applies.

## Goal

Cover auction hello/list/search/bid/sell/remove/results and owner/bidder/pending-sale notifications.

## Scope

Own the following 14 world opcode slots, including catalog-only rows.
Encode and decode every independently admitted direction.

| Opcode | Message / aliases | Direction evidence | Layout evidence |
| --- | --- | --- | --- |
| `0x0255` | `MSG_AUCTION_HELLO` | C↔S | gt-layout; MSG review |
| `0x0258` | `CMSG_AUCTION_LIST_ITEMS` | C→S | gt-layout |
| `0x0259` | `CMSG_AUCTION_LIST_OWNER_ITEMS` | C→S | gt-layout |
| `0x025A` | `CMSG_AUCTION_PLACE_BID` | C→S | gt-layout |
| `0x025B` | `SMSG_AUCTION_COMMAND_RESULT` | S→C | gt-layout |
| `0x025C` | `SMSG_AUCTION_LIST_RESULT` | S→C | gt-layout |
| `0x025D` | `SMSG_AUCTION_OWNER_LIST_RESULT` | S→C | gt-layout |
| `0x025E` | `SMSG_AUCTION_BIDDER_NOTIFICATION` | S→C | gt-layout |
| `0x025F` | `SMSG_AUCTION_OWNER_NOTIFICATION` | S→C | gt-layout |
| `0x0264` | `CMSG_AUCTION_LIST_BIDDER_ITEMS` | C→S | gt-layout |
| `0x0265` | `SMSG_AUCTION_BIDDER_LIST_RESULT` | S→C | gt-layout |
| `0x028D` | `SMSG_AUCTION_REMOVED_NOTIFICATION` | S→C | gt-layout |
| `0x048F` | `CMSG_AUCTION_LIST_PENDING_SALES` | C→S | gt-layout |
| `0x0490` | `SMSG_AUCTION_LIST_PENDING_SALES` | S→C | gt-layout |

Excluded: socket/runtime/session orchestration, application conversions,
persistence and gameplay policy; unrelated feature opcodes. No production
reference-code dependency or ongoing source generator.

## Wire contract

The [shared contract](CONTRACT.md) is normative for validation, unknown values,
bounds, directions, errors, evidence and completion. Additional requirements:

- Auction query filters retain byte-length/NUL string rules, class/subclass/inventory/quality/level flags, list offset and Wrath-specific search fields.
- Auction records include complete enchantment arrays, random-property/suffix fields, item quantity/charges, owner/bidder GUIDs, prices/time and all count/total/continuation fields. Result opcodes have condition-selected tails.
- Money and quantities remain exact wire values; do not set auction duration, price, matching filters, buyout eligibility or auction-house routing policy.

## Protocol boundary

Use strong protocol-specific values and typed errors. A decoded packet proves
its reviewed wire structure, not identity, authorization, game-content validity
or eligibility. Caller-owned adapters perform application interpretation.

## Acceptance tests

Apply the per-message/direction matrix in [CONTRACT.md](CONTRACT.md), including
literal independent read/write fixtures, exact sizes, all conditional shapes,
truncation, malformed input, unknown-value behavior and direction checks.

- Independent fixtures cover zero/two auction entries, each result-tail shape, all filter fields and pending-sale record strings.
- Use different owner/bidder GUIDs and price words, nonzero enchantment tails, and result errors that append extra item/bidder data.
- Test list count/total distinctions, every query string boundary and maximum encodable counts/money words.

## Evidence and completion gate

Pinned gtker fork revision: `c649e09477528a36472f8c05baff60c0fc7db4d6`.
Pinned AzerothCore revision: `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
Paths in source notes are relative to the corresponding reference checkout.
Opcode registration/body-use locators for every owned row appear in
[COVERAGE.md](COVERAGE.md); registration status is not a wire-validity rule.

Additional reference locations to inspect, not claimed exhaustive evidence:

- `src/server/game/Handlers/AuctionHouseHandler.cpp`
- `src/server/game/AuctionHouse`

Before implementation, inspect matching source declarations, Rust codecs/manual
helpers and tests plus AzerothCore readers/writers; freeze reviewed field
tables and independent expected bytes. Resolve every blocker and native-build
discrepancy. Do not declare coverage from round trips or opaque forwarding.
Run all project quality gates, update coverage/fixture statuses, then move only
this completed active spec to `implemented/`.

## Source-layout candidate appendix

Field order below is a research baseline, not an unchecked adoption of oracle
behavior. Scalars are little-endian unless framing/field evidence says
otherwise. `mask predicate` retains the source selector names; review whether
it tests any/all bits and its branch precedence. Optional tails and self-size
coverage require field-specific review. Specialized types and nested records
are indexed in [WIRE-TYPES.md](WIRE-TYPES.md). Source constants/ranges are
observations, not automatically valid input restrictions.

### `MSG_AUCTION_HELLO_Client` (C→S declaration)

Definition: `wow_message_parser/wowm/world/auction/msg/msg_auction_hello_client.wowm:1–5`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 1; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
auctioneer: Guid<u64>
```

### `MSG_AUCTION_HELLO_Server` (S→C declaration)

Definition: `wow_message_parser/wowm/world/auction/msg/msg_auction_hello_server.wowm:15–21`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/msg_auction_hello_server.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
auctioneer: Guid<u64>
auction_house: AuctionHouse<u32; numeric catalog>
auction_house_enabled: Bool<u8>
```

### `CMSG_AUCTION_LIST_ITEMS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_items.wowm:23–41`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_auction_list_items.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
auctioneer: Guid<u64>
list_start_item: u32
searched_name: CString<NUL>
minimum_level: u8
maximum_level: u8
auction_slot_id: u32
auction_main_category: u32
auction_sub_category: u32
auction_quality: ItemQuality<u32; numeric catalog>
usable: u8
is_full: u8
amount_of_sorted_auctions: u8; count/length for sorted_auctions; reference range 0..12 (review)
sorted_auctions: AuctionSort[amount_of_sorted_auctions]
```

### `CMSG_AUCTION_LIST_OWNER_ITEMS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_owner_items.wowm:3–8`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
auctioneer: Guid<u64>
list_from: u32
```

### `CMSG_AUCTION_PLACE_BID` (C→S declaration)

Definition: `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_place_bid.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
auctioneer: Guid<u64>
auction_id: u32
price: Gold
```

### `SMSG_AUCTION_COMMAND_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/auction/smsg/smsg_auction_command_result.wowm:88–97`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_auction_command_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
auction_id: u32
action: AuctionCommandAction<u32; numeric catalog>
result: AuctionCommandResult<u32; numeric catalog>
if selector(result; ERR_INVENTORY):
    inventory_result: InventoryResult<u8; numeric catalog>
```

### `SMSG_AUCTION_LIST_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/auction/smsg/smsg_auction_list_result.wowm:9–16`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_auction_list_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
count: u32; count/length for auctions
auctions: AuctionListItem[count]
total_amount_of_auctions: u32
auction_search_delay: Milliseconds
```

### `SMSG_AUCTION_OWNER_LIST_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/auction/smsg/smsg_auction_owner_list_result.wowm:9–16`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_auction_owner_list_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
count: u32; count/length for auctions
auctions: AuctionListItem[count]
total_amount_of_auctions: u32
auction_search_delay: Milliseconds
```

### `SMSG_AUCTION_BIDDER_NOTIFICATION` (S→C declaration)

Definition: `wow_message_parser/wowm/world/auction/smsg/smsg_auction_bidder_notification.wowm:39–50`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_auction_bidder_notification.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
auction_house: AuctionHouse<u32; numeric catalog>
auction_id: u32
bidder: Guid<u64>
bid_sum: u32
new_highest_bid: u32
out_bid_amount: u32
item_template: u32
item_random_property_id: u32
```

### `SMSG_AUCTION_OWNER_NOTIFICATION` (S→C declaration)

Definition: `wow_message_parser/wowm/world/auction/smsg/smsg_auction_owner_notification.wowm:15–26`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_auction_owner_notification.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
auction_id: u32
bid: u32
auction_out_bid: u32
bidder: Guid<u64>
item: Item
item_random_property_id: u32
time_left: f32 bits
```

### `CMSG_AUCTION_LIST_BIDDER_ITEMS` (C→S declaration)

Definition: `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_bidder_items.wowm:3–10`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
auctioneer: Guid<u64>
start_from_page: u32
amount_of_outbid_items: u32; count/length for outbid_item_ids
outbid_item_ids: u32[amount_of_outbid_items]
```

### `SMSG_AUCTION_BIDDER_LIST_RESULT` (S→C declaration)

Definition: `wow_message_parser/wowm/world/auction/smsg/smsg_auction_bidder_list_result.wowm:9–16`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_auction_bidder_list_result.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
count: u32; count/length for auctions
auctions: AuctionListItem[count]
total_amount_of_auctions: u32
auction_search_delay: Milliseconds
```

### `SMSG_AUCTION_REMOVED_NOTIFICATION` (S→C declaration)

Definition: `wow_message_parser/wowm/world/auction/smsg/smsg_auction_removed_notification.wowm:3–9`.

Rust codec/re-export: locate matching Wrath re-export/manual codec before implementation.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
item: Item
item_template: u32
random_property_id: u32
```

### `CMSG_AUCTION_LIST_PENDING_SALES` (C→S declaration)

Definition: `wow_message_parser/wowm/world/auction/cmsg/cmsg_auction_list_pending_sales.wowm:1–5`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/cmsg_auction_list_pending_sales.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
auctioneer: Guid<u64>
```

### `SMSG_AUCTION_LIST_PENDING_SALES` (S→C declaration)

Definition: `wow_message_parser/wowm/world/auction/smsg/smsg_auction_list_pending_sales.wowm:15–20`.

Rust codec/re-export: `wow_world_messages/src/world/wrath/smsg_auction_list_pending_sales.rs`.

Attached source fixture cases: 0; inspect actual version/build
provenance. These are not independent local expected-byte fixtures.

```text
amount_of_pending_sales: u32; count/length for pending_sales
pending_sales: PendingAuctionSale[amount_of_pending_sales]
```
