# SPEC-038 auction body fixtures

All literals are synthetic build-12340 message bodies, not captures. Each `.hex`
file contains whitespace-separated octets. `tests/spec_038.rs` explicitly selects
fixtures by stable ID; no fixture glob or oracle-generated expectation is used.

There are 28 opcode-scoped fixture files representing 24 distinct literal byte
sequences. The four extra files duplicate the empty/two-record list bodies so
each of `0x025C`, `0x025D`, and `0x0265` has its own row-specific fixture IDs.
Tests independently construct write values and check decode fields, exact bytes,
lengths, every strict prefix, and trailing-byte rejection for complete literals.

Pinned sources: native image SHA-256
`aa63a5750d60ef16746c686b3d5e26876d98953eab08b1c026cd0faf78e88cb8`, wowdecomp
`b1c71b8bd108823bca952f16c6f83a7ad33b9648`, AzerothCore
`015976f5298ad374c4e6f8a8d22665946cb4ec32`, and wow_messages
`c649e09477528a36472f8c05baff60c0fc7db4d6`.

| Stable fixture ID / file | Bytes | Opcode / direction | Boundary and expected fields | Native evidence |
| --- | ---: | --- | --- | --- |
| `S038-0255-CS-HELLO-READ` | 8 | `0x0255` C→S | Full GUID `0x0807060504030201` | N-HELLO |
| `S038-0255-SC-HELLO-READ` | 13 | `0x0255` S→C | Full GUID, house `0x11223344`, raw enabled byte `0xA5` | N-HELLO |
| `S038-0258-CS-SEARCH-FILTERS-READ` | 41 | `0x0258` C→S | Name `ore`; all raw filters; two ordered sort pairs with raw selector bytes | N-SEARCH |
| `S038-0258-CS-SEARCH-ZERO-SORT-READ` | 34 | `0x0258` C→S | Empty name, zero filters and sort count | N-SEARCH |
| `S038-0258-CS-SEARCH-MAX-SORT-READ` | 58 | `0x0258` C→S | Empty name; native maximum 12 pairs | N-SEARCH |
| `S038-0259-CS-OWNER-LIST-READ` | 12 | `0x0259` C→S | Full GUID and start offset `0xAABBCCDD` | N-REQUESTS |
| `S038-025A-CS-PLACE-BID-READ` | 16 | `0x025A` C→S | Full GUID, auction ID `0x11223344`, price `0x55667788` | N-REQUESTS |
| `S038-025B-SC-SUCCESS-BID-READ` | 16 | `0x025B` S→C | Result 0/action 2; one raw increment word | N-COMMAND |
| `S038-025B-SC-SUCCESS-OTHER-ACTION-READ` | 12 | `0x025B` S→C | Result 0/action 1; no tail | N-COMMAND |
| `S038-025B-SC-INVENTORY-ERROR-READ` | 16 | `0x025B` S→C | Result 1; raw u32 inventory tail | N-COMMAND |
| `S038-025B-SC-HIGHER-BID-READ` | 28 | `0x025B` S→C | Result 5; full bidder GUID and two u32s | N-COMMAND |
| `S038-025B-SC-SELECTOR-6-NO-TAIL-READ` | 12 | `0x025B` S→C | Native selector 6 no-read branch | N-COMMAND |
| `S038-025B-SC-UNKNOWN-RESULT-READ` | 12 | `0x025B` S→C | Raw result `0xDEADBEEF`; no-tail fallback | N-COMMAND |
| `S038-025C-SC-EMPTY-LIST-READ` | 12 | `0x025C` S→C | Empty page, total and delay retained | N-LISTS |
| `S038-025C-SC-TWO-RECORDS-READ` | 308 | `0x025C` S→C | Two 148-byte records; total and delay distinct | N-LISTS |
| `S038-025D-SC-EMPTY-LIST-READ` | 12 | `0x025D` S→C | Empty page, total and delay retained | N-LISTS |
| `S038-025D-SC-TWO-RECORDS-READ` | 308 | `0x025D` S→C | Two 148-byte records; total and delay distinct | N-LISTS |
| `S038-0265-SC-EMPTY-LIST-READ` | 12 | `0x0265` S→C | Empty page, total and delay retained | N-LISTS |
| `S038-0265-SC-TWO-RECORDS-READ` | 308 | `0x0265` S→C | Two 148-byte records; total and delay distinct | N-LISTS |
| `S038-0264-CS-BIDDER-LIST-READ` | 24 | `0x0264` C→S | Full GUID, page, count 2 and two auction IDs | N-REQUESTS |
| `S038-0264-CS-BIDDER-LIST-ZERO-COUNT-READ` | 16 | `0x0264` C→S | Full GUID, page, zero count | N-REQUESTS |
| `S038-025E-SC-BIDDER-NOTIFICATION-READ` | 32 | `0x025E` S→C | House, auction ID, full GUID, four raw trailing words | N-NOTIFICATIONS |
| `S038-025F-SC-OWNER-NOTIFICATION-READ` | 32 | `0x025F` S→C | Three u32s, full GUID, two u32s, exact NaN bits `0x7FC01234` | N-NOTIFICATIONS |
| `S038-028D-SC-REMOVED-NOTIFICATION-READ` | 12 | `0x028D` S→C | Three raw u32 words | N-NOTIFICATIONS |
| `S038-048F-CS-PENDING-SALES-REQUEST-READ` | 8 | `0x048F` C→S | Full auctioneer GUID | N-PENDING |
| `S038-0490-SC-EMPTY-PENDING-SALES-READ` | 4 | `0x0490` S→C | Count zero | N-PENDING |
| `S038-0490-SC-ONE-PENDING-SALE-READ` | 51 | `0x0490` S→C | One record, two NUL strings, raw words and exact float bits | N-PENDING |
| `S038-0490-SC-MAX-STRINGS-READ` | 528 | `0x0490` S→C | Both strings have 255 content bytes plus NUL at destination byte 256 | N-PENDING |

[`native-cases.md`](native-cases.md) documents exact source paths, instruction
ranges, derivations, disagreements and evidence limits. The exhaustive
[109-hit native literal disposition ledger](native-literal-dispositions.md)
accounts for every opcode-value cross-reference and separates protocol uses from
numeric collisions.
The two list fixture byte sequences are identical across their three wire-equal
result messages; opcode-scoped copies prevent fixture IDs from obscuring row
ownership. Count/string boundary failures are named in `tests/spec_038.rs` and
recorded as inline malformed test inputs, not accepted literal expectations.
Synthetic bytes do not prove native captures, framing, server production, or
native EOF policy.
