# SPEC-034: item-use prefix and trajectory order

Status: all 37 admitted SPEC-034 body codecs are implemented and reviewed against build-12340 native paths and pinned sources; four candidates have reviewed catalog-only/nonblocking dispositions. `SMSG_READ_ITEM_FAILED` is a full-GUID body; its native selector-read anomaly and evidence limits are documented in the native dossier and ORACLE-034. Full SPEC-034 completion does not claim captures or universal native EOF behavior.
All bytes hand-constructed; no oracle encoder or capture.

## Frozen fields for these cases

| Offset | Field |
| --- | --- |
| 0 | bag FF (retain raw sentinel) |
| 1 | slot 18 |
| 2 | cast count 05; no separate spell-index octet |
| 3..7 | spell ID 11223344, LE |
| 7..15 | full item GUID 0807060504030201, LE |
| 15..19 | glyph index AABBCCDD, LE; no gameplay membership test |
| 19 | raw cast flags; bit 02 selects trajectory, other bits preserved |
| 20..24 | SpellCastTargets u32 mask; zero or conditional target fields |

Targets precede bit-02-selected trajectory: F32Bits elevation, F32Bits speed,
u8 movement selector. Zero selector ends body; any nonzero selector adds u32 LE
nested opcode, packed mover GUID, then shared `MovementInfo`. The codec preserves
unknown cast bits, selector octets, target-mask bits and nested opcodes. Native
`SendCast` emits nested opcode 00B7; AzerothCore consumes opcode as raw u32.
Shared target mask branches are independently covered by SPEC-030; local
composite fixture checks an object GUID before trajectory.

| ID | File | Bytes | Additional expected fields / result |
| --- | --- | --- | --- |
| ITEM-USE-BASE | [use-base.hex](use-base.hex) | 24 | flags 00, no trajectory |
| ITEM-USE-TRAJECTORY | [use-trajectory.hex](use-trajectory.hex) | 33 | flags 02, elevation bits 3F800000 (1), speed bits 40000000 (2), movement-present 0 |
| ITEM-USE-MOVEMENT | [use-movement.hex](use-movement.hex) | 68 | flags 02, same trajectory, selector 01, nested opcode 000000B7, mover 0, movement flags/extra flags 0, timestamp 11223344, XYZO (1,2,3,4), fall-time bits 01020304 |
| ITEM-USE-UNKNOWN-SELECTORS | [use-movement-unknown-selectors.hex](use-movement-unknown-selectors.hex) | 68 | unknown cast bit 80 retained; selector 02 treated as present and retained |
| ITEM-USE-TARGET-TRAJECTORY | [use-target-and-trajectory.hex](use-target-and-trajectory.hex) | 42 | object-target mask 02 and packed GUID precede selected trajectory |
| ITEM-USE-TRAILING | [use-trailing.hex](use-trailing.hex) | 25 | base plus 00; trailing-byte error at offset 24 |

For positive rows, tests compare complete expected messages, exact literal
writes and sizes. Every strict prefix fails with truncation for these selected
layouts; appended data fails complete-boundary validation. Selected trajectory
presence must agree with flag bit 02 at construction. Embedded base
`MovementInfo` adds 30 bytes; packed mover GUID adds its own conditional length.
SPEC-030 covers shared target selector branches; SPEC-018 covers shared movement
conditional tails, including jump/pitch/transport variants.

## Source comparison

- wow_messages `c649e09477528a36472f8c05baff60c0fc7db4d6`:
  `wow_message_parser/wowm/world/item/cmsg_use_item.wowm:36–63`;
  `wow_world_messages/src/world/wrath/cmsg_use_item.rs`,
  `read_inner:49–132`, `write_into_vec:564–634`, `size` and source tests.
  Wrong Wrath prefix retains TBC spell-index byte; trajectory precedes targets;
  minimum size becomes 25 instead of 24. Attached item-use fixture is version
  1.12, not native 12340 evidence. ClientCastFlags is wrongly an exclusive enum
  despite native bit predicate; do not copy that model.
- AzerothCore `015976f5298ad374c4e6f8a8d22665946cb4ec32`:
  `src/server/game/Handlers/SpellHandler.cpp`,
  `WorldSession::HandleUseItemOpcode:58–195` reads bag, slot, cast count, spell,
  full item GUID, glyph, flags; calls `targets.Read`, then `HandleClientCastFlags`.
  `HandleClientCastFlags:35–56` tests bit 02, reads trajectory/presence, then
  u32 opcode and `HandleMovementOpcodes`.
  `src/server/game/Spells/Spell.cpp:126–177`, `SpellCastTargets::Read`: zero
  mask consumes four bytes and selects no target tail.
- Supplemental WowPacketParser
  `bdb1f22f134a7b324b689aa0462677d7b5125dea`:
  `WowPacketParser/Parsing/Parsers/ItemHandler.cs:91–121`, `HandleUseItem2`,
  applicable from build 9183, corroborates prefix and targets-before-trajectory.
  Numeric 12340 mapping is 00AB. No native capture is supplied here.

## Selected inventory/item body fixtures

These literals are independent synthetic message bodies, not captures. The
subset first delivered under SPEC-070 is now promoted through SPEC-034's
canonical review; the table also indexes separately reviewed bodies. Final
reader/writer evidence is in the [SPEC-034 native dossier](../../../docs/evidence/spec-034-native-review.md);
the [SPEC-070 dossier](../../../docs/evidence/spec-070-native-review.md) retains
delivery-time research. All public tests use complete body APIs, compare fields
and literal writes, reject every strict prefix and trailing bytes, and preserve
raw values.

| Fixture ID | File | Direction / body | Bytes |
| --- | --- | --- | ---: |
| `S034-010A-CS-AUTOEQUIP-RAW` | `autoequip-item.hex` | C→S, two u8 | 2 |
| `S034-0107-CS-AUTOSTORE-GROUND-FULL-GUID` | `autostore-ground-item-full-guid.hex` | C→S, full GUID | 8 |
| `S034-010B-CS-AUTOSTORE-BAG-RAW` | `autostore-bag-item.hex` | C→S, three u8 | 3 |
| `S034-010C-CS-SWAP-RAW` | `swap-item.hex` | C→S, four ordered u8 | 4 |
| `S034-010D-CS-SWAP-INVENTORY-RAW` | `swap-inventory-item.hex` | C→S, destination then source u8 | 2 |
| `S034-010E-CS-SPLIT-U32` | `split-item-u32-count.hex` | C→S, four u8 + raw u32 amount | 8 |
| `S034-010F-CS-AUTOEQUIP-FULL-GUID` | `autoequip-item-slot-full-guid.hex` | C→S, full GUID + u8 | 9 |
| `S034-0111-CS-DESTROY-SIX-OCTETS` | `destroy-item-six-octets.hex` | C→S, six raw u8 | 6 |
| `S034-0112-SC-INVENTORY-SUCCESS` | `inventory-failure-success.hex` | S→C, result zero | 1 |
| `S034-0113-SC-OPEN-CONTAINER-FULL-GUID` | `open-container-full-guid.hex` | S→C, full GUID | 8 |
| `S034-0137-SC-EQUIPMENT-SET-SAVED-PACKED-GUID` | `equipment-set-saved-packed-guid.hex` | S→C, u32 index + packed GUID | 13 |
| `S034-0112-SC-INVENTORY-UNKNOWN-RESULT` | `inventory-failure-unknown-result.hex` | S→C, unknown nonzero raw result + base fields | 18 |
| `S034-0112-SC-INVENTORY-REQUIRED-LEVEL` | `inventory-failure-required-level.hex` | S→C, result 1 + u32 | 22 |
| `S034-0112-SC-INVENTORY-PURCHASE-LEVEL` | `inventory-failure-purchase-level.hex` | S→C, result 87 + u32 | 22 |
| `S034-0112-SC-INVENTORY-BIND-CONFIRM` | `inventory-failure-bind-confirm.hex` | S→C, result 81 + full GUID/u32/full GUID | 38 |
| `S034-0112-SC-INVENTORY-LIMIT-COUNT` | `inventory-failure-limit-count.hex` | S→C, result 84 + u32 | 22 |
| `S034-0112-SC-INVENTORY-LIMIT-SOCKETED` | `inventory-failure-limit-socketed.hex` | S→C, result 85 + u32 | 22 |
| `S034-0112-SC-INVENTORY-LIMIT-EQUIPPED` | `inventory-failure-limit-equipped.hex` | S→C, result 89 + u32 | 22 |
| `S034-0166-SC-ITEM-PUSH-RAW-ENUMS` | `item-push-result-raw-enums.hex` | S→C, fixed fields/raw u32 catalog values | 45 |
| `S034-01A5-SC-BUY-FAILED-RAW-RESULT` | `buy-failed-raw-result.hex` | S→C, full GUID/u32/u8 | 13 |

The item-action layouts follow native senders and AzerothCore `ItemPackets.cpp`
readers. `CMSG_SPLIT_ITEM` amount remains u32 despite native-side 1..255 checks.
`CMSG_DESTROYITEM` remains six octets even though native emits its final four
bytes through one u32 write. `SMSG_ITEM_PUSH_RESULT` preserves enum-like u32s,
slot sentinels and GUID bits. `SMSG_BUY_FAILED` is exactly 13 bytes; emulator
param extensions are not part of the native reader body.

For `SMSG_INVENTORY_CHANGE_FAILURE`, native reads one-byte success or a
nonzero-result base of two full GUIDs plus raw subclass byte. Results 1/87 add a
required-level u32; result 81 adds full GUID/u32/full GUID; results 84/85/89 add
one category u32. Other and unknown nonzero results have only the base tail.
This native contract overrides the incomplete wow_messages result-1-only
conditional; see `ORACLE-034-INVENTORY-CHANGE-FAILURE`.

AzerothCore `Player::SendBuyError` may write an extra u32 when its `param` is
nonzero; native `OnBuyFailed` reads no such word and reviewed callsites use zero.
The complete codec rejects that non-build-12340 extension as trailing bytes.

## Additional build-12340 native fixtures

These twenty-seven additional body contracts have independent synthetic fixture coverage reviewed in the
[native dossier](../../../docs/evidence/spec-034-native-review.md). The sender /
receiver instruction paths establish field widths and order; they do not prove
packet-capture bytes or complete-message EOF policy. Public tests use exact
literal reads/writes, exact lengths, every strict prefix, and appended-byte
rejection.

- `S034-00AC-CS-OPEN-ITEM-RAW-BAG-SLOT`: raw bag index and slot, 2 bytes;
  native `CGPlayer_C__OpenLootItem` and `CGPlayer_C__OpenWrappedItem` both write
  two u8s in this order.
- `S034-00AD-CS-READ-ITEM-RAW-BAG-SLOT`: raw bag index and slot, 2 bytes;
  native `CGPlayer_C__ReadItem` writes two u8s in this order.
- `S034-00AE-SC-READ-ITEM-OK-FULL-GUID`: one full GUID, 8 bytes; native
  success branch reads exactly one full u64.
- `S034-00AF-SC-READ-ITEM-FAILED-FULL-GUID`: one full GUID, 8 bytes; both
  pinned writers emit only GUID. Native's attempted post-GUID selector aliases
  its datastore-pointer argument and does not establish another wire field.
  Strict codec EOF behavior is a library contract, not a native observation.
- `S034-00B0-SC-ITEM-COOLDOWN-FULL-GUID-SPELL`: full GUID plus raw spell u32,
  12 bytes; native receiver reads u64 then u32.
- `S034-01EA-SC-ITEM-TIME-UPDATE-FULL-GUID-DURATION`: full GUID plus u32 duration, 12 bytes; native `OnItemEvent` branch reads both fields.
- `S034-01EB-SC-ENCHANT-TIME-UPDATE-FULL-LAYOUT`: item GUID, u32 slot, u32 duration, player GUID; native `OnItemEvent` branch reads 24-byte body.
- `S034-0114-CS-INSPECT-FULL-GUID`: one full GUID, 8 bytes; native
  `Script_NotifyInspect` writes both u64 GUID halves after opcode `0x0114`.
- `S034-0107-CS-AUTOSTORE-GROUND-FULL-GUID`: one full GUID, 8 bytes; native
  sender `0x00708200..0x007082AA` writes u64 after opcode `0x0107`.
- `S034-0113-SC-OPEN-CONTAINER-FULL-GUID`: one full GUID, 8 bytes; native
  `OnPlayerEvent` branch `0x006E32BD` reads u64 and calls
  `CGContainerInfo__OpenContainer`.
- `S034-0137-SC-EQUIPMENT-SET-SAVED-PACKED-GUID`: u32 index then packed GUID,
  fixture's canonical body is 13 bytes; native handler `0x005AF6C0` and
  AzerothCore `Player::SetEquipmentSet` writer agree on order.
- `S034-04BC-SC-EQUIPMENT-SET-LIST-EMPTY` (`equipment-set-list-empty.hex`, 4 bytes),
  `...PACKED-RECORD` (`equipment-set-list-packed-record.hex`, 94 bytes), and
  `...MAX-NATIVE-STRINGS` (`equipment-set-list-capped-strings.hex`, 412 bytes):
  u32 count; packed set GUID; u32 index; NUL names with 128/256-byte wire
  limits; exactly 19 packed equipment GUIDs. Native and AzerothCore agree;
  wow_messages omits index and uses full GUIDs. Maximum string content is
  127/255 bytes because limits include NUL. Fixtures assert exact bytes, all
  strict prefixes, trailing rejection, and over-width failures. Synthetic,
  not captures.
- `S034-04BD-CS-EQUIPMENT-SET-SAVE-EMPTY-STRINGS` (`equipment-set-save-empty-strings.hex`, 26 bytes) and `...PACKED-FIELDS` (`equipment-set-save-packed-fields.hex`, 196 bytes): packed set GUID, u32 index, two unbounded raw C strings, and 19 packed equipment GUIDs. Includes empty fields, raw `0xFF` byte, and strings longer than AzerothCore's 16/100-byte policy. Native sender and AzerothCore reader agree; wow_messages uses full GUIDs for equipment.
- `S034-04D5-CS-EQUIPMENT-SET-USE-MINIMUM` (`equipment-set-use-minimum.hex`, 57 bytes), `...PACKED-RECORDS` (`equipment-set-use-packed-records.hex`, 101 bytes), and `...MAX-PACKED-GUIDS` (`equipment-set-use-max-packed-guids.hex`, 209 bytes): exactly 19 packed item GUID/source-bag/source-slot records. Mixed fixture retains zero/one sentinels, varied packed masks and raw octets; min/max bodies cover packed-length boundaries. Native sender and AzerothCore reader agree; wow_messages' 190-byte full-GUID form is contradicted.
- `S034-04D6-SC-EQUIPMENT-SET-USE-RESULT-ZERO`, `...FAILURE-4`, and `...UNKNOWN-U8` (`equipment-set-use-result-{zero,failure-4,unknown-u8}.hex`): one raw result octet per body, 00/04/FF; native reader and AzerothCore writer agree. Tests preserve all values and reject absent/trailing bytes.
- `S034-050B-SC-SOCKET-RESULT-FOUR-ENCHANTMENTS` (`socket-gems-result-four-enchantments.hex`, 24 bytes): full item GUID plus four distinct raw u32 values. Native reads all four; AzerothCore writes slots 2..=5; wow_messages' 20-byte three-value layout omits fourth. Tests assert each value, exact output, all strict prefixes and trailing rejection.
- `S034-00AB-CS-USE-ITEM`: three u8s, spell u32, full item GUID, glyph u32,
  raw flags, shared targets and conditional trajectory; see the six item-use
  fixtures above for zero-target, object-target, movement and strict-boundary cases.
- `S034-01D3-CS-WRAP-FOUR-RAW-BAG-SLOT-OCTETS`: four raw u8 fields in gift
  bag/slot then item bag/slot order; native `CGPlayer_C__GiftWrap` sends opcode
  `0x01D3` and AzerothCore/wow_messages readers agree.
- `S034-02B9-CS-HELM-HIDE` / `S034-02B9-CS-HELM-SHOW`: one raw u8, 00/01;
  native hide/show senders; see `toggle-helm-hide.hex` and `toggle-helm-show.hex`.
- `S034-02BA-CS-CLOAK-HIDE` / `S034-02BA-CS-CLOAK-SHOW`: one raw u8, 00/01;
  native hide/show senders; see `toggle-cloak-hide.hex` and `toggle-cloak-show.hex`.
- `S034-0268-CS-SET-AMMO-RAW-ITEM-ID` (`set-ammo-raw-item-id.hex`): one raw
  u32 item ID, 4 bytes; native sender and both pinned readers agree.
- `S034-0347-CS-SOCKET-GEMS-FOUR-FULL-GUIDS`: full item GUID then exactly
  three full gem GUIDs, 32 bytes; native sender and both pinned readers agree.
- `S034-04B2-SC-REFUND-INFO-FIVE-ITEM-PAIRS` (`item-refund-info-response-full-layout.hex`): full GUID, three cost words, five item-ID/amount pairs, and two raw tail words; 68 bytes, native reader and both pinned writers agree.
- `S034-04B3-CS-REFUND-INFO-REQUEST-FULL-GUID` (`item-refund-info-request-full-guid.hex`): one full item GUID, 8 bytes; native sender and both pinned readers agree.
- `S034-04B4-CS-ITEM-REFUND-FULL-GUID` (`item-refund-request-full-guid.hex`): one full item GUID, 8 bytes; native sender and both pinned readers agree.
- `S034-04B5-SC-REFUND-RESULT-SUCCESS-U32-STATUS` (`item-refund-result-success-full-tail.hex`): u32 zero result, three cost words, five item/amount pairs; 64 bytes.
- `S034-04B5-SC-REFUND-RESULT-FAILURE-U32-10` (`item-refund-result-failure-code-10-u32.hex`) and `S034-04B5-SC-REFUND-RESULT-UNKNOWN-NONZERO-U32` (`item-refund-result-unknown-nonzero-u32.hex`): u32 nonzero status, no tail; 12 bytes each, unknown status preserved.
- `S034-0059-SC-MULTIPLE-MISSING-AND-PRESENT`: u8 count, one bit31-marked
  missing key, then a present key and full item template; native
  `ReceiveMultipleItems`/`0x0098D910` parser, with `0x0058` template cross-check.
  Pinned sources lack the batch wrapper; their `0x0058` paths corroborate
  present-template fields only. Mixed fixture is 448 bytes and tests all prefixes
  plus trailing-byte rejection.

`SMSG_READ_ITEM_FAILED` uses the independent eight-byte fixture above. Native
reader at `0x006D5D90` attempts a selector read into `[ebp+0x0f]`, the high byte
of its `CDataStore*` argument, then branches even if no byte was consumed. Both
pinned writers emit only GUID; the unreliable absent-tail path does not prove an
additional field. See the [native dossier](../../../docs/evidence/spec-034-native-review.md)
and [ORACLE-034 reader-anomaly record](../../../specs/KNOWN-ORACLE-BUGS.md#oracle-034-read-item-failed-native-selector-read-aliases-pointer-argument)
for contract rationale and native EOF limits.

[Owning spec](../../../specs/implemented/SPEC-034-inventory-and-equipment.md).
