# SPEC-038: Auction messages

Status: **implemented and archived**.

Prerequisite: [SPEC-037](SPEC-037-trade.md). This spec owns 14 build-12340
world-opcode rows and 15 directional body codecs. It covers auction hello,
search, owner/bidder/pending requests, command/list results, notifications and
pending-sale results. Existing sell/remove body ownership remains in SPEC-035
and SPEC-020 respectively.

## Scope and rows

| Opcode | Message | Direction |
| --- | --- | --- |
| `0x0255` | `MSG_AUCTION_HELLO` | C↔S |
| `0x0258` | `CMSG_AUCTION_LIST_ITEMS` | C→S |
| `0x0259` | `CMSG_AUCTION_LIST_OWNER_ITEMS` | C→S |
| `0x025A` | `CMSG_AUCTION_PLACE_BID` | C→S |
| `0x025B` | `SMSG_AUCTION_COMMAND_RESULT` | S→C |
| `0x025C` | `SMSG_AUCTION_LIST_RESULT` | S→C |
| `0x025D` | `SMSG_AUCTION_OWNER_LIST_RESULT` | S→C |
| `0x025E` | `SMSG_AUCTION_BIDDER_NOTIFICATION` | S→C |
| `0x025F` | `SMSG_AUCTION_OWNER_NOTIFICATION` | S→C |
| `0x0264` | `CMSG_AUCTION_LIST_BIDDER_ITEMS` | C→S |
| `0x0265` | `SMSG_AUCTION_BIDDER_LIST_RESULT` | S→C |
| `0x028D` | `SMSG_AUCTION_REMOVED_NOTIFICATION` | S→C |
| `0x048F` | `CMSG_AUCTION_LIST_PENDING_SALES` | C→S |
| `0x0490` | `SMSG_AUCTION_LIST_PENDING_SALES` | S→C |

## Wire contracts

All methods encode/decode **message bodies only**, excluding opcode and frame
header. Integers are little-endian. Complete decoders reject truncation and
trailing bytes with typed errors. They validate the reviewed structure, not
identity, authorization, auction eligibility, search policy, or gameplay rules.

### Client-to-server

- `0x0255`: full 8-byte auctioneer GUID.
- `0x0258`: full GUID; start offset u32; NUL-terminated raw search bytes;
  minimum/maximum level u8; inventory, class, subclass and quality u32; usable
  and full-list u8; sort count u8; count raw `(column:u8, reverse:u8)` pairs.
  Build-12340 sender visits 12 sort slots and emits at most 12 pairs. Preserve
  raw selector/flag bytes. Search name has no invented size cap; construction
  rejects embedded NUL because NUL terminates the wire value.
- `0x0259`: full GUID and start offset u32.
- `0x025A`: full GUID, auction ID u32 and price u32.
- `0x0264`: full GUID, page u32, ID count u32 and that many auction-ID u32s.
  Check count arithmetic and feasibility against remaining body before reserve
  or iteration; no application cap is imposed.
- `0x048F`: full 8-byte auctioneer GUID.

### Server-to-client

- `0x0255`: full GUID, house selector u32 and raw enabled byte u8.
- `0x025B`: auction ID, action and result are u32. Result 0/action 2 appends
  one raw u32; result 1 appends one raw inventory-result u32; result 5 appends
  full u64 GUID plus two u32s. Result 0 with another action and all other result
  selectors have no tail. Preserve raw action/result words. Native selector 6
  reaches a no-read branch; selectors above 13 reach the no-tail fallback.
- `0x025C`, `0x025D`, `0x0265`: count u32; count fixed 148-byte records; total
  auction count u32; search delay u32. Each record has auction/item IDs u32,
  seven `(id,duration,charges)` u32 enchantment triples, random-property,
  suffix-factor, item-count, charges and flags u32, full owner GUID, start bid,
  minimum bid, buyout and remaining-time u32, full highest-bidder GUID and
  highest-bid u32. Page count and total count remain distinct. Validate checked
  count/size arithmetic and all record-plus-suffix bytes before allocation.
- `0x025E`: house u32, auction ID u32, full bidder GUID, then four raw u32s;
  native body width is 32 bytes.
- `0x025F`: auction ID, bid and outbid words u32; full bidder GUID; item and
  random-property words u32; exact time-left IEEE-754 bits as `types::F32Bits`.
  Width is 32 bytes; float bits are not normalized.
- `0x028D`: three raw u32 words, width 12 bytes.
- `0x0490`: count u32; each record contains two NUL-terminated raw byte strings,
  two raw u32s and exact f32 bits as `types::F32Bits`. Native receiver passes a
  256-byte destination capacity for each string, including NUL; content is at
  most 255 bytes. Validate
  both string widths and count feasibility using the minimum 14-byte record size
  before reserve/iteration. Reject embedded NUL in constructor data.

## Evidence and source discrepancies

Mandatory comparison used original build-12340 client disassembly, pinned
wowdecomp, matching AzerothCore, and wow_messages. Exact native function ranges,
field-by-field paths, source pins, disagreements, helper widths, fixture
interpretations and native limits are in
[the SPEC-038 native case review](../../tests/fixtures/spec_038/native-cases.md)
and [exhaustive native literal dispositions](../../tests/fixtures/spec_038/native-literal-dispositions.md).
The native cache retains command-result jump-table bytes and its reproducible
identity-checked extraction under `.upstream/native-12340/spec-038/`.

Native instructions establish direction and reads/writes for all admitted
rows; client sender traces establish request bodies. AzerothCore corroborates
most contracts but is not wire-validity authority. Native corrections and the
pending-sales buffer bound are recorded in
[ORACLE-038](../KNOWN-ORACLE-BUGS.md#oracle-038-auction-notification-width-and-command-result-tails):

1. Native bidder notification reads 32 bytes (four u32s after GUID); pinned
   wowm 3.3.5 declares five u32s after GUID (36 bytes). AzerothCore writer
   agrees with native 32-byte width.
2. Native command-result selector branches include result 0/action 2 and result
   5 tails omitted by pinned wowm. Native result-5 branch reads 8-byte GUID plus
   two u32s. ACore command-result writer does not emit that branch; that is not
   evidence of native absence.
3. Native pending-sales handler uses two 256-byte C-string destinations and
   passes capacity `0x100` to `CDataStore::GetString`; complete strings therefore
   allow at most 255 content bytes plus NUL. wowdecomp reproduces both 256-byte
   arrays. Pinned wowm `CString` schema has no such destination cap, and ACore's
   zero-count response/commented record writer does not independently establish
   it. Codec enforces bound needed by unmodified client receiver.

Native receive handlers do not prove server production, packet framing, capture
behavior, or EOF/trailing-byte policy. These codecs enforce repository
complete-body semantics; no native EOF claim is made.

## Implementation and tests

Canonical owner: `src/world/messages/auction/`; public types and codec paths are
re-exported by `auction::mod`. Existing shared `Reader`, `Writer`, `Guid`, and
typed codec errors are reused. No dependency, generator, application model,
socket/session orchestration or runtime state was added.

The fixture dossier
[`tests/fixtures/spec_038/README.md`](../../tests/fixtures/spec_038/README.md)
indexes 28 opcode-scoped fixture files containing 24 distinct synthetic exact-byte bodies. The linked
`native-cases.md` records each fixture's build, direction, boundary, expected
fields, derivation, source revisions/functions and evidence limits. Public
integration tests in `tests/spec_038.rs` independently construct read/write
expectations and cover:

- all 15 directional codecs, including all three list result opcodes, across 11 public integration tests;
- zero/two list records and distinct totals, search filter and sort-count
  boundaries 0/12/13, selector tails, notification words, pending-sales string
  content boundaries 255/256, raw string and float bits;
- every strict prefix of representative complete bodies, trailing bytes,
  counted truncation before large reserve, and arbitrary inputs for all decoders.

Property tests supplement independent literals; they are not fuzz assurance.
No fuzz target/infrastructure, native execution, captures, hosted CI result, or
native EOF guarantee is claimed. Coverage disposition and runtime catalog
status are maintained in [COVERAGE.md](../COVERAGE.md).
