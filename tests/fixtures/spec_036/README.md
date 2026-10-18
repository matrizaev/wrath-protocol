# SPEC-036 loot fixtures

Synthetic independent body literals for SPEC-070's provisional SPEC-036 subset.
Target is unmodified WoW 3.3.5a build 12340. No frame headers or captures.
Native-first source review is recorded in [`docs/evidence/spec-070-native-review.md`](../../../docs/evidence/spec-070-native-review.md); pinned AzerothCore and wow_messages comparisons are linked from SPEC-036's owner plan. Public assertions are in [`tests/spec_036.rs`](../../spec_036.rs).

| Fixture ID | File | Bytes | Message/direction | Literal and test intent |
| --- | --- | ---: | --- | --- |
| `S036-0108-CS-AUTOSTORE-ITEM-RAW-SLOT` | `autostore-loot-item-raw-slot.hex` | 1 | `CMSG_AUTOSTORE_LOOT_ITEM`, C→S, `0x0108` | Raw loot-slot octet; native sender, AC reader and wow_messages codec agree. |
| `S036-015D-CS-LOOT-FULL-GUID` | `loot-request-full-guid.hex` | 8 | `CMSG_LOOT`, C→S, `0x015D` | Full GUID little-endian; two native senders, AC reader and wow_messages agree. |
| `S036-015F-CS-LOOT-RELEASE-GUID` | `loot-release-request-full-guid.hex` | 8 | `CMSG_LOOT_RELEASE`, C→S, `0x015F` | Full GUID little-endian; native send paths, AC reader and wow_messages agree. |
| `LOOT-ERROR-DIDNT-KILL-10B` | `loot-error-didnt-kill-10b.hex` | 10 | `SMSG_LOOT_RESPONSE`, S→C, `0x0160` | Native error shape `guid + method 0 + error 0`, with no success tail. AC writer agrees; wow_messages unconditional tail is tracked by ORACLE-036. |
| `S036-0160-SC-LOOT-EMPTY-SUCCESS` | `loot-empty-success.hex` | 14 | `SMSG_LOOT_RESPONSE`, S→C, `0x0160` | Nonzero method, raw gold, zero item count; empty successful loot is distinct from error. |
| `S036-0160-SC-LOOT-TWO-RAW-ITEMS` | `loot-two-items-raw-fields.hex` | 58 | `SMSG_LOOT_RESPONSE`, S→C, `0x0160` | Unknown nonzero method, two unequal 22-byte records, high-bit random-property/suffix and raw slot types. Native field order, AC writer and wow_messages record widths compared. |
| `S036-0161-SC-LOOT-RELEASE-RAW-STATUS` | `loot-release-response-raw-result.hex` | 9 | `SMSG_LOOT_RELEASE_RESPONSE`, S→C, `0x0161` | Full GUID plus raw status octet; native reads raw, AC emits one. |
| `S036-0162-SC-LOOT-REMOVED-RAW-SLOT` | `loot-removed-raw-slot.hex` | 1 | `SMSG_LOOT_REMOVED`, S→C, `0x0162` | Raw loot-slot octet; native reader, AC writer and wow_messages agree. |

Fixtures are hand-authored from reviewed fields, not emitted by codecs or
oracle encoders. Tests independently construct write values and compare exact
bytes, check exact lengths and fields, all strict prefixes and trailing bytes.
Count tests cover u8 maximum 255, max+1 rejection, and infeasible declared
count before allocation; arbitrary-input tests supplement literals. Native's
18-item display clamp is not a codec bound. No fuzz or capture assurance is
claimed. SPEC-036 remains incomplete.
