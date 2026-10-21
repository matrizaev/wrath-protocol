# SPEC-037: Trade messages

Status: **implemented and archived**.

This spec covers twelve build-12340 trade message directions/opcode slots. It
owns body representation and codecs only; sockets, framing orchestration,
sessions, application adapters, and gameplay policy remain caller-owned.

Prerequisite: [SPEC-036](SPEC-036-loot-and-rolls.md). Numeric order
continues at SPEC-038 after this delivery. The shared
[protocol contract](../CONTRACT.md) and crate architecture remain normative.

## Owned messages and exact wire bodies

| Opcode | Message | Direction | Body layout |
| --- | --- | --- | --- |
| `0x0116` | `CMSG_INITIATE_TRADE` | C→S | Full target GUID, u64 LE (8 bytes) |
| `0x0117` | `CMSG_BEGIN_TRADE` | C→S | Empty (0 bytes) |
| `0x0118` | `CMSG_BUSY_TRADE` | C→S | Empty (0 bytes) |
| `0x0119` | `CMSG_IGNORE_TRADE` | C→S | Empty (0 bytes) |
| `0x011A` | `CMSG_ACCEPT_TRADE` | C→S | State-index word, u32 LE (4 bytes) |
| `0x011B` | `CMSG_UNACCEPT_TRADE` | C→S | Empty (0 bytes) |
| `0x011C` | `CMSG_CANCEL_TRADE` | C→S | Empty (0 bytes) |
| `0x011D` | `CMSG_SET_TRADE_ITEM` | C→S | Trade slot, bag, slot; raw u8s (3 bytes) |
| `0x011E` | `CMSG_CLEAR_TRADE_ITEM` | C→S | Raw trade-slot u8 (1 byte) |
| `0x011F` | `CMSG_SET_TRADE_GOLD` | C→S | Raw amount u32 LE (4 bytes) |
| `0x0120` | `SMSG_TRADE_STATUS` | S→C | u32 LE selector and selected tail below |
| `0x0121` | `SMSG_TRADE_STATUS_EXTENDED` | S→C | 21-byte prefix and zero or more 73-byte records |

`SMSG_TRADE_STATUS` uses these exact branches:

- Selector 1: full partner GUID u64 after selector; 12 bytes total.
- Selector 2: trade ID u32 after selector; 8 bytes total. Do not use the pinned
  wow_messages four-byte OPEN_WINDOW candidate.
- Selector 12: raw inventory-result u32, target-error u8, and limited-item ID
  u32; 13 bytes total. Preserve all raw bits and octets; the latter u32 is an
  item ID, not a category ID.
- Selectors 22 and 23: raw slot u8; 5 bytes total.
- Other known selectors 0–23: no tail; 4 bytes total. Selector 13 remains
  semantically neutral. Selector 22's source label differs, so its API also
  remains neutral.
- Any other selector is a typed unsupported-status error retaining the full
  raw u32. A known selector with missing selected fields is truncation; extra
  bytes are rejected.

`SMSG_TRADE_STATUS_EXTENDED` prefix fields, in order, are raw side u8, trade ID
u32, client-state index u32, state index u32, money u32, and enchant spell u32,
all multibyte values LE. Each 73-byte item record contains raw slot u8; item ID,
display ID, stack count, and wrapped word as u32s; gift-creator GUID u64;
permanent enchant u32; three socket-enchant u32s; item-creator GUID u64; then
spell charges, suffix factor, random-property ID, lock ID, max durability, and
durability as six u32s. Preserve raw side/wrapped words and GUIDs. Records
continue to enclosing body end; reject a non-multiple-of-73 remainder before
allocation/iteration. No fixed-seven cap or arbitrary record limit. The two
prefix counter words are raw counters, not item counts.

These codecs establish wire validity only. Do not check slot membership,
transaction order, trade-ID/counter equality, inventory or item eligibility,
funds, or application authorization.

## Implementation and public tests

Production code is under `src/world/messages/trade/`, with family-relative
modules `initiate`, `begin`, `busy`, `ignore`, `accept`, `unaccept`, `cancel`,
`set_item`, `clear_item`, `set_gold`, `status`, and `status_extended`. Public
facade values and typed `TradeError` are re-exported from `trade`.

`tests/spec_037.rs` uses production codecs and 44 independently authored body
fixtures in the [fixture dossier](../../tests/fixtures/spec_037/README.md): 30
status success/error cases, all ten client request bodies, and extended updates
with zero, one, and two records plus a partial record. Client opcode constants
are `u32`; server opcode constants are `u16`; all body-length APIs return
`Result<usize, TradeError>`. Tests cover exact reads, writes and lengths, strict
prefixes for representative fixed layouts, unknown selectors, full-width
preservation, trailing bytes, partial records, opcode direction/status,
arbitrary-input round trips, and structured generated `TradeUpdate` values with
varied fields and record counts. Ten public tests pass. Literals are synthetic,
not captures or codec-generated expectations. No fuzz target or fuzz assurance
is available.

## Source evidence and limits

Mandatory source pins:

- Native client build 12340, PE SHA-256
  `aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`; cached
  disassembly SHA-256
  `cfb4c98f727135309b699f3a6ac7ffab7e6928a30a3df68b7e3195cf14f23e2a`.
- wowdecomp `b1c71b8bd108823bca952f16c6f83a7ad33b9648`.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`.
- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`.
- Supplemental applicable pre-4.2.2 WPP revision
  `bdb1f22f134a7b324b689aa0462677d7b5125dea`.

The native-first comparison is recorded per opcode in the
[fixture/evidence dossier](../../tests/fixtures/spec_037/README.md), including
native sender/receiver addresses, body fields, source revisions/functions,
source disagreements, literal fixture IDs, and extraction limits. In particular,
initialized native selector/jump tables establish status 11 as no-tail and
status 12 as u32/u8/u32; this corrects the earlier provisional inversion. Native
extended-update input is a 21-byte prefix plus complete 73-byte records through
message end; the fixed-seven wow_messages array and AzerothCore's ordinary
seven-slot output do not establish a native cap. Native evidence also establishes
CMSG_ACCEPT_TRADE's u32 state index despite AzerothCore's handler ignoring it.
The known wow_messages OPEN_WINDOW and CLOSE_WINDOW defects are documented in
[ORACLE-037](../KNOWN-ORACLE-BUGS.md#oracle-037-open-window-tail-and-close-result-width).

Static client code establishes client sender/receiver paths and field reads or
writes. It does not establish server emission, packet captures, frame boundaries,
EOF policy, or runtime acceptance of arbitrary trailing data. AC handler
behavior and gameplay restrictions are not native wire-validity rules.

Per-message owner dispositions are in [COVERAGE.md](../COVERAGE.md). Local quality
gate results and infrastructure gaps are recorded in
[docs/bootstrap.md](../../docs/bootstrap.md) and the
[implementation record](../../.codex/spec-037-implementation-plan.md).
